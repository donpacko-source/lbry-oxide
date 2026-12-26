//! Reflector-Verzeichnis: Liste bekannter Reflectors mit Kapazität, Erreichbarkeits-Ping alle 15 Minuten
//! und Suche nach Betreiber-Claims im Netz.
//!
//! Ein Betreiber veröffentlicht einen kleinen Claim mit dem Tag `lbrynode-reflector`. In der Beschreibung
//! steht eine Zeile wie `reflector=1.2.3.4:5566 cap=500GB`. Wer so einen Claim in der Oberfläche mit
//! „Laden“ übernimmt, bekommt den Eintrag in `reflectors.tsv`. Die Kapazität ist eine Angabe des
//! Betreibers und nicht geprüft; verlässlich ist nur, was der Ping bestätigt.
//!
//! Der Ping ist ein reiner Handshake (`{"version":1}`), es werden keine Daten übertragen.
//! Adressen im privaten Netz (Loopback, 10.x, 192.168.x, …) werden nie angesprochen.

use crate::stats::json_str;
use std::io::{Read, Write};
use std::net::{IpAddr, TcpStream, ToSocketAddrs};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const FILE: &str = "reflectors.tsv";
const MAX_ENTRIES: usize = 50;
const MAX_CAP_GB: u64 = 1_000_000;
const PING_EVERY: u64 = 15 * 60;
const STALE_SECS: u64 = 7 * 86400;
/// So viele Fehlschläge hintereinander, dann gilt der Eintrag als offline.
const OFFLINE_AFTER: u32 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub addr: String,
    pub cap_gb: u64,
    /// "manual" oder Claim-ID
    pub source: String,
    pub name: String,
    pub added: u64,
    pub last_ok: u64,
    pub last_try: u64,
    pub fails: u32,
    pub ms: u64,
    /// Belegter Platz laut Reflector selbst (GB), nur wenn `live`.
    pub used_gb: u64,
    /// `cap_gb` und `used_gb` stammen aus der letzten Antwort des Reflectors, nicht aus Claim oder Handeingabe.
    pub live: bool,
}

/// Antwort des Pings.
pub struct PingInfo {
    pub ms: u64,
    pub quota_gb: Option<u64>,
    pub used_gb: Option<u64>,
}

fn json_uint(text: &str, key: &str) -> Option<u64> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let k = format!("\"{key}\":");
    let i = t.find(&k)? + k.len();
    let digits: String = t[i..].chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

impl Entry {
    fn online(&self) -> bool {
        self.last_ok > 0 && self.fails < OFFLINE_AFTER
    }
    fn state(&self) -> &'static str {
        if self.last_try == 0 {
            "unbekannt"
        } else if self.online() {
            "online"
        } else {
            "offline"
        }
    }
}

static STATE: OnceLock<Mutex<Option<Vec<Entry>>>> = OnceLock::new();

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn with<R>(f: impl FnOnce(&mut Vec<Entry>) -> R) -> R {
    let m = STATE.get_or_init(|| Mutex::new(None));
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        *g = Some(parse_tsv(&std::fs::read_to_string(FILE).unwrap_or_default()));
    }
    f(g.as_mut().unwrap())
}

fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_string()
}

pub fn parse_tsv(text: &str) -> Vec<Entry> {
    let mut v = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 9 {
            continue;
        }
        let n = |i: usize| f[i].parse::<u64>().unwrap_or(0);
        if !addr_ok(f[0]) {
            continue;
        }
        v.push(Entry {
            addr: f[0].to_string(),
            cap_gb: n(1).min(MAX_CAP_GB),
            source: clean(f[2], 64),
            name: clean(f[3], 80),
            added: n(4),
            last_ok: n(5),
            last_try: n(6),
            fails: f[7].parse().unwrap_or(0),
            ms: n(8),
            used_gb: f.get(9).and_then(|x| x.parse().ok()).unwrap_or(0),
            live: f.get(10).map(|x| *x == "1").unwrap_or(false),
        });
        if v.len() >= MAX_ENTRIES {
            break;
        }
    }
    v
}

pub fn to_tsv(v: &[Entry]) -> String {
    let mut s = String::new();
    for e in v {
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            e.addr, e.cap_gb, clean(&e.source, 64), clean(&e.name, 80), e.added, e.last_ok, e.last_try, e.fails, e.ms, e.used_gb, e.live as u8
        ));
    }
    s
}

fn save(v: &[Entry]) {
    let tmp = format!("{FILE}.tmp");
    if std::fs::write(&tmp, to_tsv(v)).is_ok() {
        let _ = std::fs::rename(&tmp, FILE);
    }
}

// ------------------------------------------------------------------ Adressen

pub fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => {
            let o = a.octets();
            !(a.is_private() || a.is_loopback() || a.is_link_local() || a.is_unspecified() || a.is_broadcast() || a.is_multicast() || (o[0] == 100 && (64..128).contains(&o[1])))
        }
        IpAddr::V6(a) => {
            let s = a.segments();
            !(a.is_loopback() || a.is_unspecified() || a.is_multicast() || (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xffc0) == 0xfe80)
        }
    }
}

/// Host:Port gültig und kein offensichtlich privates Ziel.
pub fn addr_ok(a: &str) -> bool {
    if !crate::settings::valid_hostport(a) {
        return false;
    }
    let host = a.rsplit_once(':').map(|(h, _)| h).unwrap_or("").to_ascii_lowercase();
    if let Ok(ip) = host.parse::<IpAddr>() {
        return public_ip(ip);
    }
    !(host == "localhost" || host.ends_with(".local") || host.ends_with(".internal") || host.ends_with(".localhost") || !host.contains('.'))
}

/// Liest `reflector=HOST:PORT` und `cap=…` aus einer Claim-Beschreibung.
/// Kapazität: Zahl mit optionaler Einheit GB oder TB (ohne Einheit GB), z. B. `500GB`, `1.5TB`.
pub fn parse_desc(desc: &str) -> Option<(String, u64)> {
    let mut addr: Option<String> = None;
    let mut cap: Option<u64> = None;
    for tok in desc.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
        let t = tok.trim();
        let low = t.to_ascii_lowercase();
        if let Some(v) = low.strip_prefix("reflector=") {
            if addr.is_none() && addr_ok(v) {
                addr = Some(v.to_string());
            }
        } else if let Some(v) = low.strip_prefix("cap=") {
            if cap.is_none() {
                cap = parse_cap(v);
            }
        }
    }
    Some((addr?, cap.unwrap_or(0)))
}

fn parse_cap(v: &str) -> Option<u64> {
    let v = v.trim();
    let (num, mul) = if let Some(n) = v.strip_suffix("tb").or_else(|| v.strip_suffix('t')) {
        (n, 1024.0)
    } else if let Some(n) = v.strip_suffix("gb").or_else(|| v.strip_suffix('g')) {
        (n, 1.0)
    } else {
        (v, 1.0)
    };
    let x: f64 = num.trim().parse().ok()?;
    if !x.is_finite() || x < 0.0 {
        return None;
    }
    Some(((x * mul) as u64).min(MAX_CAP_GB))
}

// ------------------------------------------------------------------ Ping

/// Handshake mit dem Reflector. Gibt die Antwortzeit in Millisekunden zurück.
pub fn ping(addr: &str) -> Result<PingInfo, String> {
    if !addr_ok(addr) {
        return Err("Adresse ungültig".into());
    }
    if crate::anon::on() {
        // Name geht unaufgelöst an den Proxy. Nur IP-Adressen lassen sich vorab prüfen.
        let (h, _) = addr.rsplit_once(':').ok_or("Adresse ungültig")?;
        if let Ok(ip) = h.trim_matches(|c| c == '[' || c == ']').parse::<std::net::IpAddr>() {
            if !public_ip(ip) {
                return Err("keine öffentliche Adresse".into());
            }
        }
        let t0 = Instant::now();
        let mut s = crate::anon::connect_str(addr, Duration::from_secs(20))?;
        let _ = s.set_read_timeout(Some(Duration::from_secs(15)));
        let _ = s.set_write_timeout(Some(Duration::from_secs(10)));
        s.write_all(b"{\"version\":1}").map_err(|e| e.to_string())?;
        let mut buf = Vec::new();
        let mut b = [0u8; 1];
        while buf.len() < 512 {
            match s.read(&mut b) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    buf.push(b[0]);
                    if b[0] == b'}' {
                        break;
                    }
                }
            }
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        if text.contains("\"version\"") {
            return Ok(PingInfo { ms: (t0.elapsed().as_millis() as u64).max(1), quota_gb: json_uint(&text, "lbrynode_quota_gb"), used_gb: json_uint(&text, "lbrynode_used_gb") });
        }
        return Err("keine gültige Antwort".into());
    }
    let addrs: Vec<_> = addr.to_socket_addrs().map_err(|e| format!("nicht auflösbar: {e}"))?.filter(|a| public_ip(a.ip())).collect();
    if addrs.is_empty() {
        return Err("keine öffentliche Adresse".into());
    }
    let t0 = Instant::now();
    let mut last = "keine Verbindung".to_string();
    for a in addrs.into_iter().take(3) {
        let mut s = match TcpStream::connect_timeout(&a, Duration::from_secs(5)) {
            Ok(s) => s,
            Err(e) => {
                last = e.to_string();
                continue;
            }
        };
        let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
        let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
        if let Err(e) = s.write_all(b"{\"version\":1}") {
            last = e.to_string();
            continue;
        }
        let mut buf = Vec::new();
        let mut b = [0u8; 1];
        while buf.len() < 512 {
            match s.read(&mut b) {
                Ok(0) => break,
                Ok(_) => {
                    buf.push(b[0]);
                    if b[0] == b'}' {
                        break;
                    }
                }
                Err(e) => {
                    last = e.to_string();
                    break;
                }
            }
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        if text.contains("\"version\"") {
            return Ok(PingInfo { ms: (t0.elapsed().as_millis() as u64).max(1), quota_gb: json_uint(&text, "lbrynode_quota_gb"), used_gb: json_uint(&text, "lbrynode_used_gb") });
        }
        if last == "keine Verbindung" {
            last = "keine gültige Antwort".into();
        }
    }
    Err(last)
}

fn apply_ping(addr: &str, res: Result<PingInfo, String>) {
    let t = now();
    with(|v| {
        if let Some(e) = v.iter_mut().find(|e| e.addr == addr) {
            e.last_try = t;
            match res {
                Ok(p) => {
                    e.last_ok = t;
                    e.fails = 0;
                    e.ms = p.ms;
                    if let Some(q) = p.quota_gb {
                        e.cap_gb = q.min(MAX_CAP_GB);
                        e.used_gb = p.used_gb.unwrap_or(0).min(MAX_CAP_GB);
                        e.live = true;
                    }
                }
                Err(_) => e.fails = e.fails.saturating_add(1),
            }
        }
        save(v);
    });
}

/// Alle Einträge anpingen; lange nicht erreichbare, aus Claims übernommene Einträge entfernen.
pub fn ping_all() {
    let addrs: Vec<String> = with(|v| v.iter().map(|e| e.addr.clone()).collect());
    for a in addrs {
        let r = ping(&a);
        apply_ping(&a, r);
    }
    let t = now();
    with(|v| {
        let before = v.len();
        v.retain(|e| {
            if e.source == "manual" {
                return true;
            }
            let ref_t = if e.last_ok > 0 { e.last_ok } else { e.added };
            t.saturating_sub(ref_t) <= STALE_SECS
        });
        if v.len() != before {
            save(v);
        }
    });
}

/// Reflector-Port, der für Einträge aus der DHT gilt (die DHT kennt nur den Blob-Port).
const DHT_REFLECTOR_PORT: u16 = 5566;
/// So viele neue Adressen aus der DHT werden pro Lauf höchstens geprüft.
const DHT_MAX_NEW_PER_RUN: usize = 5;
/// Angekündigt wird jede 4. Runde (also stündlich).
const ANNOUNCE_EVERY_ROUNDS: u64 = 4;

pub fn auto_enabled() -> bool {
    crate::settings::get("reflector_auto").map(|v| v != "0").unwrap_or(true)
}

/// Wählt aus gefundenen IPs die, die geprüft werden sollen: öffentlich, nicht wir selbst, noch nicht in der Liste.
pub fn pick_new(found: &[std::net::Ipv4Addr], own: Option<std::net::Ipv4Addr>, known: &[String], max: usize) -> Vec<String> {
    let mut out = Vec::new();
    for ip in found {
        if Some(*ip) == own || !public_ip(IpAddr::V4(*ip)) {
            continue;
        }
        let addr = format!("{ip}:{DHT_REFLECTOR_PORT}");
        if known.iter().any(|k| *k == addr) || out.contains(&addr) {
            continue;
        }
        out.push(addr);
        if out.len() >= max {
            break;
        }
    }
    out
}

/// Ein Durchlauf der DHT-Anbindung: gegebenenfalls ankündigen, dann Betreiber suchen und prüfen.
fn dht_round(round: u64) {
    if !crate::dht::reflector_operator() {
        return;
    }
    // Auch gleich nach einem Wechsel der Internet-Adresse
    static MOVES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let moves = crate::dht::moves();
    if MOVES.swap(moves, std::sync::atomic::Ordering::Relaxed) != moves || round % ANNOUNCE_EVERY_ROUNDS == 0 {
        match crate::dht::reflector_announce() {
            Ok(n) => println!("reflector: im DHT angekündigt, {n} Nodes haben gespeichert"),
            Err(e) => println!("reflector: Ankündigung im DHT fehlgeschlagen: {e}"),
        }
    }
    if !auto_enabled() {
        return;
    }
    let found = crate::dht::reflector_find();
    let known: Vec<String> = with(|v| v.iter().map(|e| e.addr.clone()).collect());
    let fresh = pick_new(&found, crate::dht::own_public_ip(), &known, DHT_MAX_NEW_PER_RUN);
    for addr in fresh {
        if ping(&addr).is_ok() {
            match add(&addr, 0, "dht", "") {
                Ok(true) => println!("reflector: {addr} über die DHT gefunden und übernommen"),
                _ => {}
            }
        }
    }
}

/// Hintergrund-Job: erster Durchlauf kurz nach dem Start, danach alle 15 Minuten
/// (Ping aller Einträge, bei Betreibern zusätzlich Ankündigung und Suche in der DHT).
pub fn start() {
    crate::thr::spawn(|| {
        std::thread::sleep(Duration::from_secs(60));
        let mut round = 0u64;
        loop {
            ping_all();
            dht_round(round);
            round += 1;
            std::thread::sleep(Duration::from_secs(PING_EVERY));
        }
    });
}

// ------------------------------------------------------------------ Liste verwalten

/// Eintrag hinzufügen oder aktualisieren. `true`, wenn neu. Der erste Ping läuft im Hintergrund.
pub fn add(addr: &str, cap_gb: u64, source: &str, name: &str) -> Result<bool, String> {
    let addr = addr.trim().to_ascii_lowercase();
    if !addr_ok(&addr) {
        return Err("Adresse ungültig: Host:Port, öffentlich erreichbar (keine private Adresse)".into());
    }
    let created = with(|v| {
        if let Some(e) = v.iter_mut().find(|e| e.addr == addr) {
            e.cap_gb = cap_gb.min(MAX_CAP_GB);
            if !name.is_empty() {
                e.name = clean(name, 80);
            }
            save(v);
            return Ok(false);
        }
        if v.len() >= MAX_ENTRIES {
            return Err(format!("Die Liste ist voll (höchstens {MAX_ENTRIES} Reflectors)"));
        }
        v.push(Entry { addr: addr.clone(), cap_gb: cap_gb.min(MAX_CAP_GB), source: clean(source, 64), name: clean(name, 80), added: now(), last_ok: 0, last_try: 0, fails: 0, ms: 0, used_gb: 0, live: false });
        save(v);
        Ok(true)
    })?;
    let a = addr.clone();
    crate::thr::spawn(move || {
        let r = ping(&a);
        apply_ping(&a, r);
    });
    Ok(created)
}

pub fn remove(addr: &str) -> bool {
    let addr = addr.trim().to_ascii_lowercase();
    with(|v| {
        let n = v.len();
        v.retain(|e| e.addr != addr);
        if v.len() != n {
            save(v);
        }
        v.len() != n
    })
}

/// Sofort alle anpingen (Knopf „Jetzt prüfen“), läuft im Hintergrund.
pub fn ping_now() {
    crate::thr::spawn(ping_all);
}

/// Reihenfolge für Uploads: erreichbare Einträge, schnellste zuerst.
pub fn candidates() -> Vec<String> {
    with(|v| {
        let mut o: Vec<&Entry> = v.iter().filter(|e| e.online()).collect();
        o.sort_by_key(|e| e.ms);
        o.iter().map(|e| e.addr.clone()).collect()
    })
}

/// Liste mit Summen. `own_gb`: Quota des eigenen Reflectors, `own_public`: eigene öffentliche Adresse (oder leer).
pub fn list_json(own_gb: u64, own_public: &str) -> String {
    let (items, online, (total, free)) = with(|v| {
        let mut o: Vec<&Entry> = v.iter().collect();
        o.sort_by_key(|e| (!e.online(), e.ms));
        let online = v.iter().filter(|e| e.online()).count();
        let total: u64 = v.iter().filter(|e| e.online()).map(|e| e.cap_gb).sum();
        let free: u64 = v.iter().filter(|e| e.online() && e.live).map(|e| e.cap_gb.saturating_sub(e.used_gb)).sum();
        let items: Vec<String> = o
            .iter()
            .map(|e| {
                format!(
                    "{{\"addr\":{},\"cap_gb\":{},\"used_gb\":{},\"live\":{},\"source\":{},\"name\":{},\"added\":{},\"last_ok\":{},\"last_try\":{},\"fails\":{},\"ms\":{},\"state\":{}}}",
                    json_str(&e.addr), e.cap_gb, e.used_gb, e.live, json_str(&e.source), json_str(&e.name), e.added, e.last_ok, e.last_try, e.fails, e.ms, json_str(e.state())
                )
            })
            .collect();
        (items, online, (total, free))
    });
    format!(
        "{{\"ok\":true,\"own_gb\":{own_gb},\"auto\":{},\"own_public\":{},\"online\":{online},\"count\":{},\"others_gb\":{total},\"free_gb\":{free},\"total_gb\":{},\"ping_every\":{PING_EVERY},\"items\":[{}]}}",
        auto_enabled(),
        json_str(own_public),
        items.len(),
        total + own_gb,
        items.join(",")
    )
}

// ------------------------------------------------------------------ Suche im Netz

/// Sucht Betreiber-Claims (Tag `lbrynode-reflector`) und liest Adresse und Kapazität aus der Beschreibung.
pub fn search_json(offset: u64) -> String {
    let a = match crate::hub::discover_kind("reflector", "new", "", "", 0, offset) {
        Ok(a) => a,
        Err(e) => return crate::hub::error_json(&e),
    };
    let have: Vec<String> = with(|v| v.iter().map(|e| e.addr.clone()).collect());
    let mut skipped = 0usize;
    let mut items: Vec<String> = Vec::new();
    for r in &a.items {
        match parse_desc(&r.info.description) {
            Some((addr, cap)) => items.push(format!(
                "{{\"claim_id\":{},\"title\":{},\"addr\":{},\"cap_gb\":{},\"added\":{},\"url\":{}}}",
                json_str(&r.claim_id),
                json_str(&clean(&r.info.title, 120)),
                json_str(&addr),
                cap,
                have.iter().any(|h| *h == addr),
                json_str(&r.meta.canonical_url)
            )),
            None => skipped += 1,
        }
    }
    format!("{{\"ok\":true,\"total\":{},\"offset\":{},\"skipped\":{skipped},\"items\":[{}]}}", a.total, a.offset, items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beschreibung() {
        assert_eq!(parse_desc("Mein Reflector\nreflector=1.2.3.4:5566 cap=500GB"), Some(("1.2.3.4:5566".into(), 500)));
        assert_eq!(parse_desc("REFLECTOR=refl.example.org:5566, cap=1.5TB"), Some(("refl.example.org:5566".into(), 1536)));
        assert_eq!(parse_desc("reflector=refl.example.org:5566"), Some(("refl.example.org:5566".into(), 0)));
        assert_eq!(parse_desc("cap=5GB"), None);
        assert_eq!(parse_desc("reflector=127.0.0.1:5566 cap=5"), None);
        assert_eq!(parse_desc("reflector=192.168.1.5:5566"), None);
        assert_eq!(parse_desc("reflector=localhost:5566"), None);
        assert_eq!(parse_desc("reflector=10.0.0.1:5566"), None);
        assert_eq!(parse_desc("reflector=intranet:5566"), None);
        assert_eq!(parse_desc("reflector=[::1]:5566"), None);
        assert_eq!(parse_desc("reflector=1.2.3.4:5566 cap=99999999999TB"), Some(("1.2.3.4:5566".into(), MAX_CAP_GB)));
        assert_eq!(parse_desc("reflector=1.2.3.4:5566 cap=-4"), Some(("1.2.3.4:5566".into(), 0)));
    }

    #[test]
    fn tsv_runde() {
        let e = Entry { addr: "refl.example.org:5566".into(), cap_gb: 800, source: "manual".into(), name: "Test\tName".into(), added: 5, last_ok: 6, last_try: 7, fails: 1, ms: 42, used_gb: 7, live: true };
        let t = to_tsv(&[e.clone()]);
        let back = parse_tsv(&t);
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].addr, e.addr);
        assert_eq!(back[0].cap_gb, 800);
        assert_eq!(back[0].name, "TestName");
        assert_eq!(back[0].ms, 42);
        assert_eq!((back[0].used_gb, back[0].live), (7, true));
        let alt = parse_tsv("a.example.org:5566\t5\tmanual\tn\t1\t1\t1\t0\t9\n");
        assert_eq!((alt.len(), alt[0].used_gb, alt[0].live), (1, 0, false));
        assert!(parse_tsv("kaputt\nzeile\n").is_empty());
        assert!(parse_tsv("127.0.0.1:1\t5\tx\tn\t1\t1\t1\t0\t1\n").is_empty());
    }

    #[test]
    fn neue_adressen_auswaehlen() {
        use std::net::Ipv4Addr as A;
        let found = [A::new(1, 2, 3, 4), A::new(10, 0, 0, 1), A::new(5, 6, 7, 8), A::new(1, 2, 3, 4), A::new(9, 9, 9, 9), A::new(127, 0, 0, 1)];
        let known = vec!["9.9.9.9:5566".to_string()];
        // eigene IP 5.6.7.8 und Bekannte fallen weg, private ebenso, Duplikate zählen einmal
        assert_eq!(pick_new(&found, Some(A::new(5, 6, 7, 8)), &known, 5), vec!["1.2.3.4:5566".to_string()]);
        let many: Vec<A> = (1..=20).map(|i| A::new(8, 8, 8, i)).collect();
        assert_eq!(pick_new(&many, None, &[], 5).len(), 5);
    }

    #[test]
    fn zahlen_aus_antwort() {
        let t = "{\"version\":1,\"lbrynode_quota_gb\":500,\"lbrynode_used_gb\": 12}";
        assert_eq!(json_uint(t, "lbrynode_quota_gb"), Some(500));
        assert_eq!(json_uint(t, "lbrynode_used_gb"), Some(12));
        assert_eq!(json_uint("{\"version\":1}", "lbrynode_quota_gb"), None);
    }

    #[test]
    fn zustand() {
        let mut e = Entry { addr: "a.example.org:1".into(), cap_gb: 1, source: "manual".into(), name: String::new(), added: 1, last_ok: 0, last_try: 0, fails: 0, ms: 0, used_gb: 0, live: false };
        assert_eq!(e.state(), "unbekannt");
        e.last_try = 5;
        assert_eq!(e.state(), "offline");
        e.last_ok = 5;
        assert_eq!(e.state(), "online");
        e.fails = 3;
        assert_eq!(e.state(), "offline");
    }
}
