//! Angaben zu Streams (Titel, Kanal, Vorschaubild, Claim-ID) auf dem Server merken, damit die Bibliothek
//! sie auf jedem Gerät kennt (Handy und PC) und nicht nur im Browser, der sie gesehen hat.
//!
//! Die Oberfläche schickt sie beim Laden eines Streams und für alles, was in der Bibliothek liegt.
//! Gespeichert wird in `stream_meta.tsv` (eine Zeile je Stream), höchstens `MAX` Einträge, die ältesten fliegen zuerst raus.
//! Ausgeliefert wird nur, was zu einem lokal vorhandenen Stream gehört.

use crate::hub::{parse_json, Json};
use crate::stats::json_str;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;

const FILE: &str = "stream_meta.tsv";
const MAX: usize = 50_000;
/// Höchstens so viele Einträge in einer Anfrage (die Oberfläche begrenzt Anfragen auf 16 KB).
pub const MAX_BATCH: usize = 16;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Meta {
    pub t: String,   // Titel
    pub th: String,  // Vorschaubild (https-Adresse)
    pub ch: String,  // Kanalname
    pub cid: String, // Kanal-Claim-ID
    pub rt: u64,     // Veröffentlicht (Unix-Zeit)
    pub id: String,  // Claim-ID des Videos
}

fn is_hash(s: &str) -> bool {
    s.len() == 96 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_claim_id(s: &str) -> bool {
    s.is_empty() || (s.len() == 40 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// Steuerzeichen (auch Tab und Zeilenumbruch) werden Leerzeichen, Rand abschneiden, auf `max` Zeichen kürzen.
pub fn clean(s: &str, max: usize) -> String {
    let t: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    t.trim().chars().take(max).collect()
}

impl Meta {
    /// Aus einem JSON-Objekt der Oberfläche; ungültige Teile werden geleert, nicht abgelehnt.
    fn from_json(v: &Json) -> Meta {
        let s = |k: &str, max: usize| v.get(k).and_then(|x| x.as_str()).map(|x| clean(x, max)).unwrap_or_default();
        let th = s("th", 400);
        let cid = s("cid", 40).to_ascii_lowercase();
        let id = s("id", 40).to_ascii_lowercase();
        Meta {
            t: s("t", 200),
            th: if th.starts_with("https://") { th } else { String::new() },
            ch: s("ch", 80),
            cid: if is_claim_id(&cid) { cid } else { String::new() },
            rt: v.get("rt").and_then(|x| x.as_f64()).filter(|n| *n >= 0.0 && *n < 4e9).map(|n| n as u64).unwrap_or(0),
            id: if is_claim_id(&id) { id } else { String::new() },
        }
    }

    fn is_empty(&self) -> bool {
        self.t.is_empty() && self.th.is_empty() && self.ch.is_empty() && self.cid.is_empty() && self.id.is_empty()
    }
}

/// Anfrage der Oberfläche: `{"<sd_hash>": {"t":…,"th":…,"ch":…,"cid":…,"rt":…,"id":…}, …}`.
pub fn parse_batch(body: &str) -> Result<Vec<(String, Meta)>, String> {
    let Json::Obj(items) = parse_json(body)? else { return Err("Objekt erwartet".into()) };
    if items.len() > MAX_BATCH {
        return Err("zu viele Einträge auf einmal".into());
    }
    let mut out = Vec::new();
    for (sd, v) in &items {
        let sd = sd.trim().to_ascii_lowercase();
        if !is_hash(&sd) {
            continue;
        }
        let m = Meta::from_json(v);
        if !m.is_empty() {
            out.push((sd, m));
        }
    }
    Ok(out)
}

#[derive(Default)]
pub struct Store {
    map: HashMap<String, (Meta, u64)>,
    seq: u64,
}

impl Store {
    /// Trägt ein; `true`, wenn sich etwas geändert hat. Leere Felder überschreiben vorhandene nicht.
    pub fn put(&mut self, sd: &str, new: Meta) -> bool {
        let merged = match self.map.get(sd) {
            Some((old, _)) => Meta {
                t: if new.t.is_empty() { old.t.clone() } else { new.t },
                th: if new.th.is_empty() { old.th.clone() } else { new.th },
                ch: if new.ch.is_empty() { old.ch.clone() } else { new.ch },
                cid: if new.cid.is_empty() { old.cid.clone() } else { new.cid },
                rt: if new.rt == 0 { old.rt } else { new.rt },
                id: if new.id.is_empty() { old.id.clone() } else { new.id },
            },
            None => new,
        };
        if self.map.get(sd).map(|(o, _)| o == &merged).unwrap_or(false) {
            return false;
        }
        self.seq += 1;
        self.map.insert(sd.to_string(), (merged, self.seq));
        while self.map.len() > MAX {
            let oldest = self.map.iter().min_by_key(|(_, (_, s))| *s).map(|(k, _)| k.clone());
            match oldest {
                Some(k) => {
                    self.map.remove(&k);
                }
                None => break,
            }
        }
        true
    }

    pub fn to_tsv(&self) -> String {
        let mut rows: Vec<(&String, &(Meta, u64))> = self.map.iter().collect();
        rows.sort_by_key(|(_, (_, s))| *s);
        let mut out = String::new();
        for (sd, (m, _)) in rows {
            out.push_str(&format!("{sd}\t{}\t{}\t{}\t{}\t{}\t{}\n", m.t, m.th, m.ch, m.cid, m.rt, m.id));
        }
        out
    }

    pub fn from_tsv(text: &str) -> Store {
        let mut s = Store::default();
        for l in text.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() != 7 || !is_hash(f[0]) {
                continue;
            }
            let m = Meta { t: clean(f[1], 200), th: f[2].to_string(), ch: clean(f[3], 80), cid: f[4].to_string(), rt: f[5].parse().unwrap_or(0), id: f[6].to_string() };
            s.put(f[0], m);
        }
        s
    }

    /// JSON für die Oberfläche, nur Einträge, für die `keep` wahr ist (lokal vorhandene Streams).
    pub fn json(&self, keep: &dyn Fn(&str) -> bool) -> String {
        let mut rows: Vec<(&String, &Meta)> = self.map.iter().filter(|(k, _)| keep(k)).map(|(k, (m, _))| (k, m)).collect();
        rows.sort_by(|a, b| a.0.cmp(b.0));
        let items: Vec<String> = rows
            .iter()
            .map(|(sd, m)| {
                format!(
                    "{}:{{\"t\":{},\"th\":{},\"ch\":{},\"cid\":{},\"rt\":{},\"id\":{}}}",
                    json_str(sd),
                    json_str(&m.t),
                    json_str(&m.th),
                    json_str(&m.ch),
                    json_str(&m.cid),
                    m.rt,
                    json_str(&m.id)
                )
            })
            .collect();
        format!("{{\"ok\":true,\"meta\":{{{}}}}}", items.join(","))
    }
}

/// Zuletzt gebraucht, Angaben
static STORE: Mutex<Option<(Instant, Store)>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    let mut g = STORE.lock().unwrap_or_else(|e| e.into_inner());
    let st = g.get_or_insert_with(|| (Instant::now(), Store::from_tsv(&std::fs::read_to_string(FILE).unwrap_or_default())));
    st.0 = Instant::now();
    f(&mut st.1)
}

/// Die letzte Änderung steht nur im Speicher, das Schreiben schlug fehl (Platte voll).
static UNSAVED: AtomicBool = AtomicBool::new(false);

/// Alle zwei Minuten: Nach zehn Minuten ohne Frage reicht die Datei, darin steht jede Änderung sofort.
pub fn tidy() {
    let mut g = STORE.lock().unwrap_or_else(|e| e.into_inner());
    if !UNSAVED.load(Ordering::Relaxed) && g.as_ref().is_some_and(|x| x.0.elapsed().as_secs() >= 600) {
        *g = None;
    }
}

/// Veröffentlichungszeit (Unix-Sekunden) eines Streams laut gemerkten Angaben, 0 wenn unbekannt.
pub fn get(sd: &str) -> Option<Meta> {
    with(|s| s.map.get(sd).map(|(m, _)| m.clone()))
}

/// Welche Streams zu diesen Kanälen gehören: SD-Hash und Kanal.
pub fn of_channels(ids: &std::collections::HashSet<&str>) -> HashMap<String, String> {
    with(|s| s.map.iter().filter(|(_, (m, _))| ids.contains(m.cid.as_str())).map(|(sd, (m, _))| (sd.clone(), m.cid.clone())).collect())
}

pub fn release_time(sd: &str) -> u64 {
    with(|s| s.map.get(sd).map(|(m, _)| m.rt).unwrap_or(0))
}

fn save(text: &str) {
    let tmp = format!("{FILE}.tmp");
    let done = std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, FILE)).is_ok();
    UNSAVED.store(!done, Ordering::Relaxed);
}

/// Anfrage der Oberfläche verarbeiten. Gibt die Zahl geänderter Einträge zurück.
pub fn put_body(body: &str) -> Result<usize, String> {
    let batch = parse_batch(body)?;
    let (changed, text) = with(|st| {
        let mut n = 0;
        for (sd, m) in batch {
            if st.put(&sd, m) {
                n += 1;
            }
        }
        (n, if n > 0 { Some(st.to_tsv()) } else { None })
    });
    if let Some(t) = text {
        save(&t);
    }
    Ok(changed)
}

/// Angaben zu Videos, die der Node selbst dazulegt (ganze Kanäle). Nur was noch fehlt, und nur solange reichlich Platz ist, damit
/// ein großer Kanal nicht alles andere verdrängt.
pub fn fill(list: Vec<(String, Meta)>) {
    let text = with(|st| {
        let mut n = false;
        for (sd, mut m) in list {
            if st.map.len() < MAX * 4 / 5 && !st.map.contains_key(&sd) {
                m.t = clean(&m.t, 200);
                m.ch = clean(&m.ch, 80);
                if !m.th.starts_with("https://") || m.th.len() > 400 || m.th.contains(char::is_control) {
                    m.th.clear();
                }
                n |= st.put(&sd, m);
            }
        }
        n.then(|| st.to_tsv())
    });
    if let Some(t) = text {
        save(&t);
    }
}

/// Alle Angaben zu Streams, die auf diesem Node liegen.
pub fn json_local() -> String {
    with(|st| st.json(&|sd| crate::shelf::exists(sd)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(c: char) -> String {
        c.to_string().repeat(96)
    }

    #[test]
    fn bereinigen() {
        assert_eq!(clean("  a\tb\nc\r\u{0}d  ", 50), "a b c  d");
        assert_eq!(clean("äöüß€", 3), "äöü");
        assert_eq!(clean("", 5), "");
    }

    #[test]
    fn anfrage_pruefen() {
        let id = "a".repeat(40);
        let body = format!(
            "{{\"{0}\":{{\"t\":\"Titel\\tmit Tab\",\"th\":\"https://x.example/a.jpg\",\"ch\":\"@kanal\",\"cid\":\"{1}\",\"rt\":1700000000,\"id\":\"{1}\"}},\"kaputt\":{{\"t\":\"x\"}},\"{2}\":{{\"th\":\"http://unsicher/a.jpg\",\"cid\":\"zzz\",\"rt\":-5}}}}",
            h('1'),
            id,
            h('2')
        );
        let b = parse_batch(&body).unwrap();
        assert_eq!(b.len(), 1, "Eintrag ohne gültigen Hash und ohne brauchbare Felder fällt weg");
        assert_eq!(b[0].0, h('1'));
        assert_eq!(b[0].1.t, "Titel mit Tab");
        assert_eq!(b[0].1.th, "https://x.example/a.jpg");
        assert_eq!(b[0].1.cid, id);
        assert_eq!(b[0].1.rt, 1_700_000_000);
        // http-Bild, ungültige Claim-ID und negative Zeit werden geleert
        let m = Meta::from_json(&parse_json("{\"th\":\"http://x/a.jpg\",\"cid\":\"zzz\",\"rt\":-5,\"t\":\"ok\"}").unwrap());
        assert_eq!((m.th.as_str(), m.cid.as_str(), m.rt, m.t.as_str()), ("", "", 0, "ok"));
        assert!(parse_batch("[1]").is_err());
        assert!(parse_batch("kein json").is_err());
    }

    #[test]
    fn zu_viele_eintraege() {
        let mut parts = Vec::new();
        for i in 0..=MAX_BATCH {
            parts.push(format!("\"{}\":{{\"t\":\"x\"}}", format!("{:096x}", i)));
        }
        assert!(parse_batch(&format!("{{{}}}", parts.join(","))).is_err());
    }

    #[test]
    fn zusammenfuehren_und_aendern() {
        let mut s = Store::default();
        let a = Meta { t: "Titel".into(), ch: "@k".into(), ..Default::default() };
        assert!(s.put(&h('1'), a.clone()));
        assert!(!s.put(&h('1'), a), "gleiche Angaben ändern nichts");
        // spätere Anfrage mit leerem Titel löscht den Titel nicht, ergänzt aber das Bild
        let b = Meta { th: "https://x/a.jpg".into(), ..Default::default() };
        assert!(s.put(&h('1'), b));
        let j = s.json(&|_| true);
        assert!(j.contains("\"t\":\"Titel\"") && j.contains("https://x/a.jpg"), "{j}");
    }

    #[test]
    fn datei_hin_und_zurueck() {
        let mut s = Store::default();
        s.put(&h('1'), Meta { t: "Ä \"Titel\"".into(), th: "https://x/a.jpg".into(), ch: "@k".into(), cid: "b".repeat(40), rt: 5, id: "c".repeat(40) });
        s.put(&h('2'), Meta { t: "Zwei".into(), ..Default::default() });
        let text = s.to_tsv();
        assert_eq!(text.lines().count(), 2);
        let r = Store::from_tsv(&text);
        assert_eq!(r.to_tsv(), text);
        // kaputte Zeilen werden übersprungen
        let r2 = Store::from_tsv(&format!("müll\n{}\nnoch\tmehr\n", text.lines().next().unwrap()));
        assert_eq!(r2.map.len(), 1);
    }

    #[test]
    fn aelteste_fliegen_raus_und_filter() {
        let mut s = Store::default();
        for i in 0..MAX + 10 {
            s.put(&format!("{:096x}", i), Meta { t: format!("t{i}"), ..Default::default() });
        }
        assert_eq!(s.map.len(), MAX);
        assert!(!s.map.contains_key(&format!("{:096x}", 0)));
        assert!(s.map.contains_key(&format!("{:096x}", MAX + 9)));
        let only = format!("{:096x}", MAX + 9);
        let j = s.json(&|k| k == only);
        assert!(j.contains(&only) && j.matches("\"t\":").count() == 1, "{j}");
        assert!(parse_json(&j).is_ok());
    }
}
