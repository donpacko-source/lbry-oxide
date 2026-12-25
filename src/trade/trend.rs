//! Langzeit-Verlauf für Trends: einmal pro Stunde und Paar ein Messpunkt (Gebot, Angebot, Tiefe, Anzahl Angebote),
//! dazu stündlich das Marktvolumen 24 h von CoinPaprika. Nur Anzeige. Dateien in `kdf/`, höchstens etwa 90 Tage.

use std::collections::HashMap;
use std::sync::Mutex;

const HOUR: u64 = 3600;
const KEEP: usize = 2200;
const TRIM_TO: usize = 2000;
static LAST: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);

fn now_s() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Stündlich höchstens einmal je Schlüssel.
fn due(key: &str, now: u64) -> bool {
    let mut g = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    match m.get(key) {
        Some(t) if now < t + HOUR - 60 => false,
        _ => {
            m.insert(key.to_string(), now);
            true
        }
    }
}

fn append(path: &str, row: &str) {
    use std::io::Write;
    let _ = std::fs::create_dir_all("kdf");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{row}");
    }
    if let Ok(t) = std::fs::read_to_string(path) {
        let v: Vec<&str> = t.lines().collect();
        if v.len() > KEEP {
            let _ = std::fs::write(path, v[v.len() - TRIM_TO..].join("\n") + "\n");
        }
    }
}

fn num(v: Option<f64>) -> String {
    v.map(|x| format!("{x:.10}")).unwrap_or_else(|| "-".into())
}

/// Aus der Preisaufzeichnung aufgerufen (alle 2 Minuten, hier auf stündlich begrenzt).
pub fn sample(rel: &str, bid: Option<f64>, ask: Option<f64>, av: Option<f64>, bv: Option<f64>, na: usize, nb: usize) {
    if !crate::kdf::is_partner(&rel) {
        return;
    }
    let now = now_s();
    if due(&format!("p:{rel}"), now) {
        append(&format!("kdf/trend_{rel}.tsv"), &format!("{now}\t{}\t{}\t{}\t{}\t{na}\t{nb}", num(bid), num(ask), num(av), num(bv)));
    }
    if due("market", now) {
        // Netzabruf nicht auf dem Messfaden abwarten
        std::thread::spawn(move || {
            if let Some((vol, cap)) = crate::price::market_volume() {
                append("kdf/trend_market.tsv", &format!("{now}\t{vol}\t{}", cap.map(|c| c.to_string()).unwrap_or_else(|| "-".into())));
            }
            crate::scan::refresh_if_due();
        });
    }
}

fn rows(path: &str, max: usize) -> Vec<String> {
    let t = std::fs::read_to_string(path).unwrap_or_default();
    let v: Vec<&str> = t.lines().collect();
    v[v.len().saturating_sub(max)..]
        .iter()
        .filter_map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            if c.is_empty() || c[0].parse::<u64>().is_err() {
                return None;
            }
            Some(format!("[{}]", c.iter().map(|x| if x.parse::<f64>().is_ok() { x.to_string() } else { "null".into() }).collect::<Vec<_>>().join(",")))
        })
        .collect()
}

pub fn json(rel: &str) -> Result<String, String> {
    if !crate::kdf::is_partner(&rel) {
        return Err("Coin-Kürzel ungültig".into());
    }
    Ok(format!("{{\"ok\":true,\"rows\":[{}],\"market\":[{}]}}", rows(&format!("kdf/trend_{rel}.tsv"), 720).join(","), rows("kdf/trend_market.tsv", 720).join(",")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stuendlich_und_je_schluessel() {
        assert!(due("t:a", 10_000));
        assert!(!due("t:a", 10_100));
        assert!(due("t:b", 10_100));
        assert!(due("t:a", 10_000 + HOUR));
    }

    #[test]
    fn nur_bekannte_coins() {
        assert!(json("XRP").is_err());
    }
}
