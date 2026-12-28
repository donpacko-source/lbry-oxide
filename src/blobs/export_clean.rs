//! Hält den Ordner `export/` klein. Dort liegen zusammengebaute Kopien kompletter Dateien
//! (zweite Kopie der Blobs, wird bei Bedarf neu gebaut). Über dem Limit werden die ältesten
//! Kopien gelöscht. Einstellung `export_gb` (Standard 2, 0 = unbegrenzt).

use std::time::{Duration, SystemTime};

const DIR: &str = "export";
const EVERY: Duration = Duration::from_secs(600);
/// Dateien, die jünger sind, bleiben stehen (könnten gerade ausgeliefert werden).
const MIN_AGE: Duration = Duration::from_secs(900);

pub fn limit_bytes() -> u64 {
    let gb = crate::settings::get("export_gb").and_then(|v| v.parse::<u64>().ok()).unwrap_or(2);
    gb.saturating_mul(1024 * 1024 * 1024)
}

/// Löscht die ältesten Dateien, bis der Ordner unter `limit` liegt. Gibt (gelöscht, Bytes) zurück.
/// Leert den Export-Cache ganz (die Dateien werden bei Bedarf neu zusammengebaut). Gibt (Anzahl, Bytes) zurück.
pub fn clear(dir: &str) -> (usize, u64) {
    let (mut n, mut b) = (0, 0);
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if let Ok(m) = e.metadata() {
                if m.is_file() && std::fs::remove_file(e.path()).is_ok() {
                    n += 1;
                    b += m.len();
                }
            }
        }
    }
    (n, b)
}

pub fn trim(dir: &str, limit: u64, now: SystemTime) -> (usize, u64) {
    if limit == 0 {
        return (0, 0);
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return (0, 0) };
    let mut files: Vec<(SystemTime, u64, std::path::PathBuf)> = Vec::new();
    let mut total = 0u64;
    for e in rd.flatten() {
        let Ok(m) = e.metadata() else { continue };
        if !m.is_file() {
            continue;
        }
        total += m.len();
        files.push((m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len(), e.path()));
    }
    if total <= limit {
        return (0, 0);
    }
    files.sort_by_key(|f| f.0); // älteste zuerst
    let (mut n, mut freed) = (0usize, 0u64);
    for (t, len, path) in files {
        if total <= limit {
            break;
        }
        if now.duration_since(t).map(|a| a < MIN_AGE).unwrap_or(true) {
            continue;
        }
        if std::fs::remove_file(&path).is_ok() {
            total -= len;
            freed += len;
            n += 1;
        }
    }
    (n, freed)
}

/// Halbe Dateien von einem Absturz mitten im Zusammensetzen. Nur beim Start, da setzt noch niemand etwas zusammen.
fn leftovers(dir: &str) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().ends_with(crate::blobex::PART) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

pub fn start() {
    leftovers(DIR);
    leftovers(crate::gitrepo::DIR);
    crate::thr::spawn(|| loop {
        std::thread::sleep(EVERY);
        let (n, b) = trim(DIR, limit_bytes(), SystemTime::now());
        if n > 0 {
            println!("export: {n} alte Kopien gelöscht, {} MB frei (Limit {} GB)", b / 1_048_576, limit_bytes() / (1024 * 1024 * 1024));
            crate::network::Network::used_invalidate();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loescht_aelteste_zuerst() {
        let d = std::env::temp_dir().join(format!("exp_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for (i, n) in ["a", "b", "c"].iter().enumerate() {
            let p = d.join(n);
            std::fs::write(&p, vec![0u8; 1000]).unwrap();
            let t = SystemTime::now() - Duration::from_secs(10_000 - i as u64 * 1000);
            let f = std::fs::File::options().write(true).open(&p).unwrap();
            f.set_modified(t).unwrap();
        }
        let (n, b) = trim(d.to_str().unwrap(), 1500, SystemTime::now());
        assert_eq!((n, b), (2, 2000));
        assert!(!d.join("a").exists() && !d.join("b").exists() && d.join("c").exists());
        assert_eq!(trim(d.to_str().unwrap(), 0, SystemTime::now()), (0, 0));
        let _ = std::fs::remove_dir_all(&d);
    }
}
