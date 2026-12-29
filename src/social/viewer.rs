//! Zuschauer-Modus, Absicherung auf der Node-Seite.
//!
//! Die Oberfläche löscht ein Video, sobald es zu Ende ist oder geschlossen wird. Falls das nicht
//! passiert (App geschlossen, Absturz, Verbindung weg), löscht dieser Wächter vollständig geladene
//! Streams, deren Blobs länger als `viewer_keep_min` Minuten nicht mehr angefasst wurden.
//! Gibt der Nutzer weiter, was er schaut (`way::shares`), löscht die Oberfläche nicht, und der Wächter wartet mindestens einen Tag.
//! Laufende Downloads werden nie gelöscht.
//! Was beim Einschalten schon da war, bleibt: Diese Streams stehen in `viewer_keep.txt` (erste Zeile = Zeitpunkt).
//! Langfristig Gesichertes und eigene Uploads bleiben auch (`pins::guarded`).

use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

fn mtime(path: &std::path::Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Neuester Zeitpunkt über SD-Blob und alle Daten-Blobs eines Streams.
fn newest(sd_hash: &str) -> u64 {
    let mut t = mtime(&crate::shelf::path(sd_hash));
    if let Some(sd) = crate::streams::read_sd(sd_hash) {
        for e in &sd.blobs {
            let h = e.blob_hash.trim();
            t = t.max(mtime(&crate::shelf::path(h)));
        }
    }
    t
}

const KEEP: &str = "viewer_keep.txt";

fn parse_keep(t: &str) -> Option<(u64, HashSet<String>)> {
    let mut l = t.lines();
    let since = l.next()?.trim().parse::<u64>().ok()?;
    (t.ends_with("ende\n")).then(|| (since, l.filter(|x| crate::streams::is_hash(x)).map(|x| x.to_string()).collect()))
}

/// Bestand beim Einschalten festhalten. `None` = noch nicht möglich (Laufwerk fehlt, Schreibfehler), dann wird nichts gelöscht.
fn stock() -> Option<(u64, HashSet<String>)> {
    if let Some(k) = std::fs::read_to_string(KEEP).ok().as_deref().and_then(parse_keep) {
        return Some(k);
    }
    std::fs::read_dir(crate::shelf::DIR).ok()?;
    let mut t = format!("{}\n", now());
    for h in crate::streams::all().iter() {
        t.push_str(&h.sd_hash);
        t.push('\n');
    }
    t.push_str("ende\n");
    let tmp = format!("{KEEP}.tmp");
    std::fs::write(&tmp, &t).and_then(|_| std::fs::rename(&tmp, KEEP)).ok()?;
    parse_keep(&t)
}

/// Darf der Wächter diesen Stream löschen? Nur, was nach dem Einschalten kam und lange nicht angefasst wurde.
fn may_go(known: bool, newest: u64, since: u64, now: u64, limit: u64) -> bool {
    !known && newest >= since && now.saturating_sub(newest) >= limit
}

/// Ein Durchlauf. Gibt die Zahl gelöschter Streams zurück.
pub fn sweep(keep_min: u64) -> usize {
    let Some((since, known)) = stock() else { return 0 };
    let running = crate::stats::running_hashes();
    let safe = crate::pins::guarded();
    let limit = keep_min.saturating_mul(60);
    let n = now();
    let mut gone = 0;
    for i in crate::streams::all().iter() {
        if i.have == 0 || running.contains(&i.sd_hash) || safe.contains(&i.sd_hash) {
            continue;
        }
        let t = newest(&i.sd_hash);
        if t == 0 || !may_go(known.contains(&i.sd_hash), t, since, n, limit) {
            continue;
        }
        match crate::streams::delete_as(&i.sd_hash, "viewer") {
            Ok((blobs, bytes)) => {
                gone += 1;
                println!("viewer: Stream {} gelöscht ({blobs} Blobs, {bytes} Bytes)", i.sd_hash);
            }
            Err(e) => eprintln!("viewer: {}: {e}", i.sd_hash),
        }
    }
    gone
}

pub fn start() {
    crate::thr::spawn(|| loop {
        crate::resources::sleep_aligned(120);
        if !crate::settings::viewer() {
            let _ = std::fs::remove_file(KEEP); // beim nächsten Einschalten neu festhalten
            continue;
        }
        let least = if crate::way::shares() { 24 * 60 } else { 5 };
        let keep = crate::settings::get_u64("viewer_keep_min").unwrap_or(360).max(least);
        sweep(keep);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alter_bestand_bleibt() {
        assert!(!may_go(true, 500, 100, 100_000, 60)); // war beim Einschalten da
        assert!(!may_go(false, 50, 100, 100_000, 60)); // älter als das Einschalten
        assert!(!may_go(false, 99_990, 100, 100_000, 60)); // gerade erst angefasst
        assert!(may_go(false, 500, 100, 100_000, 60));
        let h = "ab".repeat(48);
        assert_eq!(parse_keep(&format!("7\n{h}\nende\n")).unwrap(), (7, HashSet::from([h.clone()])));
        assert!(parse_keep(&format!("7\n{h}\n")).is_none()); // abgeschnitten
        assert!(parse_keep("").is_none());
    }
}
