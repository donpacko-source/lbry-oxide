//! Protokoll der Blob-Abrufe für die Seite „Blobs“: was läuft gerade, was kam wovon, was ist fehlgeschlagen.
//! Alles im Speicher und begrenzt (letzte 200 Ereignisse, höchstens 500 gemerkte Fehler), nichts davon wird gespeichert.
//! Nur Standardbibliothek, damit sich das Modul einzeln testen lässt.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

pub const MAX_EVENTS: usize = 200;
pub const MAX_FAILED: usize = 500;
pub const MAX_RUNNING: usize = 64;

#[derive(Clone, Debug)]
pub struct Event {
    pub at: u64,
    pub blob: String,
    pub sd: String,
    pub num: i64,
    pub peer: String,
    pub ok: bool,
    pub kind: &'static str,
    pub bytes: u64,
    pub ms: u64,
}

#[derive(Clone, Debug)]
pub struct Failed {
    pub blob: String,
    pub sd: String,
    pub num: i64,
    pub peer: String,
    pub kind: &'static str,
    pub tries: u32,
    pub at: u64,
}

#[derive(Clone, Debug)]
pub struct Running {
    pub blob: String,
    pub sd: String,
    pub num: i64,
    pub peer: String,
    pub since: u64,
}

/// Summe der Abrufe je Peer für einen Stream (für die Quellen-Box am Player).
#[derive(Clone, Debug, Default)]
pub struct Agg {
    pub ok: u32,
    pub fail: u32,
    pub bytes: u64,
    pub ms: u64,
    pub last: u64,
    pub last_bps: u64,
}

pub const MAX_AGG_STREAMS: usize = 40;
pub const MAX_AGG_PEERS: usize = 48;

#[derive(Default)]
struct Inner {
    events: VecDeque<Event>,
    failed: HashMap<String, Failed>,
    running: Vec<Running>,
    agg: HashMap<String, (u64, HashMap<String, Agg>)>,
}

static T: Mutex<Option<Inner>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Inner) -> R) -> R {
    let mut g = T.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(Inner::default))
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Fehlertext des Abrufs in eine kurze Art übersetzen.
pub fn classify(err: &str) -> &'static str {
    let e = err.to_ascii_lowercase();
    if e.contains("timed out") || e.contains("timeout") || e.contains("zeit") || e.contains("wouldblock") || e.contains("temporarily unavailable") {
        "timeout"
    } else if e.contains("hash") && (e.contains("!=") || e.contains("passt") || e.contains("mismatch") || e.contains("falsch")) {
        "hash"
    } else if e.contains("miss ") || e.contains("not found") || e.contains("nicht vorhanden") {
        "missing"
    } else if e.contains("refused") || e.contains("abgewiesen") || e.contains("reset") || e.contains("broken pipe") || e.contains("full") || e.contains("voll") {
        "busy"
    } else {
        "other"
    }
}

/// Ein Abruf beginnt.
pub fn begin(blob: &str, sd: &str, num: i64, peer: &str) {
    with(|t| {
        t.running.retain(|r| r.blob != blob || r.peer != peer);
        if t.running.len() >= MAX_RUNNING {
            t.running.remove(0);
        }
        t.running.push(Running { blob: blob.into(), sd: sd.into(), num, peer: peer.into(), since: now() });
    })
}

/// Ein Abruf zählt nicht: Ein anderer war schneller.
pub fn dropped(blob: &str, peer: &str) {
    with(|t| t.running.retain(|r| r.blob != blob || r.peer != peer))
}

/// Ein Abruf endet (`err` = None bei Erfolg).
pub fn end(blob: &str, sd: &str, num: i64, peer: &str, err: Option<&str>, bytes: u64, ms: u64) {
    with(|t| {
        t.running.retain(|r| r.blob != blob || r.peer != peer);
        let (ok, kind) = match err {
            None => (true, "ok"),
            Some(e) => (false, classify(e)),
        };
        t.events.push_back(Event { at: now(), blob: blob.into(), sd: sd.into(), num, peer: peer.into(), ok, kind, bytes, ms });
        if !sd.is_empty() {
            if t.agg.len() >= MAX_AGG_STREAMS && !t.agg.contains_key(sd) {
                if let Some(old) = t.agg.iter().min_by_key(|(_, v)| v.0).map(|(k, _)| k.clone()) {
                    t.agg.remove(&old);
                }
            }
            let e = t.agg.entry(sd.to_string()).or_insert_with(|| (0, HashMap::new()));
            e.0 = now();
            if e.1.contains_key(peer) || e.1.len() < MAX_AGG_PEERS {
                let a = e.1.entry(peer.to_string()).or_default();
                if ok {
                    a.ok += 1;
                    a.bytes += bytes;
                    a.ms += ms;
                    a.last_bps = if ms > 0 { bytes.saturating_mul(1000) / ms } else { 0 };
                } else {
                    a.fail += 1;
                }
                a.last = now();
            }
        }
        while t.events.len() > MAX_EVENTS {
            t.events.pop_front();
        }
        if ok {
            t.failed.remove(blob);
        } else {
            if t.failed.len() >= MAX_FAILED && !t.failed.contains_key(blob) {
                // ältesten Eintrag verwerfen
                if let Some(old) = t.failed.iter().min_by_key(|(_, f)| f.at).map(|(k, _)| k.clone()) {
                    t.failed.remove(&old);
                }
            }
            let e = t.failed.entry(blob.to_string()).or_insert(Failed { blob: blob.into(), sd: sd.into(), num, peer: peer.into(), kind, tries: 0, at: 0 });
            e.tries += 1;
            e.kind = kind;
            e.peer = peer.into();
            e.at = now();
        }
    })
}

/// Fehler vergessen (z. B. „Liste leeren“ oder weil der Blob inzwischen da ist).
pub fn clear_failed() {
    with(|t| t.failed.clear())
}

pub fn forget(blob: &str) {
    with(|t| {
        t.failed.remove(blob);
    })
}

/// Abrufe je Peer für einen Stream (seit Start des Nodes).
pub fn source_agg(sd: &str) -> Vec<(String, Agg)> {
    with(|t| t.agg.get(sd).map(|v| v.1.iter().map(|(k, a)| (k.clone(), a.clone())).collect()).unwrap_or_default())
}

pub fn snapshot() -> (Vec<Event>, Vec<Failed>, Vec<Running>) {
    with(|t| {
        let mut f: Vec<Failed> = t.failed.values().cloned().collect();
        f.sort_by(|a, b| b.at.cmp(&a.at));
        (t.events.iter().rev().cloned().collect(), f, t.running.clone())
    })
}

/// Zustand je Blob eines Streams für die Punktanzeige: `1` da, `p` lädt gerade, `f` fehlgeschlagen, `0` fehlt.
pub fn state_char(have: bool, blob: &str, running: &[Running], failed: &HashMap<String, Failed>) -> char {
    if have {
        '1'
    } else if running.iter().any(|r| r.blob == blob) {
        'p'
    } else if failed.contains_key(blob) {
        'f'
    } else {
        '0'
    }
}

pub fn failed_map() -> HashMap<String, Failed> {
    with(|t| t.failed.clone())
}

pub fn running_list() -> Vec<Running> {
    with(|t| t.running.clone())
}

fn js(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => o.push(' '),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Kurzform eines Hashs für die Anzeige.
pub fn short(h: &str) -> String {
    if h.len() > 12 { format!("{}…{}", &h[..4], &h[h.len() - 4..]) } else { h.to_string() }
}

/// JSON für die Seite. `ok_min`/`fail_min`: Zahlen der letzten 10 Minuten.
pub fn json() -> String {
    let (ev, failed, running) = snapshot();
    // Blobs, die inzwischen doch da sind (auf anderem Weg gekommen), gelten nicht mehr als Fehler.
    let failed: Vec<Failed> = failed
        .into_iter()
        .filter(|f| {
            let there = crate::shelf::exists(&f.blob);
            if there {
                forget(&f.blob);
            }
            !there
        })
        .collect();
    let cut = now().saturating_sub(600);
    let ok10 = ev.iter().filter(|e| e.ok && e.at >= cut).count();
    let fail10 = ev.iter().filter(|e| !e.ok && e.at >= cut).count();
    let peers: std::collections::HashSet<&str> = ev.iter().filter(|e| e.at >= cut).map(|e| e.peer.as_str()).collect();
    let evs: Vec<String> = ev
        .iter()
        .take(60)
        .map(|e| {
            format!(
                "{{\"at\":{},\"blob\":{},\"sd\":{},\"num\":{},\"peer\":{},\"ok\":{},\"kind\":{},\"bytes\":{},\"ms\":{}}}",
                e.at, js(&e.blob), js(&e.sd), e.num, js(&e.peer), e.ok, js(e.kind), e.bytes, e.ms
            )
        })
        .collect();
    let fs: Vec<String> = failed
        .iter()
        .take(100)
        .map(|f| {
            format!(
                "{{\"blob\":{},\"sd\":{},\"num\":{},\"peer\":{},\"kind\":{},\"tries\":{},\"at\":{}}}",
                js(&f.blob), js(&f.sd), f.num, js(&f.peer), js(f.kind), f.tries, f.at
            )
        })
        .collect();
    let rs: Vec<String> = running
        .iter()
        .map(|r| format!("{{\"blob\":{},\"sd\":{},\"num\":{},\"peer\":{},\"since\":{}}}", js(&r.blob), js(&r.sd), r.num, js(&r.peer), r.since))
        .collect();
    format!(
        "{{\"ok\":true,\"now\":{},\"running\":[{}],\"events\":[{}],\"failed\":[{}],\"ok10\":{},\"fail10\":{},\"peers10\":{}}}",
        now(),
        rs.join(","),
        evs.join(","),
        fs.join(","),
        ok10,
        fail10,
        peers.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arten() {
        assert_eq!(classify("Resource temporarily unavailable (os error 11)"), "timeout");
        assert_eq!(classify("timed out"), "timeout");
        assert_eq!(classify("antwort hash aa != bb"), "hash");
        assert_eq!(classify("miss abc: blob not found"), "missing");
        assert_eq!(classify("Connection refused"), "busy");
        assert_eq!(classify("irgendwas"), "other");
    }

    #[test]
    fn ablauf_und_grenzen() {
        // gemeinsamer Zustand: Test bleibt in einer Funktion
        clear_failed();
        begin("b1", "sd1", 3, "1.2.3.4:3333");
        assert_eq!(running_list().len(), 1);
        end("b1", "sd1", 3, "1.2.3.4:3333", Some("timed out"), 0, 8000);
        assert!(running_list().is_empty());
        let (ev, f, _) = snapshot();
        assert_eq!(ev[0].kind, "timeout");
        assert!(!ev[0].ok);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].tries, 1);
        end("b1", "sd1", 3, "5.6.7.8:3333", Some("miss x: not found"), 0, 100);
        assert_eq!(failed_map()["b1"].tries, 2);
        assert_eq!(failed_map()["b1"].kind, "missing");
        // Erfolg räumt den Fehler weg
        end("b1", "sd1", 3, "9.9.9.9:3333", None, 2_000_000, 900);
        assert!(failed_map().get("b1").is_none());

        for i in 0..(MAX_EVENTS + 50) {
            end(&format!("e{i}"), "sd", i as i64, "p", None, 1, 1);
        }
        assert_eq!(snapshot().0.len(), MAX_EVENTS);
        for i in 0..(MAX_FAILED + 20) {
            end(&format!("f{i}"), "sd", i as i64, "p", Some("x"), 0, 1);
        }
        assert!(failed_map().len() <= MAX_FAILED);
        for i in 0..(MAX_RUNNING + 10) {
            begin(&format!("r{i}"), "sd", 0, "p");
        }
        assert!(running_list().len() <= MAX_RUNNING);
        clear_failed();
        assert!(failed_map().is_empty());
    }

    #[test]
    fn punkte_und_json() {
        let mut f = HashMap::new();
        f.insert("bad".to_string(), Failed { blob: "bad".into(), sd: "s".into(), num: 1, peer: "p".into(), kind: "other", tries: 1, at: 1 });
        let r = vec![Running { blob: "run".into(), sd: "s".into(), num: 2, peer: "p".into(), since: 1 }];
        assert_eq!(state_char(true, "x", &r, &f), '1');
        assert_eq!(state_char(false, "run", &r, &f), 'p');
        assert_eq!(state_char(false, "bad", &r, &f), 'f');
        assert_eq!(state_char(false, "other", &r, &f), '0');
        assert_eq!(short("abcdef0123456789"), "abcd…6789");
        assert_eq!(short("abc"), "abc");
        let j = json();
        assert!(j.starts_with("{\"ok\":true"));
        assert!(j.contains("\"events\":["));
        assert_eq!(js("a\"b\nc"), "\"a\\\"b c\"");
    }

    #[test]
    fn quellen_summe() {
        end("b1", "sdx", 0, "1.2.3.4:5567", None, 2_000_000, 1000);
        end("b2", "sdx", 1, "1.2.3.4:5567", None, 2_000_000, 1000);
        end("b3", "sdx", 2, "5.6.7.8:5567", Some("timed out"), 0, 10);
        let mut v = source_agg("sdx");
        v.sort_by(|a, c| a.0.cmp(&c.0));
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].1.ok, v[0].1.bytes, v[0].1.ms, v[0].1.last_bps), (2, 4_000_000, 2000, 2_000_000));
        assert_eq!((v[1].1.ok, v[1].1.fail), (0, 1));
        assert!(source_agg("unbekannt").is_empty());
    }
}
