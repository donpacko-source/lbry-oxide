//! Zwischenspeicher der Brücke (Onramp): Blobs, die die Brücke für alte Clients aus dem Netz geholt hat,
//! bleiben nicht für immer liegen, sondern höchstens `onramp_cache_days` Tage nach der letzten Auslieferung
//! und zusammen höchstens `onramp_cache_gb` GB (der am längsten nicht genutzte fliegt zuerst raus).
//! Verzeichnis: `onramp_cache.tsv` (Hash, Größe, zuletzt genutzt). Nur Blobs darin werden hier je gelöscht.
//! Lädt der Nutzer einen Stream selbst (`forget_stream`), gehören dessen Blobs ihm und sind nicht mehr im Verzeichnis.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const FILE: &str = "onramp_cache.tsv";

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub size: u64,
    pub last: u64,
}

static STATE: Mutex<Option<HashMap<String, Entry>>> = Mutex::new(None);
static DIRTY: AtomicBool = AtomicBool::new(false);

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn ok_hash(h: &str) -> bool {
    h.len() == 96 && h.bytes().all(|b| b.is_ascii_hexdigit())
}

fn parse(text: &str) -> HashMap<String, Entry> {
    let mut m = HashMap::new();
    for l in text.lines() {
        let mut it = l.split('\t');
        let (h, s, t) = (it.next().unwrap_or(""), it.next().unwrap_or(""), it.next().unwrap_or(""));
        if let (true, Ok(size), Ok(last)) = (ok_hash(h), s.parse::<u64>(), t.parse::<u64>()) {
            m.insert(h.to_string(), Entry { size, last });
        }
    }
    m
}

fn load() -> HashMap<String, Entry> {
    parse(&std::fs::read_to_string(FILE).unwrap_or_default())
}

fn render(m: &HashMap<String, Entry>) -> String {
    let mut v: Vec<(&String, &Entry)> = m.iter().collect();
    v.sort_by(|a, b| a.0.cmp(b.0));
    v.iter().map(|(h, e)| format!("{h}\t{}\t{}\n", e.size, e.last)).collect()
}

fn with<R>(f: impl FnOnce(&mut HashMap<String, Entry>) -> R) -> R {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(load);
    f(m)
}

fn save_now() {
    let text = with(|m| render(m));
    let tmp = format!("{FILE}.tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, FILE);
    }
    DIRTY.store(false, Ordering::Relaxed);
}

/// Neu geholter Blob, der vorher nicht da war.
pub fn register(hash: &str, size: u64) {
    if !ok_hash(hash) {
        return;
    }
    with(|m| {
        m.insert(hash.to_string(), Entry { size, last: now() });
    });
    DIRTY.store(true, Ordering::Relaxed);
}

/// Der Blob wurde gerade ausgeliefert: Ablaufzeit beginnt von vorn. Nur wenn er im Verzeichnis steht.
pub fn touch(hash: &str) {
    let t = now();
    let changed = with(|m| match m.get_mut(hash) {
        Some(e) if t > e.last + 60 => {
            e.last = t;
            true
        }
        _ => false,
    });
    if changed {
        DIRTY.store(true, Ordering::Relaxed);
    }
}

/// Der Nutzer will diesen Stream selbst haben: SD-Blob und alle Daten-Blobs gehören nicht mehr dem Zwischenspeicher.
pub fn forget_stream(sd_hash: &str) {
    let mut hashes = vec![sd_hash.trim().to_ascii_lowercase()];
    if let Some(sd) = crate::streams::read_sd(sd_hash.trim()) {
        for e in &sd.blobs {
            hashes.push(e.blob_hash.trim().to_ascii_lowercase());
        }
    }
    let n = with(|m| hashes.iter().filter(|h| m.remove(*h).is_some()).count());
    if n > 0 {
        DIRTY.store(true, Ordering::Relaxed);
    }
}

/// Reine Auswahl: erst alles, was älter als `max_age` Sekunden ist (0 = kein Ablauf), danach den am längsten
/// nicht genutzten, bis alles zusammen höchstens `quota` Bytes belegt (0 = ohne Grenze).
pub fn plan(entries: &[(String, Entry)], now: u64, max_age: u64, quota: u64) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest: Vec<&(String, Entry)> = Vec::new();
    for x in entries {
        if max_age > 0 && now.saturating_sub(x.1.last) > max_age {
            out.push(x.0.clone());
        } else {
            rest.push(x);
        }
    }
    if quota > 0 {
        let mut total: u64 = rest.iter().fold(0u64, |a, x| a.saturating_add(x.1.size));
        rest.sort_by(|a, b| a.1.last.cmp(&b.1.last).then_with(|| a.0.cmp(&b.0)));
        for x in rest {
            if total <= quota {
                break;
            }
            total = total.saturating_sub(x.1.size);
            out.push(x.0.clone());
        }
    }
    out
}

pub fn days() -> u64 {
    crate::settings::get_u64("onramp_cache_days").unwrap_or(7)
}

pub fn gb() -> u64 {
    crate::settings::get_u64("onramp_cache_gb").unwrap_or(20)
}

/// Soll die Brücke geholte Blobs überhaupt behalten? (`onramp_keep`, Standard aus: nur durchreichen)
pub fn keep() -> bool {
    crate::settings::get("onramp_keep").as_deref() == Some("1")
}

/// Was davon zu einem Video gehört, das der Nutzer selbst hat (dessen Beschreibung also nicht aus dem Zwischenspeicher kommt). Das wird
/// nie gelöscht, egal wer es geholt hat.
fn owned(entries: &[(String, Entry)]) -> std::collections::HashSet<String> {
    let ours: std::collections::HashSet<[u8; 48]> = entries.iter().filter_map(|x| crate::streams::h48(&x.0)).collect();
    let mut out = std::collections::HashSet::new();
    for s in crate::streams::all().iter() {
        if !crate::streams::h48(&s.sd_hash).is_some_and(|h| ours.contains(&h)) {
            out.extend(crate::streams::blobs_of(&s.sd_hash).unwrap_or_default().iter().filter(|h| ours.contains(*h)).map(hex::encode));
        }
    }
    out
}

/// Aufräumen: gibt (Anzahl gelöschter Blobs, freigegebene Bytes) zurück.
pub fn sweep() -> (usize, u64) {
    let entries: Vec<(String, Entry)> = with(|m| m.iter().map(|(h, e)| (h.clone(), e.clone())).collect());
    // Beim Durchreichen bleibt nichts liegen, auch nicht, was noch von früher da ist
    let mut drop_list = if keep() { plan(&entries, now(), days().saturating_mul(86_400), gb().saturating_mul(1_073_741_824)) } else { entries.iter().map(|x| x.0.clone()).collect() };
    if !drop_list.is_empty() {
        let own = owned(&entries);
        drop_list.retain(|h| !own.contains(h));
        with(|m| own.iter().for_each(|h| drop(m.remove(h))));
        if !own.is_empty() {
            DIRTY.store(true, Ordering::Relaxed);
        }
    }
    let (mut n, mut bytes) = (0usize, 0u64);
    for h in &drop_list {
        if let Some(size) = crate::shelf::remove(h) {
            crate::blobindex::removed(h);
            n += 1;
            bytes += size;
        }
    }
    // Einträge entfernen: gelöschte und solche, deren Datei es nicht mehr gibt (zum Beispiel von Hand gelöscht)
    let gone = with(|m| {
        for h in &drop_list {
            m.remove(h);
        }
        let missing: Vec<String> = m.keys().filter(|h| !crate::shelf::exists(h)).cloned().collect();
        for h in &missing {
            m.remove(h);
        }
        drop_list.len() + missing.len()
    });
    if n > 0 {
        crate::network::Network::used_invalidate();
        log::info!("Onramp-Cache: {n} Blobs gelöscht ({bytes} Bytes)");
    }
    if gone > 0 || DIRTY.load(Ordering::Relaxed) {
        save_now();
    }
    (n, bytes)
}

pub fn stats_json() -> String {
    let (files, bytes) = with(|m| (m.len(), m.values().fold(0u64, |a, e| a.saturating_add(e.size))));
    format!("{{\"files\":{files},\"bytes\":{bytes},\"keep\":{},\"days\":{},\"gb\":{}}}", keep(), days(), gb())
}

/// Läuft im Hintergrund: alle 10 Minuten aufräumen und das Verzeichnis sichern.
pub fn start() {
    crate::thr::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(90));
        loop {
            sweep();
            std::thread::sleep(std::time::Duration::from_secs(600));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(size: u64, last: u64) -> Entry {
        Entry { size, last }
    }

    fn l(items: &[(&str, u64, u64)]) -> Vec<(String, Entry)> {
        items.iter().map(|(h, s, t)| (h.to_string(), e(*s, *t))).collect()
    }

    #[test]
    fn alte_fliegen_raus() {
        let v = l(&[("a", 10, 100), ("b", 10, 900), ("c", 10, 50)]);
        assert_eq!(plan(&v, 1000, 500, 0), vec!["a".to_string(), "c".to_string()]);
    }

    #[test]
    fn null_heisst_kein_ablauf_und_keine_grenze() {
        let v = l(&[("a", 10, 1), ("b", 10, 2)]);
        assert!(plan(&v, 1_000_000, 0, 0).is_empty());
    }

    #[test]
    fn kontingent_raeumt_den_aeltesten_zuerst() {
        let v = l(&[("neu", 40, 300), ("alt", 40, 100), ("mitte", 40, 200)]);
        assert_eq!(plan(&v, 400, 0, 80), vec!["alt".to_string()]);
        assert_eq!(plan(&v, 400, 0, 40), vec!["alt".to_string(), "mitte".to_string()]);
    }

    #[test]
    fn ablauf_und_kontingent_zusammen() {
        let v = l(&[("a", 50, 10), ("b", 50, 900), ("c", 50, 950)]);
        // a läuft ab, übrig b + c = 100 > 60 -> b (älter) fliegt auch
        assert_eq!(plan(&v, 1000, 500, 60), vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn datei_lesen_und_schreiben() {
        let h1 = "a".repeat(96);
        let h2 = "b".repeat(96);
        let text = format!("{h1}\t100\t5\n{h2}\t200\t7\nkaputt\t1\t1\n{h1}x\t1\t1\n");
        let m = parse(&text);
        assert_eq!(m.len(), 2);
        assert_eq!(m[&h1], e(100, 5));
        assert_eq!(parse(&render(&m)), m);
    }
}
