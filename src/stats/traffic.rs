//! Traffic-Buchhaltung: gesendete und empfangene Daten je Tag, Monat und Jahr (bleibt über Neustarts erhalten),
//! offene Verbindungen und Summen je Peer. Nur std, keine Abhängigkeiten.
//!
//! Gezählt werden Blob-Bytes (Nutzdaten), getrennt nach
//!   tx  = an andere Nodes gesendet (unser Blob-Server),
//!   rx  = von anderen Nodes geladen (unsere Downloads),
//!   web = an Browser ausgeliefert (Oberfläche, Gäste, Player).
//! Tage und Monate gelten nach UTC. DHT, Hub-Abfragen und Protokollkopf sind nicht eingerechnet.
//! Datei `traffic.dat`, eine Zeile je Eintrag: `s <Zeit>`, `d <Tag> tx rx web`, `m <Monat> tx rx web`, `p <IP> tx rx tx_blobs rx_blobs zuletzt`.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const FILE: &str = "traffic.dat";
const MAX_DAYS: usize = 800;
const MAX_PEERS: usize = 1000;
const MAX_CONNS: usize = 400;
const HOURS: usize = 48;
const RATE_SECS: u64 = 10; // Mittelwert der aktuellen Geschwindigkeit
const KEEP_SECS: usize = 60;
const SAVE_EVERY_SECS: u64 = 30;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Tx,
    Rx,
    Web,
}

#[derive(Default, Clone, Copy)]
struct Tot {
    tx: u64,
    rx: u64,
    web: u64,
}

#[derive(Default, Clone)]
struct PeerT {
    tx: u64,
    rx: u64,
    tx_blobs: u64,
    rx_blobs: u64,
    last: u64,
}

struct Conn {
    id: u64,
    kind: &'static str, // in | out | web
    addr: String,
    since: u64,
    tx: u64,
    rx: u64,
}

#[derive(Default)]
struct Inner {
    since: u64,
    days: HashMap<String, Tot>,
    /// Tag -> Anzahl verschiedener Adressen, die an diesem Tag Blobs von uns geholt haben.
    pdays: HashMap<String, u32>,
    /// Adressen von heute (nicht gespeichert, nur zum Zählen).
    pseen: (String, std::collections::HashSet<String>),
    months: HashMap<String, Tot>,
    peers: HashMap<String, PeerT>,
    hours: Vec<(u64, u64, u64)>, // (Stunden-Index, tx, rx), höchstens HOURS
    secs: Vec<(u64, Tot)>,       // letzte Sekunden für die aktuelle Geschwindigkeit
    session: Tot,
    conns: Vec<Conn>,
    next_id: u64,
    dirty: bool,
    loaded: bool,
    saver: bool,
}

static S: OnceLock<Mutex<Inner>> = OnceLock::new();

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// (Jahr, Monat, Tag) nach UTC aus Unix-Sekunden.
fn civil(t: u64) -> (i64, u32, u32) {
    let z = (t / 86400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn day_key(t: u64) -> String {
    let (y, m, d) = civil(t);
    format!("{y:04}-{m:02}-{d:02}")
}

fn month_key(t: u64) -> String {
    let (y, m, _) = civil(t);
    format!("{y:04}-{m:02}")
}

fn ip_only(addr: &str) -> String {
    let a = addr.trim();
    if let Some(rest) = a.strip_prefix('[') {
        return match rest.find(']') {
            Some(i) => format!("[{}]", &rest[..i]),
            None => a.to_string(),
        };
    }
    match a.rfind(':') {
        Some(i) if a.matches(':').count() == 1 => a[..i].to_string(),
        _ => a.to_string(),
    }
}

fn with<R>(f: impl FnOnce(&mut Inner) -> R) -> R {
    let m = S.get_or_init(|| Mutex::new(Inner::default()));
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    if !g.loaded {
        g.loaded = true;
        if let Ok(text) = std::fs::read_to_string(FILE) {
            parse_into(&mut g, &text);
        }
        if g.since == 0 {
            g.since = now();
        }
    }
    if !g.saver {
        g.saver = true;
        crate::thr::spawn(|| loop {
            crate::resources::sleep_aligned(SAVE_EVERY_SECS);
            save_now();
        });
    }
    f(&mut g)
}

fn num(s: Option<&str>) -> u64 {
    s.and_then(|v| v.parse::<u64>().ok()).unwrap_or(0)
}

fn valid_day(k: &str) -> bool {
    k.len() == 10 && k.as_bytes()[4] == b'-' && k.as_bytes()[7] == b'-' && k.bytes().all(|b| b.is_ascii_digit() || b == b'-')
}

fn valid_month(k: &str) -> bool {
    k.len() == 7 && k.as_bytes()[4] == b'-' && k.bytes().all(|b| b.is_ascii_digit() || b == b'-')
}

fn parse_into(i: &mut Inner, text: &str) {
    for line in text.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("s") => i.since = num(it.next()),
            Some("d") => {
                if let Some(k) = it.next().filter(|k| valid_day(k)) {
                    i.days.insert(k.to_string(), Tot { tx: num(it.next()), rx: num(it.next()), web: num(it.next()) });
                }
            }
            Some("q") => {
                if let Some(k) = it.next().filter(|k| valid_day(k)) {
                    i.pdays.insert(k.to_string(), num(it.next()) as u32);
                }
            }
            Some("m") => {
                if let Some(k) = it.next().filter(|k| valid_month(k)) {
                    i.months.insert(k.to_string(), Tot { tx: num(it.next()), rx: num(it.next()), web: num(it.next()) });
                }
            }
            Some("p") => {
                if let Some(ip) = it.next() {
                    let p = PeerT { tx: num(it.next()), rx: num(it.next()), tx_blobs: num(it.next()), rx_blobs: num(it.next()), last: num(it.next()) };
                    i.peers.insert(ip.to_string(), p);
                }
            }
            _ => {}
        }
    }
}

fn serialize(i: &Inner) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "s {}", i.since);
    let mut days: Vec<_> = i.days.iter().collect();
    days.sort_by(|a, b| a.0.cmp(b.0));
    for (k, t) in days {
        let _ = writeln!(out, "d {k} {} {} {}", t.tx, t.rx, t.web);
    }
    let mut pd: Vec<_> = i.pdays.iter().collect();
    pd.sort();
    for (k, n) in pd {
        let _ = writeln!(out, "q {k} {n}");
    }
    let mut months: Vec<_> = i.months.iter().collect();
    months.sort_by(|a, b| a.0.cmp(b.0));
    for (k, t) in months {
        let _ = writeln!(out, "m {k} {} {} {}", t.tx, t.rx, t.web);
    }
    for (ip, p) in &i.peers {
        let _ = writeln!(out, "p {ip} {} {} {} {} {}", p.tx, p.rx, p.tx_blobs, p.rx_blobs, p.last);
    }
    out
}

fn prune(i: &mut Inner) {
    if i.days.len() > MAX_DAYS {
        let mut keys: Vec<String> = i.days.keys().cloned().collect();
        keys.sort();
        let drop = keys.len() - MAX_DAYS;
        for k in keys.into_iter().take(drop) {
            i.days.remove(&k);
        }
    }
    if i.pdays.len() > MAX_DAYS {
        let mut keys: Vec<String> = i.pdays.keys().cloned().collect();
        keys.sort();
        let drop = keys.len() - MAX_DAYS;
        for k in keys.into_iter().take(drop) {
            i.pdays.remove(&k);
        }
    }
    while i.peers.len() > MAX_PEERS {
        let oldest = i.peers.iter().min_by_key(|(_, p)| p.last).map(|(k, _)| k.clone());
        match oldest {
            Some(k) => {
                i.peers.remove(&k);
            }
            None => break,
        }
    }
}

/// Schreibt die Datei, wenn sich etwas geändert hat (erst Temp-Datei, dann umbenennen).
pub fn save_now() {
    let text = {
        let m = S.get_or_init(|| Mutex::new(Inner::default()));
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        if !g.dirty || !g.loaded {
            return;
        }
        g.dirty = false;
        prune(&mut g);
        serialize(&g)
    };
    let tmp = format!("{FILE}.tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, FILE);
    }
}

fn add_at(i: &mut Inner, kind: Kind, addr: Option<&str>, bytes: u64, t: u64) {
    if bytes == 0 {
        return;
    }
    let add = |tot: &mut Tot| match kind {
        Kind::Tx => tot.tx += bytes,
        Kind::Rx => tot.rx += bytes,
        Kind::Web => tot.web += bytes,
    };
    add(&mut i.session);
    if i.secs.last().map(|x| x.0) != Some(t) {
        i.secs.push((t, Tot::default()));
        while i.secs.len() > KEEP_SECS {
            i.secs.remove(0);
        }
    }
    if let Some(last) = i.secs.last_mut() {
        add(&mut last.1);
    }
    add(i.days.entry(day_key(t)).or_default());
    add(i.months.entry(month_key(t)).or_default());
    if kind != Kind::Web {
        let h = t / 3600;
        if i.hours.last().map(|x| x.0) != Some(h) {
            i.hours.push((h, 0, 0));
            while i.hours.len() > HOURS {
                i.hours.remove(0);
            }
        }
        if let Some(last) = i.hours.last_mut() {
            if kind == Kind::Tx {
                last.1 += bytes;
            } else {
                last.2 += bytes;
            }
        }
    }
    if let (Some(a), true) = (addr, kind != Kind::Web) {
        let ip = ip_only(a);
        let p = i.peers.entry(ip.clone()).or_default();
        p.last = t;
        if kind == Kind::Tx {
            p.tx += bytes;
            p.tx_blobs += 1;
            let dk = day_key(t);
            if i.pseen.0 != dk {
                i.pseen = (dk.clone(), Default::default());
                // nach Neustart: schon gezählte Adressen dieses Tages sind unbekannt, der Zähler wächst nur
            }
            if !ip.starts_with("127.") && i.pseen.1.len() < 5000 && i.pseen.1.insert(ip.clone()) {
                *i.pdays.entry(dk).or_insert(0) += 1;
            }
        } else {
            p.rx += bytes;
            p.rx_blobs += 1;
        }
        let want = if kind == Kind::Tx { "in" } else { "out" };
        for c in i.conns.iter_mut().filter(|c| c.kind == want && ip_only(&c.addr) == ip) {
            if kind == Kind::Tx {
                c.tx += bytes;
            } else {
                c.rx += bytes;
            }
        }
    }
    i.dirty = true;
}

/// Ein Blob wurde an einen anderen Node gesendet.
pub fn tx(addr: &str, bytes: u64) {
    with(|i| add_at(i, Kind::Tx, Some(addr), bytes, now()));
}

/// Ein Blob wurde von einem anderen Node geladen.
pub fn rx(addr: &str, bytes: u64) {
    with(|i| add_at(i, Kind::Rx, Some(addr), bytes, now()));
}

/// Daten gingen an einen Browser (Oberfläche, Gast, Player). `guard` ist die zugehörige offene Verbindung.
pub fn web(guard: &ConnGuard, bytes: u64) {
    with(|i| {
        add_at(i, Kind::Web, None, bytes, now());
        let id = guard.id;
        if let Some(c) = i.conns.iter_mut().find(|c| c.id == id) {
            c.tx += bytes;
        }
    });
}

/// Hält eine offene Verbindung in der Liste; beim Ende (Drop) verschwindet sie.
pub struct ConnGuard {
    id: u64,
}

impl Drop for ConnGuard {
    fn drop(&mut self) {
        let id = self.id;
        with(|i| i.conns.retain(|c| c.id != id));
    }
}

/// Meldet eine offene Verbindung an. `kind`: "in" (eingehend, Blob-Server), "out" (wir laden), "web" (Browser).
pub fn conn_open(kind: &'static str, addr: &str) -> ConnGuard {
    with(|i| {
        i.next_id += 1;
        let id = i.next_id;
        if i.conns.len() < MAX_CONNS {
            i.conns.push(Conn { id, kind, addr: addr.to_string(), since: now(), tx: 0, rx: 0 });
        }
        ConnGuard { id }
    })
}

fn jstr(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => {}
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn tot_json(t: &Tot) -> String {
    format!("{{\"tx\":{},\"rx\":{},\"web\":{}}}", t.tx, t.rx, t.web)
}

fn rows(map: &HashMap<String, Tot>, last: usize) -> String {
    let mut v: Vec<_> = map.iter().collect();
    v.sort_by(|a, b| a.0.cmp(b.0));
    let skip = v.len().saturating_sub(last);
    v.iter().skip(skip).map(|(k, t)| format!("[{},{},{},{}]", jstr(k), t.tx, t.rx, t.web)).collect::<Vec<_>>().join(",")
}

/// Durchschnitt der letzten RATE_SECS Sekunden in Bytes pro Sekunde.
fn rate_at(i: &Inner, t: u64) -> Tot {
    let from = t.saturating_sub(RATE_SECS - 1);
    let mut sum = Tot::default();
    for (s, v) in &i.secs {
        if *s >= from && *s <= t {
            sum.tx += v.tx;
            sum.rx += v.rx;
            sum.web += v.web;
        }
    }
    Tot { tx: sum.tx / RATE_SECS, rx: sum.rx / RATE_SECS, web: sum.web / RATE_SECS }
}

fn json_at(i: &Inner, t: u64) -> String {
    let today = i.days.get(&day_key(t)).copied().unwrap_or_default();
    let month = i.months.get(&month_key(t)).copied().unwrap_or_default();
    let mut years: HashMap<String, Tot> = HashMap::new();
    for (k, v) in &i.months {
        let y = years.entry(k[..4].to_string()).or_default();
        y.tx += v.tx;
        y.rx += v.rx;
        y.web += v.web;
    }
    let mut all = Tot::default();
    for v in i.months.values() {
        all.tx += v.tx;
        all.rx += v.rx;
        all.web += v.web;
    }
    let hours = i.hours.iter().map(|h| format!("[{},{},{}]", h.0, h.1, h.2)).collect::<Vec<_>>().join(",");
    let mut conns: Vec<&Conn> = i.conns.iter().collect();
    conns.sort_by_key(|c| (c.kind, std::cmp::Reverse(c.since)));
    let conns = conns
        .iter()
        .map(|c| format!("{{\"k\":{},\"a\":{},\"age\":{},\"tx\":{},\"rx\":{}}}", jstr(c.kind), jstr(&c.addr), t.saturating_sub(c.since), c.tx, c.rx))
        .collect::<Vec<_>>()
        .join(",");
    let mut peers: Vec<(&String, &PeerT)> = i.peers.iter().collect();
    peers.sort_by(|a, b| (b.1.tx + b.1.rx).cmp(&(a.1.tx + a.1.rx)));
    let peer_n = peers.len();
    let peers = peers
        .iter()
        .take(50)
        .map(|(ip, p)| format!("{{\"ip\":{},\"tx\":{},\"rx\":{},\"tb\":{},\"rb\":{},\"last\":{}}}", jstr(ip), p.tx, p.rx, p.tx_blobs, p.rx_blobs, p.last))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"ok\":true,\"now\":{t},\"since\":{},\"rate\":{},\"session\":{},\"today\":{},\"month\":{},\"total\":{},\"days\":[{}],\"months\":[{}],\"years\":[{}],\"hours\":[{hours}],\"conns\":[{conns}],\"peers\":[{peers}],\"peer_n\":{peer_n},\"peer_days\":[{}]}}",
        i.since,
        tot_json(&rate_at(i, t)),
        tot_json(&i.session),
        tot_json(&today),
        tot_json(&month),
        tot_json(&all),
        rows(&i.days, 62),
        rows(&i.months, 36),
        rows(&years, 20),
        {
            let mut v: Vec<(&String, &u32)> = i.pdays.iter().collect();
            v.sort();
            let skip = v.len().saturating_sub(62);
            v.iter().skip(skip).map(|(k, n)| format!("[\"{k}\",{n}]")).collect::<Vec<_>>().join(",")
        },
    )
}

/// Alles für die Oberfläche (Einstellungen → System → Datenverkehr).
pub fn json() -> String {
    with(|i| json_at(i, now()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datum_stimmt() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(951_782_400), (2000, 2, 29));
        assert_eq!(civil(1_794_960_000), (2026, 11, 18));
        assert_eq!(civil(1_798_761_599), (2026, 12, 31));
        assert_eq!(civil(1_798_761_600), (2027, 1, 1));
        assert_eq!(day_key(1_794_960_000), "2026-11-18");
        assert_eq!(month_key(1_794_960_000), "2026-11");
    }

    #[test]
    fn adresse_ohne_port() {
        assert_eq!(ip_only("1.2.3.4:5566"), "1.2.3.4");
        assert_eq!(ip_only("1.2.3.4"), "1.2.3.4");
        assert_eq!(ip_only("[::1]:5566"), "[::1]");
        assert_eq!(ip_only("2001:db8::1"), "2001:db8::1");
    }

    #[test]
    fn zaehlt_tage_monate_jahre_und_peers() {
        let mut i = Inner::default();
        let t = 1_794_960_000; // 2026-11-18
        add_at(&mut i, Kind::Tx, Some("1.2.3.4:100"), 1000, t);
        add_at(&mut i, Kind::Tx, Some("1.2.3.4:101"), 500, t + 60);
        add_at(&mut i, Kind::Rx, Some("5.6.7.8:5567"), 2000, t + 120);
        add_at(&mut i, Kind::Web, None, 300, t + 180);
        add_at(&mut i, Kind::Tx, Some("1.2.3.4:100"), 0, t);
        add_at(&mut i, Kind::Rx, Some("5.6.7.8:5567"), 700, t + 86_400); // nächster Tag
        add_at(&mut i, Kind::Tx, Some("9.9.9.9:1"), 40, 1_798_761_600); // 2027-01-01
        let d = i.days["2026-11-18"];
        assert_eq!((d.tx, d.rx, d.web), (1500, 2000, 300));
        assert_eq!(i.days["2026-11-19"].rx, 700);
        assert_eq!(i.months["2026-11"].rx, 2700);
        assert_eq!(i.months["2027-01"].tx, 40);
        assert_eq!(i.peers["1.2.3.4"].tx, 1500);
        assert_eq!(i.peers["1.2.3.4"].tx_blobs, 2);
        assert_eq!(i.peers["5.6.7.8"].rx_blobs, 2);
        assert_eq!(i.session.tx, 1540);
        let j = json_at(&i, t + 200);
        assert!(j.contains("\"today\":{\"tx\":1500,\"rx\":2000,\"web\":300}"), "{j}");
        assert!(j.contains("[\"2026\",1500,2700,300]"), "{j}");
        assert!(j.contains("[\"2027\",40,0,0]"), "{j}");
        assert!(j.contains("\"peer_n\":3"), "{j}");
    }

    #[test]
    fn speichern_und_laden() {
        let mut i = Inner::default();
        i.since = 123;
        add_at(&mut i, Kind::Tx, Some("1.2.3.4:100"), 1000, 1_794_960_000);
        add_at(&mut i, Kind::Rx, Some("[::1]:5"), 50, 1_794_960_001);
        let text = serialize(&i);
        let mut j = Inner::default();
        parse_into(&mut j, &text);
        assert_eq!(j.since, 123);
        assert_eq!(j.days["2026-11-18"].tx, 1000);
        assert_eq!(j.months["2026-11"].rx, 50);
        assert_eq!(j.peers["1.2.3.4"].tx, 1000);
        assert_eq!(j.peers["[::1]"].rx, 50);
        // kaputte Zeilen stören nicht
        parse_into(&mut j, "x y z\nd kaputt 1 2 3\nd 2026-11-20 5\n\n");
        assert_eq!(j.days["2026-11-20"].tx, 5);
        assert!(!j.days.contains_key("kaputt"));
    }

    #[test]
    fn begrenzt_tage_und_peers() {
        let mut i = Inner::default();
        for d in 0..(MAX_DAYS + 20) {
            add_at(&mut i, Kind::Tx, None, 1, 1_700_000_000 + d as u64 * 86_400);
        }
        for p in 0..(MAX_PEERS + 30) {
            add_at(&mut i, Kind::Rx, Some(&format!("10.0.{}.{}:1", p / 250, p % 250)), 1, 1_700_000_000 + p as u64);
        }
        prune(&mut i);
        assert_eq!(i.days.len(), MAX_DAYS);
        assert!(!i.days.contains_key(&day_key(1_700_000_000)), "älteste Tage fallen weg");
        assert_eq!(i.peers.len(), MAX_PEERS);
    }

    #[test]
    fn verbindungen_zaehlen_mit() {
        let mut i = Inner::default();
        i.conns.push(Conn { id: 1, kind: "in", addr: "1.2.3.4:7".into(), since: 100, tx: 0, rx: 0 });
        i.conns.push(Conn { id: 2, kind: "out", addr: "5.6.7.8:5567".into(), since: 100, tx: 0, rx: 0 });
        add_at(&mut i, Kind::Tx, Some("1.2.3.4:7"), 10, 200);
        add_at(&mut i, Kind::Rx, Some("5.6.7.8:5567"), 20, 200);
        assert_eq!(i.conns[0].tx, 10);
        assert_eq!(i.conns[1].rx, 20);
        let j = json_at(&i, 160);
        assert!(j.contains("\"k\":\"in\",\"a\":\"1.2.3.4:7\",\"age\":60,\"tx\":10,\"rx\":0"), "{j}");
    }

    #[test]
    fn aktuelle_geschwindigkeit() {
        let mut i = Inner::default();
        let t = 1_794_960_000;
        for k in 0..10u64 {
            add_at(&mut i, Kind::Tx, Some("1.2.3.4:1"), 1000, t + k); // 1000 B/s
            add_at(&mut i, Kind::Rx, Some("5.6.7.8:1"), 5000, t + k); // 5000 B/s
        }
        add_at(&mut i, Kind::Web, None, 20_000, t + 9);
        add_at(&mut i, Kind::Tx, Some("1.2.3.4:1"), 99_999, t - 100); // alt: zählt nicht mit
        let r = rate_at(&i, t + 9);
        assert_eq!((r.tx, r.rx, r.web), (1000, 5000, 2000));
        let r = rate_at(&i, t + 30); // 20 s später: nichts mehr im Fenster
        assert_eq!((r.tx, r.rx, r.web), (0, 0, 0));
        assert!(json_at(&i, t + 9).contains("\"rate\":{\"tx\":1000,\"rx\":5000,\"web\":2000}"));
        for k in 0..(KEEP_SECS as u64 + 30) {
            add_at(&mut i, Kind::Tx, None, 1, t + 1000 + k);
        }
        assert_eq!(i.secs.len(), KEEP_SECS);
    }

    #[test]
    fn stunden_ring() {
        let mut i = Inner::default();
        for h in 0..(HOURS as u64 + 5) {
            add_at(&mut i, Kind::Tx, None, 1, h * 3600);
        }
        assert_eq!(i.hours.len(), HOURS);
        assert_eq!(i.hours.last().unwrap().0, HOURS as u64 + 4);
    }

    #[test]
    fn zaehlt_verschiedene_peers_pro_tag() {
        let mut i = Inner::default();
        let t0 = 1_795_000_000;
        add_at(&mut i, Kind::Tx, Some("1.2.3.4:5"), 10, t0);
        add_at(&mut i, Kind::Tx, Some("1.2.3.4:6"), 10, t0 + 5);
        add_at(&mut i, Kind::Tx, Some("5.6.7.8:1"), 10, t0 + 9);
        add_at(&mut i, Kind::Tx, Some("127.0.0.1:1"), 10, t0 + 9);
        add_at(&mut i, Kind::Rx, Some("9.9.9.9:1"), 10, t0 + 9);
        assert_eq!(i.pdays[&day_key(t0)], 2);
        add_at(&mut i, Kind::Tx, Some("1.2.3.4:5"), 10, t0 + 90_000);
        assert_eq!(i.pdays[&day_key(t0 + 90_000)], 1);
        let j = serialize(&i);
        let mut k = Inner::default();
        parse_into(&mut k, &j);
        assert_eq!(k.pdays.len(), 2);
        assert!(json_at(&k, t0).contains("peer_days"));
    }
}
