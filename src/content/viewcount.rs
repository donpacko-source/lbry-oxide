//! Aufrufzähler je Stream: zählt, wie oft der SD-Blob eines Streams an andere ausgeliefert wurde. Ein Abruf des
//! SD-Blobs steht am Anfang jedes Ansehens oder Ladens, deshalb gilt er als ein Aufruf. Gezählt wird nur, was
//! dieser Node selbst ausgeliefert hat, nicht, was andere Nodes oder Server liefern.
//! Gespeichert in views.tsv (sd, Tag, Anzahl), höchstens 800 Tage. Wiederholungen desselben Streams innerhalb von
//! 30 Sekunden zählen nur einmal, damit Wiederholversuche die Zahl nicht aufblähen.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;
use std::sync::Mutex;

const FILE: &str = "views.tsv";
const KEEP_DAYS: u64 = 800;
const DEBOUNCE: u64 = 30;
const DAY: u64 = 86400;

/// Reiner Kern ohne Dateien und Uhr, damit er sich einzeln testen lässt.
#[derive(Default)]
pub struct Counter {
    /// sd -> Tag (Sekunden seit 1970, auf Tagesbeginn) -> Anzahl
    pub days: HashMap<String, BTreeMap<u64, u32>>,
    last: HashMap<String, u64>,
    pub dirty: bool,
}

impl Counter {
    /// Zählt einen Aufruf. Gibt false zurück, wenn er als Wiederholung verworfen wurde.
    pub fn hit(&mut self, sd: &str, now: u64) -> bool {
        if let Some(&l) = self.last.get(sd) {
            if now >= l && now - l < DEBOUNCE {
                return false;
            }
        }
        if self.last.len() > 20000 {
            self.last.clear();
        }
        self.last.insert(sd.to_string(), now);
        let day = now / DAY * DAY;
        *self.days.entry(sd.to_string()).or_default().entry(day).or_insert(0) += 1;
        self.dirty = true;
        true
    }

    pub fn total(&self, sd: &str) -> u64 {
        self.days.get(sd).map(|m| m.values().map(|&n| n as u64).sum()).unwrap_or(0)
    }

    /// Summe der letzten `n` Tage einschließlich heute.
    pub fn window(&self, sd: &str, now: u64, n: u64) -> u64 {
        let today = now / DAY * DAY;
        let from = today.saturating_sub((n.max(1) - 1) * DAY);
        self.days.get(sd).map(|m| m.range(from..=today).map(|(_, &c)| c as u64).sum()).unwrap_or(0)
    }

    /// Tageswerte der letzten `n` Tage, ältester zuerst.
    pub fn series(&self, sd: &str, now: u64, n: u64) -> Vec<u32> {
        let today = now / DAY * DAY;
        (0..n).rev().map(|k| today.saturating_sub(k * DAY)).map(|d| self.days.get(sd).and_then(|m| m.get(&d)).copied().unwrap_or(0)).collect()
    }

    pub fn first_day(&self) -> u64 {
        self.days.values().filter_map(|m| m.keys().next().copied()).min().unwrap_or(0)
    }

    /// Wirft alles weg, was älter als KEEP_DAYS ist.
    pub fn prune(&mut self, now: u64) {
        let cut = (now / DAY).saturating_sub(KEEP_DAYS) * DAY;
        for m in self.days.values_mut() {
            m.retain(|&d, _| d >= cut);
        }
        self.days.retain(|_, m| !m.is_empty());
    }

    pub fn to_text(&self) -> String {
        let mut o = String::new();
        let mut keys: Vec<&String> = self.days.keys().collect();
        keys.sort();
        for k in keys {
            for (d, n) in &self.days[k] {
                o.push_str(&format!("{k}\t{d}\t{n}\n"));
            }
        }
        o
    }

    pub fn from_text(t: &str) -> Counter {
        let mut c = Counter::default();
        for l in t.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() != 3 || !is_hash(f[0]) {
                continue;
            }
            if let (Ok(d), Ok(n)) = (f[1].parse::<u64>(), f[2].parse::<u32>()) {
                *c.days.entry(f[0].to_string()).or_default().entry(d / DAY * DAY).or_insert(0) += n;
            }
        }
        c
    }
}

pub fn is_hash(h: &str) -> bool {
    h.len() == 96 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Zahlen für die Oberfläche: Gesamt, 7 Tage, 30 Tage und die letzten 14 Tageswerte je Stream.
pub fn render_all(c: &Counter, now: u64, public: bool) -> String {
    let mut keys: Vec<&String> = c.days.keys().collect();
    keys.sort();
    let items: Vec<String> = keys
        .iter()
        .map(|k| {
            let s: Vec<String> = c.series(k, now, 14).iter().map(|v| v.to_string()).collect();
            format!("\"{}\":{{\"t\":{},\"d7\":{},\"d30\":{},\"s\":[{}]}}", k, c.total(k), c.window(k, now, 7), c.window(k, now, 30), s.join(","))
        })
        .collect();
    format!("{{\"ok\":true,\"now\":{},\"since\":{},\"public\":{},\"items\":{{{}}}}}", now, c.first_day(), public, items.join(","))
}

// ------------------------------------------------------------------ Anbindung an den Node

#[derive(Default)]
struct S {
    loaded: bool,
    c: Counter,
    /// Als SD-Blob erkannte Hashes (nur die wirklich ausgelieferten, also klein)
    sds: HashSet<String>,
    /// Ausgelieferte Blobs, die kein SD-Blob sind (Kurzschlüssel, begrenzt)
    not_sd: HashSet<u64>,
    /// Noch nicht eingeordnete Auslieferungen (Hash, Zeitpunkt), werden von der Schleife abgearbeitet
    pending: Vec<(String, u64)>,
}

const PENDING_MAX: usize = 4096;
const NOT_SD_MAX: usize = 50_000;

fn short_key(h: &str) -> u64 {
    crate::streams::h48(h).map(|b| u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])).unwrap_or(0)
}

/// Ordnet wartende Auslieferungen ein: SD-Blobs werden gezählt, alle anderen merkt sich `not_sd`.
/// Reiner Kern, die Prüfung "ist SD" kommt von außen (testbar ohne Dateien). Gibt die zu zählenden (Hash, Zeit) zurück.
fn classify(pending: Vec<(String, u64)>, is_sd: &dyn Fn(&str) -> bool, sds: &mut HashSet<String>, not_sd: &mut HashSet<u64>) -> Vec<(String, u64)> {
    let mut hits = Vec::new();
    for (h, t) in pending {
        if sds.contains(&h) {
            hits.push((h, t));
            continue;
        }
        let k = short_key(&h);
        if not_sd.contains(&k) {
            continue;
        }
        if is_sd(&h) {
            sds.insert(h.clone());
            hits.push((h, t));
        } else {
            if not_sd.len() >= NOT_SD_MAX {
                not_sd.clear();
            }
            not_sd.insert(k);
        }
    }
    hits
}

static ST: Mutex<Option<S>> = Mutex::new(None);

fn ensure(s: &mut S) {
    if !s.loaded {
        s.loaded = true;
        if let Ok(t) = std::fs::read_to_string(FILE) {
            s.c = Counter::from_text(&t);
        }
    }
}

/// Wird bei jedem ausgelieferten Blob aufgerufen. Läuft auf dem heißen Pfad: kurz, ohne Warten, ohne Panik.
pub fn sent(hash: &str) {
    let Ok(mut g) = ST.try_lock() else { return };
    let s = g.get_or_insert_with(S::default);
    let now = crate::stats::now();
    if s.sds.contains(hash) {
        ensure(s);
        s.c.hit(hash, now);
        return;
    }
    if s.not_sd.contains(&short_key(hash)) || s.pending.len() >= PENDING_MAX || !is_hash(hash) {
        return;
    }
    s.pending.push((hash.to_string(), now));
}

pub fn public_on() -> bool {
    crate::settings::get("views_public").as_deref() == Some("1")
}

pub fn json() -> String {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.get_or_insert_with(S::default);
    ensure(s);
    render_all(&s.c, crate::stats::now(), public_on())
}

/// Öffentliche Aufrufzahl eines Streams. Liefert nur dann eine Zahl, wenn der Betreiber sie freigegeben hat.
pub fn public_json(sd: &str) -> String {
    let sd = sd.trim().to_ascii_lowercase();
    if !is_hash(&sd) {
        return "{\"ok\":false,\"error\":\"SD-Hash ungültig\"}".to_string();
    }
    if !public_on() {
        return "{\"ok\":true,\"public\":false}".to_string();
    }
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.get_or_insert_with(S::default);
    ensure(s);
    format!("{{\"ok\":true,\"public\":true,\"views\":{}}}", s.c.total(&sd))
}

fn save(s: &mut S) {
    if !s.c.dirty {
        return;
    }
    s.c.prune(crate::stats::now());
    let tmp = format!("{FILE}.tmp");
    let ok = std::fs::File::create(&tmp).and_then(|mut f| f.write_all(s.c.to_text().as_bytes()).and_then(|_| f.flush())).is_ok();
    if ok && std::fs::rename(&tmp, FILE).is_ok() {
        s.c.dirty = false;
    }
}

/// Ordnet ausgelieferte Blobs ein (SD oder nicht) und schreibt den Stand alle 60 Sekunden.
/// Es gibt keinen Durchlauf über den Blob-Ordner mehr: Geprüft wird nur, was wirklich ausgeliefert wurde, und jeder Hash nur einmal.
pub fn start() {
    crate::thr::spawn(|| loop {
        let pending = {
            let mut gs = ST.lock().unwrap_or_else(|e| e.into_inner());
            let s = gs.get_or_insert_with(S::default);
            ensure(s);
            std::mem::take(&mut s.pending)
        };
        // Dateien öffnen ohne Sperre, damit die Auslieferung nie darauf wartet
        let (mut sds, mut not_sd) = {
            let mut gs = ST.lock().unwrap_or_else(|e| e.into_inner());
            let s = gs.get_or_insert_with(S::default);
            (std::mem::take(&mut s.sds), std::mem::take(&mut s.not_sd))
        };
        let hits = classify(pending, &|h| crate::streams::is_sd(h), &mut sds, &mut not_sd);
        {
            let mut gs = ST.lock().unwrap_or_else(|e| e.into_inner());
            let s = gs.get_or_insert_with(S::default);
            s.sds.extend(sds);
            s.not_sd.extend(not_sd);
            for (h, t) in hits {
                s.c.hit(&h, t);
            }
            save(s);
        }
        crate::resources::sleep_aligned(60);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(c: char) -> String {
        std::iter::repeat(c).take(96).collect()
    }

    #[test]
    fn counts_and_debounce() {
        let mut c = Counter::default();
        let a = h('a');
        assert!(c.hit(&a, 1_000_000));
        assert!(!c.hit(&a, 1_000_010));
        assert!(c.hit(&a, 1_000_031));
        assert_eq!(c.total(&a), 2);
        assert_eq!(c.total(&h('b')), 0);
    }

    #[test]
    fn windows_and_series() {
        let mut c = Counter::default();
        let a = h('a');
        let day = 20_000 * DAY;
        c.hit(&a, day + 100);
        c.hit(&a, day + 500);
        c.hit(&a, day - DAY + 50);
        c.hit(&a, day - 10 * DAY + 50);
        let now = day + 3600;
        assert_eq!(c.window(&a, now, 1), 2);
        assert_eq!(c.window(&a, now, 2), 3);
        assert_eq!(c.window(&a, now, 7), 3);
        assert_eq!(c.window(&a, now, 30), 4);
        let s = c.series(&a, now, 3);
        assert_eq!(s, vec![0, 1, 2]);
        assert_eq!(c.first_day(), day - 10 * DAY);
    }

    #[test]
    fn save_and_load_roundtrip() {
        let mut c = Counter::default();
        let (a, b) = (h('a'), h('b'));
        c.hit(&a, 5 * DAY + 1);
        c.hit(&a, 5 * DAY + 100);
        c.hit(&b, 7 * DAY);
        let t = c.to_text();
        let d = Counter::from_text(&t);
        assert_eq!(d.total(&a), 2);
        assert_eq!(d.total(&b), 1);
        assert_eq!(d.to_text(), t);
    }

    #[test]
    fn load_ignores_junk() {
        let t = format!("kaputt\n{}\tx\t3\n{}\t100\t2\nzu\tkurz\n", h('a'), h('a'));
        let c = Counter::from_text(&t);
        assert_eq!(c.total(&h('a')), 2);
    }

    #[test]
    fn prune_drops_old() {
        let mut c = Counter::default();
        let a = h('a');
        c.hit(&a, 10 * DAY);
        let now = (10 + KEEP_DAYS + 5) * DAY;
        c.hit(&a, now);
        c.prune(now);
        assert_eq!(c.total(&a), 1);
        c.prune(now + (KEEP_DAYS + 1) * DAY);
        assert_eq!(c.total(&a), 0);
        assert!(c.days.is_empty());
    }

    #[test]
    fn render_has_fields() {
        let mut c = Counter::default();
        let a = h('a');
        let now = 30 * DAY + 10;
        c.hit(&a, now);
        let j = render_all(&c, now, true);
        assert!(j.contains("\"public\":true"));
        assert!(j.contains("\"t\":1,\"d7\":1,\"d30\":1"));
        assert!(j.contains(&format!("\"{a}\"")));
        assert!(j.contains("\"s\":[0,0,0,0,0,0,0,0,0,0,0,0,0,1]"));
    }

    #[test]
    fn classify_counts_only_sd_and_asks_once() {
        use std::cell::Cell;
        let (sd, data) = (h('a'), h('b'));
        let asked = Cell::new(0);
        let is_sd = |x: &str| {
            asked.set(asked.get() + 1);
            x == sd
        };
        let mut sds = HashSet::new();
        let mut not_sd = HashSet::new();
        let p = vec![(sd.clone(), 10), (data.clone(), 11), (sd.clone(), 50), (data.clone(), 51)];
        let hits = classify(p, &is_sd, &mut sds, &mut not_sd);
        assert_eq!(hits, vec![(sd.clone(), 10), (sd.clone(), 50)]);
        assert_eq!(asked.get(), 2, "jeder Hash nur einmal geprüft");
        let hits = classify(vec![(sd.clone(), 70), (data.clone(), 71)], &is_sd, &mut sds, &mut not_sd);
        assert_eq!(hits, vec![(sd.clone(), 70)]);
        assert_eq!(asked.get(), 2, "bekannte Hashes werden nicht erneut geprüft");
    }

    #[test]
    fn hash_check() {
        assert!(is_hash(&h('f')));
        assert!(!is_hash(&h('g')));
        assert!(!is_hash("abc"));
        assert!(!is_hash(&h('A')));
    }
}
