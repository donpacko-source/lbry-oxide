//! Weitere Wallet-Server („Hubs“) finden und merken, damit Suche und Wallet nicht an den eingetragenen hängen.
//!
//! Gefragt werden die Adressen aus der LBRY-Software, alles, was erreichbare Hubs selbst als weitere nennen
//! (`server.peers.subscribe`, dort trägt sie der Betreiber von Hand ein), und mit je einem kleinen UDP-Paket die Nodes, die im
//! DHT und in der Blockchain gerade leben: Mit dieser Status-Abfrage sucht sich auch der alte Daemon seinen Hub aus.
//!
//! Jeder Hub wird geprüft (`hub::look`): richtige Kette, aktueller Stand, Suchtreffer, die der Prüfung standhalten. Benutzt wird ein
//! gefundener nur, wenn keiner der eingetragenen antwortet.

use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const FILE: &str = "hubs_found.tsv";
const PORT: u16 = 50001;
/// Adressen aus der LBRY-Software (`lbryum_servers`) und unsere zwei. Manche gibt es nicht mehr, geprüft wird jede.
const KNOWN: &[&str] = &[
    "a-hub1.odysee.com",
    "hub.lbry.grin.io",
    "s1.lbry.network",
    "hub.lizard.technology",
    "spv11.lbry.com",
    "spv12.lbry.com",
    "spv13.lbry.com",
    "spv14.lbry.com",
    "spv15.lbry.com",
    "spv16.lbry.com",
    "spv17.lbry.com",
    "spv18.lbry.com",
    "spv19.lbry.com",
];
const DAY: u64 = 86_400;
/// Höchstens so viele je Suche fragen und höchstens so viele benutzen.
const MAX_ASK: usize = 48;
const MAX_USE: usize = 5;

#[derive(Clone, Debug, PartialEq)]
struct Hub {
    addr: String,
    ms: u32,
    height: u64,
}

struct State {
    loaded: bool,
    /// letzte Suche mit Ergebnis (Unix-Sekunden)
    at: u64,
    tried: Option<Instant>,
    list: Vec<Hub>,
}

static ST: Mutex<State> = Mutex::new(State { loaded: false, at: 0, tried: None, list: Vec::new() });
static BUSY: AtomicBool = AtomicBool::new(false);

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn state() -> std::sync::MutexGuard<'static, State> {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    if !g.loaded {
        g.loaded = true;
        if let Ok(t) = std::fs::read_to_string(FILE) {
            (g.at, g.list) = parse(&t);
        }
    }
    g
}

/// Erste Zeile: wann zuletzt gesucht. Danach je Hub: Adresse, Antwortzeit in ms, Blockhöhe.
fn parse(t: &str) -> (u64, Vec<Hub>) {
    let mut l = t.lines();
    let at = l.next().and_then(|x| x.trim().parse().ok()).unwrap_or(0);
    let list = l
        .filter_map(|x| {
            let f: Vec<&str> = x.split('\t').collect();
            (f.len() == 3 && crate::settings::valid_hostport(f[0])).then(|| Some(Hub { addr: f[0].to_string(), ms: f[1].parse().ok()?, height: f[2].parse().ok()? }))?
        })
        .collect();
    (at, list)
}

fn render(at: u64, list: &[Hub]) -> String {
    list.iter().fold(format!("{at}\n"), |o, h| o + &format!("{}\t{}\t{}\n", h.addr, h.ms, h.height))
}

/// Ohne eigene Angabe an. Wer sich seine Server selbst ausgesucht hat, bekommt keine anderen untergeschoben: dann aus.
pub fn on() -> bool {
    match crate::settings::get("hubs_auto") {
        Some(v) => v == "1",
        None => crate::hub::hubs_are_default(),
    }
}

/// Gefundene Hubs, die nicht schon eingetragen sind, der schnellste zuerst.
pub fn spare(own: &[String]) -> Vec<String> {
    if !on() {
        return Vec::new();
    }
    state().list.iter().filter(|h| !own.contains(&h.addr)).take(MAX_USE).map(|h| h.addr.clone()).collect()
}

/// Nach jeder Abfrage: Einmal am Tag (Handy: einmal in der Woche) nebenher suchen. `urgent`: Es hat gerade keiner geantwortet.
pub fn tick(urgent: bool) {
    if cfg!(test) || BUSY.load(Relaxed) || !on() {
        return;
    }
    {
        let mut g = state();
        let every = if crate::limits::phone() { 7 * DAY } else { DAY };
        let due = urgent || now().saturating_sub(g.at) >= every;
        if !due || g.tried.is_some_and(|t| t.elapsed() < Duration::from_secs(600)) {
            return;
        }
        g.tried = Some(Instant::now());
    }
    if BUSY.swap(true, Relaxed) {
        return;
    }
    crate::thr::spawn(|| {
        struct Free;
        impl Drop for Free {
            fn drop(&mut self) {
                BUSY.store(false, Relaxed);
            }
        }
        let _free = Free;
        let mut first: Vec<String> = state().list.iter().map(|h| h.addr.clone()).collect();
        first.extend(KNOWN.iter().map(|k| format!("{k}:{PORT}")));
        if !crate::limits::phone() && !crate::anon::on() {
            let mut ips = crate::dht::living();
            ips.extend(crate::lbcd::peer_ips());
            first.extend(ping(&ips, PORT).iter().map(|ip| format!("{ip}:{PORT}")));
        }
        let (asked, list) = search(crate::hub::hubs(), first, &crate::hub::look);
        log::info!("hubs: {asked} gefragt, {} brauchbar: {}", list.len(), list.iter().map(|h| format!("{} ({} ms)", h.addr, h.ms)).collect::<Vec<_>>().join(", "));
        if list.is_empty() {
            return; // vermutlich gerade kein Internet: die alte Liste gilt weiter
        }
        let mut g = state();
        (g.at, g.list) = (now(), list);
        let t = render(g.at, &g.list);
        drop(g);
        if let Err(e) = std::fs::write(FILE, t) {
            log::warn!("hubs: Liste nicht gespeichert: {e}");
        }
    });
}

type Looked = (Vec<String>, Result<crate::hub::Look, String>);

/// Fragt die eingetragenen und die ersten Adressen, danach in zwei weiteren Runden alle, die dabei genannt werden.
/// Zurück: wie viele gefragt wurden und die brauchbaren, der schnellste zuerst.
fn search(own: Vec<String>, first: Vec<String>, look: &(dyn Fn(&str, bool) -> Looked + Sync)) -> (usize, Vec<Hub>) {
    let mut next: Vec<(String, bool)> = own.into_iter().map(|a| (a, false)).chain(first.into_iter().map(|a| (a, true))).collect();
    let (mut asked, mut met) = (HashSet::new(), HashSet::<SocketAddr>::new());
    let mut list = Vec::new();
    for _ in 0..3 {
        let batch: Vec<(String, bool)> = std::mem::take(&mut next).into_iter().filter(|(a, _)| crate::settings::valid_hostport(a) && asked.len() < MAX_ASK && asked.insert(a.to_lowercase())).collect();
        for part in batch.chunks(8) {
            let done: Vec<(&String, Looked)> = std::thread::scope(|s| {
                let hs: Vec<_> = part.iter().map(|(a, found)| (a, s.spawn(move || look(a, *found)))).collect();
                hs.into_iter().filter_map(|(a, h)| Some((a, h.join().ok()?))).collect()
            });
            for (addr, (peers, r)) in done {
                next.extend(peers.into_iter().map(|p| (p, true)));
                match r {
                    // Derselbe Server unter einem zweiten Namen zählt nicht
                    Ok(l) if l.at.is_none_or(|a| met.insert(a)) => list.push(Hub { addr: addr.clone(), ms: l.ms, height: l.height }),
                    Ok(_) => {}
                    Err(e) => log::info!("hubs: {addr} nicht brauchbar: {e}"),
                }
            }
        }
    }
    list.sort_by_key(|h: &Hub| h.ms);
    (asked.len(), list)
}

/// Status-Abfrage der LBRY-Hubs: 69 Byte hin (Kennung, Version 1, Rest leer), 44 Byte zurück (Version, Schalter, Blockhöhe …).
fn ping(ips: &[Ipv4Addr], port: u16) -> Vec<Ipv4Addr> {
    let mut ask: Vec<Ipv4Addr> = Vec::new();
    for ip in ips {
        if outside(*ip) && !ask.contains(ip) && ask.len() < 400 {
            ask.push(*ip);
        }
    }
    let Ok(s) = UdpSocket::bind("0.0.0.0:0") else { return Vec::new() };
    let mut p = [0u8; 69];
    p[..4].copy_from_slice(&1_446_058_291u32.to_be_bytes());
    p[4] = 1;
    let mut good = Vec::new();
    let mut read = |wait: Duration| {
        let (mut b, end) = ([0u8; 128], Instant::now() + wait);
        while let Some(left) = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()) {
            let _ = s.set_read_timeout(Some(left));
            if let Ok((n, a)) = s.recv_from(&mut b) {
                if let IpAddr::V4(ip) = a.ip() {
                    if n >= 44 && b[1] & 1 == 1 && a.port() == port && ask.contains(&ip) && !good.contains(&ip) {
                        good.push(ip);
                    }
                }
            }
        }
    };
    for ip in &ask {
        let _ = s.send_to(&p, (*ip, port));
        read(Duration::from_millis(20)); // höchstens 50 Pakete je Sekunde
    }
    if !ask.is_empty() {
        read(Duration::from_secs(2));
    }
    good
}

/// Adresse im Internet? Was andere nennen, darf nie ins eigene Heimnetz führen.
pub fn outside(ip: Ipv4Addr) -> bool {
    crate::way::outside4(ip) || cfg!(test) || std::env::var("LBRY_HUBS_LOCAL").as_deref() == Ok("1")
}

/// Stand für die Oberfläche.
pub fn json() -> String {
    let own = crate::hub::hubs();
    let q = crate::stats::json_str;
    let g = state();
    let l: Vec<String> = g.list.iter().map(|h| format!("{{\"a\":{},\"ms\":{},\"h\":{},\"own\":{}}}", q(&h.addr), h.ms, h.height, own.contains(&h.addr))).collect();
    format!("{{\"ok\":true,\"on\":{},\"busy\":{},\"at\":{},\"used\":{},\"list\":[{}]}}", on(), BUSY.load(Relaxed), g.at, q(&crate::hub::last_used()), l.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::Look;

    #[test]
    fn datei_hin_und_zurueck() {
        let l = vec![Hub { addr: "a.example:50001".into(), ms: 12, height: 2_250_000 }, Hub { addr: "203.0.113.9:50001".into(), ms: 140, height: 2_249_999 }];
        assert_eq!(parse(&render(77, &l)), (77, l));
        assert_eq!(parse(""), (0, vec![]));
        assert_eq!(parse("5\nkaputt\n../x:1\t1\t1\na.b:0\t1\t1\n"), (5, vec![]));
    }

    /// Genannte Hubs werden weiterverfolgt, doppelte und unbrauchbare fallen weg, eingetragene gelten als eigene.
    #[test]
    fn suche_folgt_den_genannten() {
        let seen = Mutex::new(Vec::new());
        let look = |a: &str, found: bool| -> Looked {
            seen.lock().unwrap().push((a.to_string(), found));
            let ok = |ms, ip: [u8; 4]| Ok(Look { ms, height: 9, at: Some((ip, 1).into()) });
            match a {
                "own:1" => (vec!["b:1".into(), "OWN:1".into(), "../x".into()], ok(50, [1, 1, 1, 1])),
                "b:1" => (vec!["c:1".into()], ok(20, [2, 2, 2, 2])),
                "alias:1" => (vec![], ok(10, [1, 1, 1, 1])),
                "c:1" => (vec!["d:1".into()], Err("steht still".into())),
                "d:1" => (vec![], ok(5, [3, 3, 3, 3])),
                _ => (vec![], Err("tot".into())),
            }
        };
        let (n, l) = search(vec!["own:1".into()], vec!["tot:1".into(), "alias:1".into()], &look);
        // d wird erst in der vierten Runde bekannt, so weit geht die Suche nicht
        assert_eq!(l.iter().map(|h| h.addr.as_str()).collect::<Vec<_>>(), ["b:1", "own:1"]);
        assert_eq!(n, 5);
        let s = seen.lock().unwrap();
        assert!(s.contains(&("own:1".into(), false)) && s.contains(&("b:1".into(), true)) && s.len() == 5, "{s:?}");
    }

    #[test]
    fn hoechstens_so_viele() {
        let look = |a: &str, _: bool| -> Looked { ((0..100).map(|i| format!("{i}-{}", a.replace(':', "-") + ":1")).collect(), Err("nein".into())) };
        assert_eq!(search(vec!["a:1".into()], vec![], &look).0, MAX_ASK);
    }

    #[test]
    fn status_abfrage() {
        let hub = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = hub.local_addr().unwrap().port();
        let t = std::thread::spawn(move || {
            let mut b = [0u8; 200];
            let (n, a) = hub.recv_from(&mut b).unwrap();
            // wie `SPVPing.decode` im LBRY-Hub
            assert_eq!((n, &b[..5]), (69, &[0x56, 0x31, 0x19, 0x33, 1][..]));
            let mut r = [0u8; 44];
            (r[0], r[1]) = (1, 1);
            hub.send_to(&r, a).unwrap();
        });
        assert_eq!(ping(&[Ipv4Addr::LOCALHOST, Ipv4Addr::LOCALHOST], port), [Ipv4Addr::LOCALHOST]);
        t.join().unwrap();
        assert!(ping(&[], port).is_empty());
    }
}
