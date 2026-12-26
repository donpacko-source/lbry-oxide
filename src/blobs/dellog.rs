//! Lösch-Protokoll: Jede Löschung eines ganzen Videos steht mit Zeit, Grund und Titel in `deleted.tsv`.
//! So lässt sich später nachsehen, was der Node von selbst entfernt hat, und es bei Bedarf wieder laden.

use crate::stats::json_str;
use std::io::Write;
use std::sync::Mutex;

const FILE: &str = "deleted.tsv";
const MAX: u64 = 4 * 1024 * 1024;
static LOCK: Mutex<()> = Mutex::new(());

/// `why`: hand (Nutzer), limit (Speicher-Limit), viewer (Zuschauer-Modus)
pub fn add(why: &str, sd: &str, blobs: usize, bytes: u64, title: &str) {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if std::fs::metadata(FILE).map(|m| m.len() > MAX).unwrap_or(false) {
        let _ = std::fs::rename(FILE, "deleted.old.tsv");
    }
    let t: String = title.chars().map(|c| if c.is_control() { ' ' } else { c }).take(160).collect();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(FILE) {
        let _ = writeln!(f, "{}\t{why}\t{sd}\t{blobs}\t{bytes}\t{t}", crate::blobtrack::now());
    }
}

/// Die neuesten Einträge zuerst; `have` sagt, ob das Video inzwischen wieder da ist.
pub fn json(limit: usize) -> String {
    let text = {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        std::fs::read(FILE).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
    };
    let (mut n, mut bytes, mut rows) = (0u64, 0u64, Vec::new());
    for l in text.lines().rev() {
        let p: Vec<&str> = l.splitn(6, '\t').collect();
        if p.len() != 6 || !crate::streams::is_hash(p[2]) {
            continue;
        }
        n += 1;
        let b = p[4].parse::<u64>().unwrap_or(0);
        bytes += b;
        if rows.len() < limit {
            rows.push(format!(
                "{{\"t\":{},\"why\":{},\"sd\":\"{}\",\"bytes\":{b},\"title\":{},\"have\":{}}}",
                p[0].parse::<u64>().unwrap_or(0),
                json_str(p[1]),
                p[2],
                json_str(p[5]),
                crate::shelf::exists(p[2])
            ));
        }
    }
    format!("{{\"ok\":true,\"count\":{n},\"bytes\":{bytes},\"items\":[{}]}}", rows.join(","))
}

/// Was der Nutzer selbst gelöscht hat (die Funktion „Seltenes sichern“ holt es nicht von allein zurück).
pub fn by_hand() -> std::collections::HashSet<String> {
    by_hand_since(0)
}

/// Wie `by_hand`, nur was seit diesem Zeitpunkt gelöscht wurde.
pub fn by_hand_since(from: u64) -> std::collections::HashSet<String> {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let t = std::fs::read(FILE).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    t.lines().filter_map(|l| {
        let mut p = l.split('\t');
        let at = p.next()?.parse::<u64>().ok()?;
        (p.next() == Some("hand") && at >= from).then(|| p.next().unwrap_or("").to_string())
    }).collect()
}
