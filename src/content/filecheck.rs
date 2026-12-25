//! Prüfsummen einer ganzen Datei: Setzt einen vollständig vorhandenen Stream im Arbeitsspeicher Blob für Blob zusammen und
//! rechnet SHA-256 (zum Vergleich mit anderen Quellen) und SHA-384 (steht im signierten Eintrag auf der Blockchain).
//! Läuft im Hintergrund, immer nur eine Datei zugleich. Es wird nichts auf die Platte geschrieben.

use crate::stats::json_str;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Default)]
struct Job {
    running: bool,
    done: u64,
    total: u64,
    size: u64,
    sha256: String,
    sha384: String,
    error: String,
}

static JOBS: Mutex<Option<HashMap<String, Job>>> = Mutex::new(None);
static ONE: Mutex<()> = Mutex::new(());

fn with<T>(f: impl FnOnce(&mut HashMap<String, Job>) -> T) -> T {
    f(JOBS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new))
}

/// Startet die Berechnung (oder nimmt das fertige Ergebnis) und gibt den Stand zurück.
pub fn start(sd: &str) -> Result<String, String> {
    if !crate::streams::is_hash(sd) {
        return Err("Hash muss 96 Hex-Zeichen haben".into());
    }
    let fresh = with(|m| {
        if m.get(sd).map(|j| j.running || j.error.is_empty()).unwrap_or(false) {
            return Ok(false);
        }
        if m.values().filter(|j| j.running).count() >= 20 {
            return Err("Es warten schon viele Prüfungen".to_string());
        }
        if m.len() > 500 {
            m.retain(|_, j| j.running);
        }
        m.insert(sd.to_string(), Job { running: true, ..Job::default() });
        Ok(true)
    })?;
    if fresh {
        let sd = sd.to_string();
        crate::thr::spawn(move || {
            let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
            let r = run(&sd);
            with(|m| {
                let j = m.entry(sd).or_default();
                j.running = false;
                match r {
                    Ok((a, b, n)) => (j.sha256, j.sha384, j.size) = (a, b, n),
                    Err(e) => j.error = e,
                }
            });
        });
    }
    Ok(json(sd))
}

fn run(sd_hash: &str) -> Result<(String, String, u64), String> {
    use sha2::{Digest, Sha256, Sha384};
    let sd = crate::streams::read_sd(sd_hash).ok_or("Datei liegt nicht auf diesem Node")?;
    let mut list: Vec<_> = sd.blobs.iter().filter(|e| e.length > 0 && !e.blob_hash.trim().is_empty()).collect();
    list.sort_by_key(|e| e.blob_num);
    with(|m| m.entry(sd_hash.to_string()).or_default().total = list.len() as u64);
    let (mut a, mut b, mut n) = (Sha256::new(), Sha384::new(), 0u64);
    for (i, e) in list.iter().enumerate() {
        let d = crate::blobex::plain_blob(&sd, e).map_err(|x| format!("Teil {} fehlt oder ist beschädigt ({x})", i + 1))?;
        a.update(&d);
        b.update(&d);
        n += d.len() as u64;
        with(|m| m.entry(sd_hash.to_string()).or_default().done = i as u64 + 1);
    }
    Ok((hex::encode(a.finalize()), hex::encode(b.finalize()), n))
}

fn json(sd: &str) -> String {
    let j = with(|m| m.get(sd).cloned().unwrap_or_default());
    format!(
        "{{\"ok\":true,\"running\":{},\"done\":{},\"total\":{},\"size\":{},\"sha256\":\"{}\",\"sha384\":\"{}\",\"error\":{}}}",
        j.running,
        j.done,
        j.total,
        j.size,
        j.sha256,
        j.sha384,
        json_str(&j.error)
    )
}
