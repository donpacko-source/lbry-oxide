//! Messung der eigenen Leitung (Upload und Download), damit Bandbreitengrenzen in Prozent angegeben werden können.
//! Benutzt das Programm `curl` und den öffentlichen Speedtest von Cloudflare (speed.cloudflare.com). Das passiert nur
//! auf ausdrücklichen Knopfdruck; es werden Zufalls- beziehungsweise Nullbytes übertragen, keine Daten der Node.
//! Ergebnis in den Einstellungen: line_up_kbit, line_down_kbit, line_at.

use crate::stats::json_str;
use std::time::{Duration, Instant};
use std::sync::Mutex;

#[derive(Clone, Default)]
struct St {
    running: bool,
    phase: String,
    error: String,
}
static ST: Mutex<Option<St>> = Mutex::new(None);

fn set(f: impl FnOnce(&mut St)) {
    f(ST.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(St::default));
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Bytes pro Sekunde aus der Ausgabe von `curl -w %{speed_download}` (Dezimalzahl).
pub fn parse_speed(s: &str) -> Option<f64> {
    s.trim().replace(',', ".").parse::<f64>().ok().filter(|v| *v >= 0.0 && v.is_finite())
}

/// Download: bis zu 100 MB oder 20 Sekunden, gemessen wird, was in der Zeit ankam.
fn measure_down() -> Result<u64, String> {
    let url = "https://speed.cloudflare.com/__down?bytes=100000000";
    let mut r = crate::http::Request::get(url);
    r.timeout = Duration::from_secs(30);
    r.max_body = 200_000_000;
    let t0 = Instant::now();
    let mut n: u64 = 0;
    let head = crate::http::send_stream(&r, None, &mut |b: &[u8]| {
        n += b.len() as u64;
        Ok(t0.elapsed() < Duration::from_secs(20))
    })
    .map_err(|e| format!("Download-Messung: {e}"))?;
    if !(200..300).contains(&head.status) {
        return Err("Download-Messung ohne Ergebnis (kein Netz?)".into());
    }
    let secs = t0.elapsed().as_secs_f64().max(0.001);
    let bps = n as f64 / secs;
    if bps < 1.0 {
        return Err("Download-Messung ohne Ergebnis (kein Netz?)".into());
    }
    Ok((bps * 8.0 / 1000.0) as u64)
}

/// Upload: bis zu 50 MB oder 20 Sekunden; gemessen wird, was in der Zeit abgeschickt wurde.
fn measure_up() -> Result<u64, String> {
    let mut r = crate::http::Request::get("https://speed.cloudflare.com/__up");
    r.method = "POST";
    r.timeout = Duration::from_secs(40);
    r.max_body = 100_000;
    let sent = std::cell::Cell::new(0u64);
    let t0 = Instant::now();
    let total = 200u64 * 256 * 1024;
    let mut w = |o: &mut dyn std::io::Write| -> std::io::Result<()> {
        let chunk = vec![0u8; 256 * 1024];
        for _ in 0..200 {
            o.write_all(&chunk)?;
            sent.set(sent.get() + chunk.len() as u64);
            if t0.elapsed() > Duration::from_secs(20) {
                // Zeit um: Messung steht, der Rest wird nicht mehr gesendet
                return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "Zeit um"));
            }
        }
        Ok(())
    };
    let res = crate::http::send_stream(&r, Some((total, &mut w)), &mut |_b: &[u8]| Ok(false));
    let secs = t0.elapsed().as_secs_f64().max(0.001);
    let n = sent.get();
    // Bei vorzeitigem Ende (Zeit um) zählt das Gesendete; bei anderem Fehler ohne Daten gibt es kein Ergebnis
    if let Err(e) = &res {
        if n == 0 || !e.contains("Zeit um") {
            return Err(format!("Upload-Messung: {e}"));
        }
    }
    let bps = n as f64 / secs;
    if bps < 1.0 {
        return Err("Upload-Messung ohne Ergebnis (kein Netz?)".into());
    }
    Ok((bps * 8.0 / 1000.0) as u64)
}

/// Startet die Messung im Hintergrund. Falsch, wenn schon eine läuft.
pub fn start() -> bool {
    {
        let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
        if g.as_ref().map(|s| s.running).unwrap_or(false) {
            return false;
        }
        *g = Some(St { running: true, phase: "Download".into(), error: String::new() });
    }
    crate::thr::spawn(|| {
        let down = measure_down();
        set(|s| s.phase = "Upload".into());
        let up = measure_up();
        let mut pairs: Vec<(String, String)> = Vec::new();
        let mut err = String::new();
        match &down {
            Ok(v) => pairs.push(("line_down_kbit".into(), v.to_string())),
            Err(e) => err = e.clone(),
        }
        match &up {
            Ok(v) => pairs.push(("line_up_kbit".into(), v.to_string())),
            Err(e) => err = if err.is_empty() { e.clone() } else { format!("{err}; {e}") },
        }
        if !pairs.is_empty() {
            pairs.push(("line_at".into(), now().to_string()));
            if let Err(e) = crate::settings::set_many(&pairs) {
                err = e;
            }
        }
        set(|s| {
            s.running = false;
            s.phase = "fertig".into();
            s.error = err;
        });
    });
    true
}

pub fn json() -> String {
    let s = ST.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default();
    let g = |k: &str| crate::settings::get_u64(k).unwrap_or(0);
    format!(
        "{{\"ok\":true,\"running\":{},\"phase\":{},\"error\":{},\"up_kbit\":{},\"down_kbit\":{},\"at\":{}}}",
        s.running,
        json_str(&s.phase),
        json_str(&s.error),
        g("line_up_kbit"),
        g("line_down_kbit"),
        g("line_at")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geschwindigkeit() {
        assert_eq!(parse_speed("12500000.000"), Some(12500000.0));
        assert_eq!(parse_speed(" 0,5 \n"), Some(0.5));
        assert_eq!(parse_speed("abc"), None);
        assert_eq!(parse_speed("-3"), None);
    }
}
