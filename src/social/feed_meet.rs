//! Einstieg in den Feed ohne feste Server. Zwei Teile:
//!
//! 1. **Feed-Nodes finden:** Jeder von außen erreichbare Node mit eingeschaltetem Feed trägt sich im DHT unter *einem* gemeinsamen
//!    Schlüssel ein (IP und Blob-Port, wie beim Zensus). Seine Feed-ID nennt er auf dem Blob-Port, wenn man ihn nach einem festen
//!    Pseudo-Hash fragt. Öffentlich sichtbar ist damit nur „hier läuft der Feed“, kein Kanal.
//! 2. **Leute mit demselben Thema finden:** Protokoll `lbry-feed-meet/1` auf dem iroh-Endpunkt (verschlüsselt). Anfrage `T <Thema>`
//!    (SHA-256, siehe `feed::topic_bytes`), Antwort: IDs von Nodes, die dieses Thema haben, eine je Zeile. Wer fragt, wird zu
//!    diesem Thema gemerkt. So finden sich auch Nodes hinter einem Router, obwohl der Einstieg dem Kanal selbst nicht folgt.
//!
//! Gefragt werden je Thema nur die drei Einstiege, deren ID dem Thema am nächsten liegt: Alle fragen dadurch dieselben, und ein
//! einzelner Einstieg sieht nur einen Teil der Themen eines Nodes.
use crate::claim::to_hex;
use iroh::{
    endpoint::Connection,
    protocol::{AcceptError, ProtocolHandler},
    Endpoint, EndpointId,
};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const ALPN: &[u8] = b"lbry-feed-meet/1";
const MAGIC: &str = "lbry-feed-entry 1";
/// So lange bleibt jemand zu einem Thema gemerkt. Verbundene Nodes melden sich alle 2 Stunden neu.
const KEEP: Duration = Duration::from_secs(9_000);
const PER_TOPIC: usize = 24;
const MAX_TOPICS_KEPT: usize = 3_000;
const MAX_ANSWER: usize = 8;
/// Anfragen je Gegenstelle und Stunde.
const PER_ID_HOUR: u32 = 400;
const PER_IP_HOUR: u32 = 30;
/// Einstiege je Thema.
const ASK: usize = 3;
const REANNOUNCE: Duration = Duration::from_secs(6 * 3600);

fn now_s() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Zähler je Schlüssel und Stunde.
struct Hits(Mutex<Option<HashMap<String, (u64, u32)>>>);
impl Hits {
    fn allow(&self, k: &str, max: u32) -> bool {
        let h = now_s() / 3600;
        let mut g = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let m = g.get_or_insert_with(HashMap::new);
        if m.len() > 5_000 {
            m.retain(|_, v| v.0 == h);
            if m.len() > 5_000 {
                return false;
            }
        }
        let e = m.entry(k.to_string()).or_insert((h, 0));
        if e.0 != h {
            *e = (h, 0);
        }
        e.1 += 1;
        e.1 <= max
    }
}
static ID_HITS: Hits = Hits(Mutex::new(None));
static IP_HITS: Hits = Hits(Mutex::new(None));

// ------------------------------------------------------------------ 1. Feed-Nodes im DHT

fn sha384(b: &[u8]) -> [u8; 48] {
    use sha2::{Digest, Sha384};
    let mut k = [0u8; 48];
    k.copy_from_slice(&Sha384::digest(b));
    k
}

pub fn dht_key() -> [u8; 48] {
    crate::dht::meeting_key("lbry-feed-nodes-v1")
}

/// Fester Pseudo-Hash für die Frage nach der Feed-ID (kein echter Blob, siehe Zensus).
pub fn pseudo_hash() -> String {
    to_hex(&sha384(b"lbry-feed-entry-ask-v1"))
}

/// Antwort auf dem Blob-Port; `None`, wenn der Feed nicht läuft oder zu oft gefragt wurde.
pub fn answer(ip: &str) -> Option<Vec<u8>> {
    let (id, port) = crate::feed_net::own_entry()?;
    IP_HITS.allow(ip, PER_IP_HOUR).then(|| format!("{MAGIC} {id} {port}\n").into_bytes())
}

fn parse_answer(b: &[u8]) -> Option<(String, u16)> {
    let t = std::str::from_utf8(b).ok()?;
    let mut i = t.strip_prefix(MAGIC)?.split_whitespace();
    let (id, port) = (i.next()?.to_string(), i.next()?.parse::<u16>().ok()?);
    (id.len() == 64 && id.parse::<EndpointId>().is_ok() && port >= 1024).then_some((id, port))
}

/// Zuletzt kam eine Verbindung aus dem Internet am Blob-Port an: Der Node ist also von außen erreichbar.
static INBOUND: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn local_ok() -> bool {
    std::env::var("LBRY_FEED_LOCAL").as_deref() == Ok("1") // nur für Tests auf einem Rechner
}

fn public_ip(ip: &std::net::Ipv4Addr) -> bool {
    let o = ip.octets();
    !(ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified() || ip.is_multicast() || ip.is_broadcast() || (o[0] == 100 && (64..128).contains(&o[1])))
}

/// Vom Blob-Server je angenommener Verbindung gerufen.
pub fn inbound(ip: &str) {
    if ip.trim_start_matches("[::ffff:").trim_end_matches(']').parse().map(|i| public_ip(&i) || local_ok()).unwrap_or(false) {
        INBOUND.store(now_s(), std::sync::atomic::Ordering::Relaxed);
    }
}

fn reachable() -> bool {
    now_s().saturating_sub(INBOUND.load(std::sync::atomic::Ordering::Relaxed)) < 24 * 3600 || crate::bridge_iroh::serving() || crate::bridge_iroh::reach_ok()
}

static LISTED: Mutex<Option<Instant>> = Mutex::new(None);

/// Steht dieser Node gerade selbst als Einstieg im DHT?
pub fn listed() -> bool {
    LISTED.lock().unwrap_or_else(|e| e.into_inner()).map(|t| t.elapsed() < Duration::from_secs(24 * 3600)).unwrap_or(false)
}

/// Trägt den Node alle 6 Stunden ein, solange der Feed läuft und er von außen erreichbar ist.
pub fn start() {
    let mut moves = 0;
    crate::thr::spawn(move || loop {
        crate::resources::sleep_aligned(60);
        if std::mem::replace(&mut moves, crate::dht::moves()) != crate::dht::moves() {
            *LISTED.lock().unwrap_or_else(|e| e.into_inner()) = None; // neue Internet-Adresse
        }
        let due = LISTED.lock().unwrap_or_else(|e| e.into_inner()).map(|t| t.elapsed() >= REANNOUNCE).unwrap_or(true);
        if !due || crate::feed_net::own_entry().is_none() || !crate::dht::visible() || crate::bridge_iroh::behind_bridge() || !reachable() {
            continue;
        }
        match crate::dht::feed_announce(dht_key()) {
            Ok(n) if n > 0 => {
                log::info!("feed: als Einstieg eingetragen ({n} DHT-Knoten)");
                *LISTED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
            }
            Ok(_) => {}
            Err(e) => log::info!("feed: Eintrag als Einstieg nicht möglich: {e}"),
        }
    });
}

/// Feed-Nodes aus dem DHT als `ID@IP:PORT`. Blockierend, höchstens 32 zufällige werden gefragt.
pub fn find() -> Vec<String> {
    use rand::seq::SliceRandom;
    if !crate::dht::wait_ready(Duration::from_secs(20)) {
        return Vec::new();
    }
    let mut a: Vec<(std::net::Ipv4Addr, u16)> = crate::dht::find_addrs(dht_key()).into_iter().filter(|(ip, p)| *p >= 1024 && (public_ip(ip) || local_ok())).collect();
    a.shuffle(&mut rand::rng());
    a.truncate(32);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = Mutex::new(Vec::new());
    let end = Instant::now() + Duration::from_secs(40);
    std::thread::scope(|s| {
        for _ in 0..8.min(a.len()) {
            s.spawn(|| {
                while let Some((ip, p)) = a.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    if Instant::now() > end {
                        break;
                    }
                    if let Some((id, port)) = crate::network::Network::fetch_special(&format!("{ip}:{p}"), &pseudo_hash()).ok().and_then(|b| parse_answer(&b)) {
                        out.lock().unwrap_or_else(|e| e.into_inner()).push(format!("{id}@{ip}:{port}"));
                    }
                }
            });
        }
    });
    out.into_inner().unwrap_or_default()
}

// ------------------------------------------------------------------ 2. Treffpunkt je Thema

/// Wer nach welchem Thema gefragt hat: Thema (hex) → (Eintrag, Zeitpunkt), neueste zuletzt.
#[derive(Default)]
struct Room(HashMap<String, Vec<(String, Instant)>>);

impl Room {
    fn remember(&mut self, topic: &str, who: &str, now: Instant) {
        if self.0.len() >= MAX_TOPICS_KEPT && !self.0.contains_key(topic) {
            self.0.retain(|_, v| v.iter().any(|x| now.duration_since(x.1) < KEEP));
            if self.0.len() >= MAX_TOPICS_KEPT {
                return;
            }
        }
        let v = self.0.entry(topic.to_string()).or_default();
        let id = who.split('@').next().unwrap_or(who);
        v.retain(|x| x.0.split('@').next() != Some(id) && now.duration_since(x.1) < KEEP);
        v.push((who.to_string(), now));
        if v.len() > PER_TOPIC {
            v.remove(0);
        }
    }
    fn others(&self, topic: &str, me: &str, now: Instant) -> Vec<String> {
        self.0.get(topic).map(|v| v.iter().rev().filter(|x| !x.0.starts_with(me) && now.duration_since(x.1) < KEEP).map(|x| x.0.clone()).collect()).unwrap_or_default()
    }
}
static ROOM: Mutex<Option<Room>> = Mutex::new(None);

fn topic_ok(t: &str) -> bool {
    t.len() == 64 && t.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Adresse mitgeben nur im selben Heimnetz (beide privat): Dort hilft sie ohne fremde Server. Eine öffentliche IP geben wir nie weiter.
fn lan(a: &Option<std::net::SocketAddrV4>) -> Option<std::net::SocketAddrV4> {
    a.filter(|a| a.ip().is_private() || a.ip().is_loopback())
}

fn meet(topic: &str, who: &str, addr: Option<std::net::SocketAddrV4>) -> Vec<String> {
    use rand::seq::SliceRandom;
    let mut own = Vec::new();
    if let Some(key) = crate::feed_net::topic_key(topic) {
        own.extend(crate::feed_net::own_entry().map(|o| o.0));
        own.extend(crate::feed_net::nb_of(&key));
    }
    let now = Instant::now();
    let mut g = ROOM.lock().unwrap_or_else(|e| e.into_inner());
    let r = g.get_or_insert_with(Room::default);
    let mut v = r.others(topic, who, now);
    r.remember(topic, &addr.map(|a| format!("{who}@{a}")).unwrap_or_else(|| who.to_string()), now);
    drop(g);
    if addr.is_none() {
        v.iter_mut().for_each(|x| {
            x.truncate(64);
        });
    }
    v.truncate(MAX_ANSWER * 2); // die neuesten, daraus zufällig
    v.shuffle(&mut rand::rng());
    // Wer das Thema sicher hat (der Einstieg selbst und seine Nachbarn), kommt zuerst
    let mut out: Vec<String> = Vec::new();
    for x in own.into_iter().chain(v) {
        if !x.starts_with(who) && !out.iter().any(|o| o[..64] == x[..64]) {
            out.push(x);
        }
    }
    out.truncate(MAX_ANSWER);
    out
}

fn remote_v4(c: &Connection) -> Option<std::net::SocketAddrV4> {
    c.paths().iter().find_map(|p| match p.remote_addr() {
        iroh::TransportAddr::Ip(std::net::SocketAddr::V4(a)) => Some(*a),
        iroh::TransportAddr::Ip(std::net::SocketAddr::V6(a)) => a.ip().to_ipv4_mapped().map(|i| std::net::SocketAddrV4::new(i, a.port())),
        _ => None,
    })
}

#[derive(Debug, Clone)]
pub struct MeetProto;

impl ProtocolHandler for MeetProto {
    async fn accept(&self, conn: Connection) -> Result<(), AcceptError> {
        let who = conn.remote_id().to_string();
        for _ in 0..40 {
            let Ok(Ok((mut send, mut recv))) = tokio::time::timeout(Duration::from_secs(20), conn.accept_bi()).await else { break };
            let Ok(Ok(req)) = tokio::time::timeout(Duration::from_secs(10), recv.read_to_end(128)).await else { break };
            let t = String::from_utf8_lossy(&req).trim().strip_prefix("T ").unwrap_or("").to_string();
            if topic_ok(&t) && ID_HITS.allow(&who, PER_ID_HOUR) {
                let _ = send.write_all(meet(&t, &who, lan(&remote_v4(&conn))).join("\n").as_bytes()).await;
            }
            let _ = send.finish();
        }
        Ok(())
    }
}

/// Die `n` Einstiege, deren ID dem Thema am nächsten liegt (XOR). Alle Nodes wählen so dieselben.
fn nearest(topic: &[u8; 32], entries: &[EndpointId], n: usize) -> Vec<EndpointId> {
    let mut v: Vec<([u8; 32], EndpointId)> = entries.iter().map(|e| (std::array::from_fn(|i| e.as_bytes()[i] ^ topic[i]), *e)).collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v.dedup_by(|a, b| a.0 == b.0);
    v.into_iter().take(n).map(|x| x.1).collect()
}

/// Fragt einen Einstieg nach mehreren Themen (eine Verbindung). Ergebnis: Thema → Einträge.
async fn ask(ep: &Endpoint, id: EndpointId, topics: &[String]) -> Option<Vec<(String, Vec<String>)>> {
    let c = match tokio::time::timeout(Duration::from_secs(12), ep.connect(id, ALPN)).await {
        Ok(Ok(c)) => c,
        Ok(Err(e)) => {
            log::debug!("feed-meet: Einstieg {}: {e}", &id.to_string()[..8]);
            return None;
        }
        Err(_) => {
            log::debug!("feed-meet: Einstieg {}: keine Antwort", &id.to_string()[..8]);
            return None;
        }
    };
    let mut out = Vec::new();
    for key in topics {
        let r = async {
            let (mut s, mut r) = c.open_bi().await.ok()?;
            s.write_all(format!("T {}", to_hex(&crate::feed::topic_bytes(key))).as_bytes()).await.ok()?;
            s.finish().ok()?;
            r.read_to_end(MAX_ANSWER * 100).await.ok()
        };
        let Ok(Some(b)) = tokio::time::timeout(Duration::from_secs(10), r).await else { break };
        out.push((key.clone(), String::from_utf8_lossy(&b).lines().take(MAX_ANSWER).map(|l| l.trim().to_string()).collect()));
    }
    c.close(0u32.into(), b"fertig");
    log::debug!("feed-meet: Einstieg {}: {} Themen gefragt, {} Einträge", &id.to_string()[..8], topics.len(), out.iter().map(|x: &(String, Vec<String>)| x.1.len()).sum::<usize>());
    Some(out)
}

/// Wann ein Thema wieder dran ist: ohne Nachbarn anfangs alle 5 Minuten, nach einer Stunde alle 20, mit Nachbarn alle 2 Stunden.
fn pause(neighbors: usize, tries: u32) -> Duration {
    Duration::from_secs(match (neighbors, tries) {
        (0, 0..=12) => 300,
        (0, _) => 1200,
        _ => 7200,
    })
}
static ASKED: Mutex<Option<HashMap<String, (Instant, u32)>>> = Mutex::new(None);

pub fn reset() {
    *ASKED.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// Eine Runde: fällige Themen bei den passenden Einstiegen erfragen. Ergebnis: (Thema, ID, Adresse im Heimnetz).
pub async fn round(ep: &Endpoint, topics: Vec<(String, usize)>, entries: Vec<EndpointId>) -> Vec<(String, EndpointId, Option<std::net::SocketAddr>)> {
    let me = ep.id();
    let entries: Vec<EndpointId> = entries.into_iter().filter(|e| *e != me).collect();
    if entries.is_empty() {
        return Vec::new();
    }
    let mut plan: HashMap<EndpointId, Vec<String>> = HashMap::new();
    {
        let mut g = ASKED.lock().unwrap_or_else(|e| e.into_inner());
        let m = g.get_or_insert_with(HashMap::new);
        m.retain(|k, _| topics.iter().any(|t| t.0 == *k));
        for (key, n) in &topics {
            if m.get(key).map(|(t, tries)| t.elapsed() < pause(*n, *tries)).unwrap_or(false) {
                continue;
            }
            let e = m.entry(key.clone()).or_insert((Instant::now(), 0));
            *e = (Instant::now(), if *n == 0 { e.1.saturating_add(1) } else { 0 });
            for id in nearest(&crate::feed::topic_bytes(key), &entries, ASK) {
                plan.entry(id).or_default().push(key.clone());
            }
        }
    }
    let mut set = tokio::task::JoinSet::new();
    for (id, t) in plan {
        let ep = ep.clone();
        set.spawn(async move { ask(&ep, id, &t).await });
    }
    let mut out = Vec::new();
    while let Some(r) = set.join_next().await {
        for (key, l) in r.ok().flatten().unwrap_or_default() {
            for x in l {
                let (id, addr) = match x.split_once('@') {
                    Some((i, a)) => (i, a.parse::<std::net::SocketAddrV4>().ok().filter(|a| lan(&Some(*a)).is_some()).map(std::net::SocketAddr::V4)),
                    None => (x.as_str(), None),
                };
                if let Ok(id) = id.parse::<EndpointId>() {
                    if id != me && !out.iter().any(|(k, i, _)| *k == key && *i == id) {
                        out.push((key.clone(), id, addr));
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u8) -> EndpointId {
        iroh::SecretKey::from_bytes(&[n; 32]).public()
    }

    #[test]
    fn antwort_lesen() {
        let i = id(3).to_string();
        assert_eq!(parse_answer(format!("{MAGIC} {i} 7843\n").as_bytes()), Some((i.clone(), 7843)));
        for b in [format!("{MAGIC} {i}"), format!("{MAGIC} {i} 80"), format!("{MAGIC} abc 7843"), format!("lbry-census 1 {i} 7843"), String::new()] {
            assert_eq!(parse_answer(b.as_bytes()), None, "{b}");
        }
        assert_eq!(parse_answer(&[0xff, 0xfe]), None);
    }

    #[test]
    fn treffpunkt_merkt_und_vergisst() {
        let (mut r, t) = (Room::default(), Instant::now());
        let topic = "a".repeat(64);
        r.remember(&topic, "anna", t);
        assert!(r.others(&topic, "anna", t).is_empty(), "sich selbst nicht");
        r.remember(&topic, "bert@192.168.1.5:7843", t);
        r.remember(&topic, "bert@192.168.1.6:7843", t);
        assert_eq!(r.others(&topic, "anna", t), ["bert@192.168.1.6:7843"], "je ID nur der neueste Eintrag");
        assert!(r.others(&"b".repeat(64), "anna", t).is_empty(), "anderes Thema verrät nichts");
        assert!(r.others(&topic, "anna", t + KEEP).is_empty());
        for i in 0..100 {
            r.remember(&topic, &format!("n{i}"), t);
        }
        assert_eq!(r.0[&topic].len(), PER_TOPIC);
        for i in 0..MAX_TOPICS_KEPT + 50 {
            r.remember(&format!("{i:064x}"), "x", t);
        }
        assert!(r.0.len() <= MAX_TOPICS_KEPT);
    }

    #[test]
    fn alle_waehlen_dieselben_einstiege() {
        let mut e: Vec<EndpointId> = (1..40).map(id).collect();
        let t = crate::feed::topic_bytes(&"c".repeat(40));
        let a = nearest(&t, &e, ASK);
        e.reverse();
        e.push(id(1));
        assert_eq!(a, nearest(&t, &e, ASK));
        assert_eq!(a.len(), ASK);
        assert_ne!(a, nearest(&crate::feed::topic_bytes(&"d".repeat(40)), &e, ASK));
    }

    #[test]
    fn adressen_nur_im_heimnetz() {
        let a = |s: &str| Some(s.parse::<std::net::SocketAddrV4>().unwrap());
        assert!(lan(&a("192.168.1.5:7843")).is_some());
        assert!(lan(&a("93.184.216.34:7843")).is_none());
        assert!(!public_ip(&"100.72.0.1".parse().unwrap()), "Mobilfunk-NAT zählt nicht als öffentlich");
        assert!(public_ip(&"93.184.216.34".parse().unwrap()));
    }

    #[test]
    fn begrenzung() {
        let h = Hits(Mutex::new(None));
        assert!((0..5).all(|_| h.allow("a", 5)) && !h.allow("a", 5) && h.allow("b", 5));
    }
}
