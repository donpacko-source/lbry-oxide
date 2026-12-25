//! Gossip-Probe: ein unsichtbarer Testbefehl (`lbry-oxide --gossip-probe ...`), kein Teil der Oberfläche.
//! Zwei Geräte treten demselben Thema bei, schicken sich alle 5 s eine Nachricht und messen, ob und wie schnell sie ankommt.
//! Mit `--no-n0` laufen weder Relay noch DNS-Auflösung von n0: Die Gegenstelle wird mit `ID@IP:PORT` fest eingetragen
//! (das ist auch der Rückfallweg, falls die n0-Server einmal ausfallen oder uns sperren).
//! Mit `--topics N` tritt der Node N Themen bei (je Kanal eines), um den Speicherbedarf zu messen.
//!
//! Beispiele:
//!   Gerät A (VPS):   lbry-oxide --gossip-probe --port 7850 --no-n0 --secs 120
//!   Gerät B (Heim):  lbry-oxide --gossip-probe --no-n0 --peer <ID von A>@<IP von A>:7850 --secs 120

use bytes::Bytes;
use iroh::{address_lookup::memory::MemoryLookup, endpoint::presets, protocol::Router, Endpoint, EndpointAddr, EndpointId, RelayMode, SecretKey};
use iroh_gossip::{Event, Gossip, TopicId, ALPN};
use n0_future::StreamExt;
use std::collections::HashSet;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const KEY_FILE: &str = "gossip_probe_key.bin";
const MAX_TOPICS: usize = 1000;

#[derive(Debug, PartialEq)]
pub struct Opts {
    pub port: u16,
    pub no_n0: bool,
    pub secs: u64,
    pub topics: usize,
    pub peers: Vec<(EndpointId, Option<SocketAddr>)>,
    pub label: String,
}

/// `ID` oder `ID@IP:PORT`
pub fn parse_peer(s: &str) -> Result<(EndpointId, Option<SocketAddr>), String> {
    let (id, addr) = match s.split_once('@') {
        Some((i, a)) => (i, Some(a)),
        None => (s, None),
    };
    let id: EndpointId = id.trim().parse().map_err(|e| format!("ID ungültig: {e}"))?;
    let addr = match addr {
        Some(a) => Some(a.trim().parse::<SocketAddr>().map_err(|e| format!("Adresse ungültig (erwartet IP:PORT): {e}"))?),
        None => None,
    };
    Ok((id, addr))
}

pub fn parse_args(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts { port: 0, no_n0: false, secs: 60, topics: 1, peers: Vec::new(), label: String::new() };
    let mut i = 0;
    let need = |i: usize| args.get(i + 1).map(|s| s.as_str()).ok_or_else(|| format!("{} braucht einen Wert", args[i]));
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                o.port = need(i)?.parse().map_err(|_| "Port ungültig".to_string())?;
                i += 1;
            }
            "--secs" => {
                o.secs = need(i)?.parse::<u64>().map_err(|_| "Sekunden ungültig".to_string())?.clamp(5, 86400);
                i += 1;
            }
            "--topics" => {
                o.topics = need(i)?.parse::<usize>().map_err(|_| "Anzahl ungültig".to_string())?.clamp(1, MAX_TOPICS);
                i += 1;
            }
            "--peer" => {
                o.peers.push(parse_peer(need(i)?)?);
                i += 1;
            }
            "--name" => {
                o.label = need(i)?.chars().take(16).collect();
                i += 1;
            }
            "--no-n0" => o.no_n0 = true,
            x => return Err(format!("unbekannte Angabe: {x}")),
        }
        i += 1;
    }
    Ok(o)
}

/// Thema Nummer `i`: für alle Geräte gleich, damit sie sich finden.
pub fn topic_id(i: usize) -> TopicId {
    TopicId::from_bytes(crate::claim::sha256(format!("lbry-gossip-probe-v1/{i}").as_bytes()))
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn encode_msg(label: &str, ts_ms: u64, n: u64) -> Bytes {
    Bytes::from(format!("P1|{label}|{ts_ms}|{n}"))
}

/// (Absender, Sendezeit in ms, Nummer)
pub fn decode_msg(b: &[u8]) -> Option<(String, u64, u64)> {
    let s = std::str::from_utf8(b).ok()?;
    let mut p = s.split('|');
    if p.next()? != "P1" {
        return None;
    }
    let l = p.next()?.to_string();
    let t = p.next()?.parse().ok()?;
    let n = p.next()?.parse().ok()?;
    Some((l, t, n))
}

fn rss_kb() -> u64 {
    let (b, _) = crate::resources::parse_status(&std::fs::read_to_string("/proc/self/status").unwrap_or_default());
    b / 1024
}

fn load_key() -> SecretKey {
    if let Ok(b) = std::fs::read(KEY_FILE) {
        if let Ok(a) = <[u8; 32]>::try_from(b.as_slice()) {
            return SecretKey::from_bytes(&a);
        }
    }
    let k = SecretKey::generate();
    let _ = std::fs::write(KEY_FILE, k.to_bytes());
    k
}

#[derive(Default)]
struct Stats {
    recv: u64,
    lat_sum: i64,
    lat_min: i64,
    lat_max: i64,
    senders: HashSet<String>,
    nb: usize,
    lagged: u64,
}

pub fn run(args: &[String]) {
    let mut o = match parse_args(args) {
        Ok(o) => o,
        Err(e) => {
            println!("{e}");
            println!("Aufruf: lbry-oxide --gossip-probe [--port P] [--no-n0] [--peer ID[@IP:PORT]]... [--secs N] [--topics N] [--name X]");
            return;
        }
    };
    let rt = match tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("gossip-rt").enable_all().build() {
        Ok(r) => r,
        Err(e) => {
            println!("Runtime: {e}");
            return;
        }
    };
    rt.block_on(async move {
        if let Err(e) = run_async(&mut o).await {
            println!("FEHLER: {e}");
        }
    });
}

async fn run_async(o: &mut Opts) -> Result<(), String> {
    let key = load_key();
    let me = key.public();
    if o.label.is_empty() {
        o.label = me.to_string().chars().take(8).collect();
    }
    let mem = MemoryLookup::new();
    let bind = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, o.port);
    let b = if o.no_n0 { Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled) } else { Endpoint::builder(presets::N0) };
    let ep = b.secret_key(key).address_lookup(mem.clone()).bind_addr(bind).map_err(|e| e.to_string())?.bind().await.map_err(|e| e.to_string())?;
    let gossip = Gossip::builder().spawn(ep.clone());
    let router = Router::builder(ep.clone()).accept(ALPN, gossip.clone()).spawn();
    println!("GOSSIP-PROBE BEREIT.");
    println!("ID: {}", ep.id());
    println!("Modus: {}", if o.no_n0 { "ohne n0 (kein Relay, keine DNS-Auflösung)" } else { "Standard (n0-Relay und DNS)" });
    println!("Auf dem anderen Gerät:  lbry-oxide --gossip-probe {}--peer {}@<DEINE-IP>:{}", if o.no_n0 { "--no-n0 " } else { "" }, ep.id(), if o.port == 0 { "<PORT>".to_string() } else { o.port.to_string() });
    let mut boot: Vec<EndpointId> = Vec::new();
    for (id, addr) in &o.peers {
        if let Some(a) = addr {
            mem.add_endpoint_info(EndpointAddr::new(*id).with_ip_addr(*a));
        }
        boot.push(*id);
    }
    let rss0 = rss_kb();
    let stats = Arc::new(Mutex::new(Stats { lat_min: i64::MAX, ..Default::default() }));
    let t0 = Instant::now();
    let mut senders = Vec::new();
    let mut first_join_ms: Option<u128> = None;
    for i in 0..o.topics {
        let mut sub = gossip.subscribe(topic_id(i), boot.clone()).await.map_err(|e| e.to_string())?;
        if i == 0 && !boot.is_empty() {
            match tokio::time::timeout(Duration::from_secs(30), sub.joined()).await {
                Ok(Ok(())) => first_join_ms = Some(t0.elapsed().as_millis()),
                Ok(Err(e)) => println!("Beitritt fehlgeschlagen: {e}"),
                Err(_) => println!("Nach 30 s noch kein Nachbar (Gegenstelle nicht erreichbar?)"),
            }
        }
        let (tx, mut rx) = sub.split();
        senders.push(tx);
        let st = stats.clone();
        let label = o.label.clone();
        let first = i == 0;
        tokio::spawn(async move {
            if first {
                st.lock().unwrap_or_else(|e| e.into_inner()).nb = rx.neighbors().count();
            }
            while let Some(ev) = rx.next().await {
                let Ok(ev) = ev else { break };
                let mut g = st.lock().unwrap_or_else(|e| e.into_inner());
                if first {
                    g.nb = rx.neighbors().count();
                }
                match ev {
                    Event::Received(m) => {
                        if !first {
                            continue;
                        }
                        if let Some((from, ts, n)) = decode_msg(&m.content) {
                            if from == label {
                                continue;
                            }
                            let lat = now_ms() as i64 - ts as i64;
                            g.recv += 1;
                            g.lat_sum += lat;
                            g.lat_min = g.lat_min.min(lat);
                            g.lat_max = g.lat_max.max(lat);
                            g.senders.insert(from.clone());
                            println!("  angekommen: #{n} von {from} nach {lat} ms");
                        }
                    }
                    Event::Lagged => g.lagged += 1,
                    _ => {}
                }
            }
        });
    }
    println!("{} Thema/Themen offen, Speicher {} MB. Läuft {} s …", o.topics, rss0 / 1024, o.secs);
    let mut sent = 0u64;
    let end = Instant::now() + Duration::from_secs(o.secs);
    let mut tick = tokio::time::interval(Duration::from_secs(5));
    let mut next_status = Instant::now() + Duration::from_secs(10);
    while Instant::now() < end {
        tick.tick().await;
        sent += 1;
        if let Some(tx) = senders.first() {
            if let Err(e) = tx.broadcast(encode_msg(&o.label, now_ms(), sent)).await {
                println!("  Senden fehlgeschlagen: {e}");
            }
        }
        if Instant::now() >= next_status {
            next_status += Duration::from_secs(10);
            let g = stats.lock().unwrap_or_else(|e| e.into_inner());
            println!("  Stand: Nachbarn {}, empfangen {}, gesendet {}, Speicher {} MB", g.nb, g.recv, sent, rss_kb() / 1024);
        }
    }
    let g = stats.lock().unwrap_or_else(|e| e.into_inner());
    println!("ERGEBNIS:");
    println!("  Modus: {}", if o.no_n0 { "ohne n0" } else { "mit n0" });
    println!("  Beitritt zum ersten Nachbarn: {}", first_join_ms.map(|m| format!("{m} ms")).unwrap_or_else(|| if boot.is_empty() { "wartete auf eine Gegenstelle".into() } else { "nicht erfolgt".into() }));
    println!("  Nachbarn am Ende: {}   Absender gesehen: {}", g.nb, g.senders.len());
    println!("  gesendet: {sent}   empfangen: {}   verpasst-Meldungen: {}", g.recv, g.lagged);
    if g.recv > 0 {
        println!("  Verzögerung: mittel {} ms, kleinste {} ms, größte {} ms (setzt gleiche Uhrzeit auf beiden Geräten voraus)", g.lat_sum / g.recv as i64, g.lat_min, g.lat_max);
    }
    println!("  Speicher: Start {} MB, Ende {} MB, Themen {}", rss0 / 1024, rss_kb() / 1024, o.topics);
    drop(g);
    let _ = router.shutdown().await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nachricht_hin_und_zurueck() {
        let b = encode_msg("abc", 1_700_000_000_123, 7);
        assert_eq!(decode_msg(&b), Some(("abc".to_string(), 1_700_000_000_123, 7)));
        assert_eq!(decode_msg(b"X1|a|1|2"), None);
        assert_eq!(decode_msg(b"P1|a|x|2"), None);
    }

    #[test]
    fn themen_sind_stabil_und_verschieden() {
        assert_eq!(topic_id(0), topic_id(0));
        assert_ne!(topic_id(0), topic_id(1));
    }

    #[test]
    fn angaben_lesen() {
        let id = SecretKey::generate().public().to_string();
        let a: Vec<String> = ["--port", "7850", "--no-n0", "--secs", "30", "--topics", "20", "--peer"].iter().map(|s| s.to_string()).chain([format!("{id}@10.0.0.5:7850")]).collect();
        let o = parse_args(&a).unwrap();
        assert_eq!((o.port, o.no_n0, o.secs, o.topics), (7850, true, 30, 20));
        assert_eq!(o.peers.len(), 1);
        assert_eq!(o.peers[0].1, Some("10.0.0.5:7850".parse().unwrap()));
        assert!(parse_args(&["--peer".into(), "kaputt".into()]).is_err());
        assert!(parse_args(&["--unbekannt".into()]).is_err());
        assert!(parse_args(&["--port".into()]).is_err());
        assert_eq!(parse_args(&["--topics".into(), "99999".into()]).unwrap().topics, MAX_TOPICS);
    }
}
