//! DHT-Anbindung: ersetzt den alten PING/PONG-Platzhalter durch die
//! lbrynet-kompatible Schicht aus dem Crate `lbry-dht`.
//!
//! Dateien (bewusst NICHT `peers.txt`, die gehört dem TCP-Teil in network.rs):
//!   dht_seeds.txt    Seed-Liste, eine Adresse pro Zeile (optional)
//!   dht_peers.txt    Cache der zuletzt bekannten DHT-Kontakte (automatisch)
//!   dht_nodes.txt    Liste aller Nodes im Netz, die auch Fremden antworten, für die direkte Suche (automatisch)
//!   dht_announced.txt  wann welcher Blob zuletzt angekündigt wurde (automatisch)
//!   dht_node_id.txt  stabile Node-ID (automatisch)
//!
//! Umgebungsvariablen:
//!   LBRY_DHT_PORT      UDP-Port, Standard 5557
//!   LBRY_TCP_PORT      TCP-Port der Blob-Node, der im DHT angekündigt wird (wie in network.rs)
//!   LBRY_DHT_PING      zusätzlicher Seed (alte Variable, bleibt erhalten)
//!   LBRY_DHT_ANNOUNCE  0/1, überschreibt `visible` aus node_config.json
//!   LBRY_DHT_ANNOUNCE_ALL  1 = jeden Blob ankündigen, Standard: nur SD-Blobs und ihr erster Daten-Blob
//!   LBRY_DHT_INTS      1 = Root-Keys als Integer senden (ältere Daemons)
//!   LBRY_DHT_TIMEOUT_MS  Zeitlimit pro DHT-Anfrage in Millisekunden, Standard 5000
//!   LBRY_DHT_EXTRA     0 = ohne fremde Prüfadresse und Einmal-Absender (nur zum Vergleichen)

use lbry_dht::bootstrap::{load_or_create_node_id, load_seeds, parse_seeds};
use lbry_dht::id::from_hex;
use lbry_dht::node::{Config, Node as DhtNode};
use lbry_dht::KeyStyle;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::path::Path;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

static NODE: OnceLock<DhtNode> = OnceLock::new();
static WAKE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Weckt die Ankündigungsschleife sofort (z. B. nach einem fertigen Download),
/// statt auf den nächsten 30-Sekunden-Takt zu warten.
pub fn wake() {
    WAKE.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Zählt, wie oft unsere Internet-Adresse eine andere geworden ist. Wer sie irgendwo eingetragen hat, trägt sie dann neu ein.
static MOVES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn moves() -> u32 {
    MOVES.load(std::sync::atomic::Ordering::Relaxed)
}

/// Einmal alles gesammelt ankündigen, auch unter der Schwelle (`POST /api/dht/sammeltest`), mit Gegenprobe von außen.
static BULK_TEST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn bulk_test() {
    BULK_TEST.store(true, std::sync::atomic::Ordering::Relaxed);
    wake();
}

const SEEDS_FILE: &str = "dht_seeds.txt";

/// Öffentliche Einstiegspunkte des LBRY-Netzes, nur genutzt, wenn `dht_seeds.txt` fehlt oder leer ist.
/// Nicht erreichbare Namen werden beim Auflösen übersprungen. Wer eigene Seeds will, legt `dht_seeds.txt` an.
const DEFAULT_SEEDS: &str = "s1.lbry.network:4444\n3.122.90.177:4444\n65.109.55.43:4444\n216.66.113.96:4444\nlbrynet1.lbry.com:4444\n";

fn seeds_or_default() -> Vec<std::net::SocketAddrV4> {
    let v = load_seeds(Path::new(SEEDS_FILE));
    if v.is_empty() {
        parse_seeds(DEFAULT_SEEDS)
    } else {
        v
    }
}
const PEERS_FILE: &str = "dht_peers.txt";
const LIST_FILE: &str = "dht_nodes.txt";
const ID_FILE: &str = "dht_node_id.txt";
/// Erste Zeile der Node-Liste und des Merkzettels der Ankündigungen. Fehlt sie, stammt die Datei von einer Fassung, die auch
/// Nodes hinter Routern aufnahm und alles über den eigenen Port eintrug: Dann entsteht beides neu.
const MARK: &str = "# v2: nur Nodes, die auch Fremden antworten";

/// Takt der Hauptschleife und Wiederholungsintervall pro Blob. Beides sind Annahmen,
/// nicht aus lbrynet übernommen (dort nicht verifiziert). Per Umgebung änderbar:
///   LBRY_DHT_REANNOUNCE_SECS (Standard 21600 = 6 Stunden), LBRY_DHT_PARALLEL (Standard 16)
/// Einträge halten 24 Stunden, das lbry-sdk erneuert nach 12. In dieser Zeit verschwindet aber ein großer Teil der Nodes und
/// neue kommen dazu, bei denen noch nichts steht (gemessen am 26.12.2026: 17 von 117 in drei Stunden).
const TICK: Duration = Duration::from_secs(30);
const DEFAULT_REANNOUNCE_SECS: u64 = 21_600;
const DEFAULT_PARALLEL: usize = 16;
const MANY_HASHES: usize = 10_000;
/// Warten so viele Hashes, wird gesammelt angekündigt statt einzeln.
/// `LBRY_DHT_BULK_MIN` setzt eine eigene Schwelle (0 = nie gesammelt).
const BULK_MIN: usize = 500;
/// So lange gilt die Karte des Netzes.
const MAP_AGE: Duration = Duration::from_secs(20 * 60);
/// So lange gilt eine bestandene Gegenprobe der Karte.
const CHECK_AGE: Duration = Duration::from_secs(6 * 3600);

/// Zustand der Sammel-Ankündigung.
#[derive(Default)]
struct Bulk {
    map: Option<lbry_dht::node::NetMap>,
    checked: Option<Instant>,
    off_until: Option<Instant>,
}

impl Bulk {
    fn usable(&self, waiting: usize) -> bool {
        let min: usize = std::env::var("LBRY_DHT_BULK_MIN").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(BULK_MIN);
        min > 0 && waiting >= min && self.off_until.map(|t| Instant::now() >= t).unwrap_or(true)
    }

    fn pause(&mut self, why: &str) {
        println!("dht: Sammel-Ankündigung pausiert eine Stunde ({why}), es geht einzeln weiter");
        self.map = None;
        self.checked = None;
        self.off_until = Some(Instant::now() + Duration::from_secs(3600));
    }

    /// Eine Runde (rund eine Minute). Ergebnis je bearbeitetem Hash: angekommen oder nicht. `None`: bitte einzeln ankündigen.
    fn run(&mut self, node: &DhtNode, keys: &[[u8; 48]]) -> Option<Vec<([u8; 48], bool)>> {
        if self.map.as_ref().map(|m| m.built.elapsed() > MAP_AGE).unwrap_or(true) {
            // Entsteht die Liste aller Nodes gerade, ist die Karte danach in einer Sekunde fertig
            for _ in 0..600 {
                if !LIST_BUSY.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let t = Instant::now();
            let old = self.map.take();
            self.map = node.net_map(old.as_ref());
            let Some(m) = &self.map else {
                self.pause("Netz nicht überschaubar");
                return None;
            };
            save_list(node);
            println!("dht: Karte des Netzes: {} Nodes in {:.0} s, {} Adressen ohne Antwort", m.len(), t.elapsed().as_secs_f64(), m.dead());
            // Gegenprobe mit der gewöhnlichen Suche: stimmen die nächsten Nodes überein?
            if self.checked.map(|t| t.elapsed() > CHECK_AGE).unwrap_or(true) {
                let c: Vec<f64> = std::thread::scope(|s| {
                    let hs: Vec<_> = (0..5).map(|_| s.spawn(|| node.net_map_check(m, lbry_dht::id::random_id()))).collect();
                    hs.into_iter().filter_map(|h| h.join().ok().flatten()).collect()
                });
                let share = c.iter().sum::<f64>() / c.len().max(1) as f64;
                println!("dht: Gegenprobe der Karte {:.0} %", share * 100.0);
                if share < 0.7 {
                    self.pause("Gegenprobe passt nicht");
                    return None;
                }
                self.checked = Some(Instant::now());
            }
        }
        let m = self.map.as_mut()?;
        let t = Instant::now();
        let res = node.announce_bulk(m, keys, Duration::from_secs(60));
        let done: Vec<([u8; 48], bool)> = res.iter().map(|b| (b.key, b.stored >= 4)).collect();
        let ok = done.iter().filter(|d| d.1).count();
        println!("dht: gesammelt {ok} von {} in {:.0} s bei {} Nodes", done.len(), t.elapsed().as_secs_f64(), m.len());
        if ok * 2 < done.len() || done.is_empty() {
            self.pause("zu wenige Einträge bestätigt");
            return None;
        }
        Some(done)
    }
}

fn env_u16(name: &str) -> Option<u16> {
    std::env::var(name).ok().and_then(|s| s.trim().parse().ok())
}

/// Wie `run_from_env`, mit dem TCP-Port aus den Kommandozeilenargumenten.
/// `LBRY_TCP_PORT` hat Vorrang, genau wie in `Network::start`.
#[allow(dead_code)]
pub fn run_with_tcp_port(port: u16) {
    run(Some(port));
}

/// Die eine Sperre für jeden eigenen Eintrag im DHT (Videos, Netzgröße, Feed, iroh, Brücke, Reflector).
fn entry_allowed() -> Result<(), String> {
    if crate::limits::phone() {
        return Err("Handy: trägt sich nicht ins DHT ein".into());
    }
    Ok(())
}

fn announce_enabled() -> bool {
    if crate::settings::viewer() || entry_allowed().is_err() {
        return false;
    }
    match std::env::var("LBRY_DHT_ANNOUNCE").ok().as_deref() {
        Some("0") => return false,
        Some("1") => return true,
        _ => {}
    }
    crate::config::NodeConfig::load("node_config.json").map(|c| c.visible).unwrap_or(true)
}

/// UDP-Port des LBRY-DHT.
pub fn udp_port() -> u16 {
    env_u16("LBRY_DHT_PORT").unwrap_or(5557)
}

fn run(tcp_arg: Option<u16>) {
    let udp_port = udp_port();
    let tcp_port = env_u16("LBRY_TCP_PORT").or(tcp_arg).unwrap_or(5555);

    let mut cfg = Config::new(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, udp_port));
    cfg.node_id = load_or_create_node_id(Path::new(ID_FILE));
    cfg.peer_port = tcp_port;
    // Zeitlimit pro Anfrage in ms (Standard 5000), z. B. LBRY_DHT_TIMEOUT_MS=12000 für langsame Heim-Nodes.
    if let Some(ms) = env_u16("LBRY_DHT_TIMEOUT_MS") {
        cfg.rpc_timeout = Duration::from_millis(ms as u64);
    }
    if std::env::var("LBRY_DHT_INTS").as_deref() == Ok("1") {
        cfg.key_style = KeyStyle::Int;
    }
    cfg.extra_sockets = std::env::var("LBRY_DHT_EXTRA").as_deref() != Ok("0");
    let node = match DhtNode::start(cfg) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("dht: Start fehlgeschlagen (UDP {udp_port}): {e}");
            return;
        }
    };
    println!("dht: UDP {udp_port}, Blob-TCP {tcp_port}, ankündigen: {}", announce_enabled());
    crate::portmap::add_extra(udp_port, "UDP"); // damit auch andere zuerst fragen können

    let mut seeds = seeds_or_default();
    if let Ok(p) = std::env::var("LBRY_DHT_PING") {
        seeds.extend(parse_seeds(&p));
    }
    let join = |node: &DhtNode| {
        let ok = node.bootstrap_persistent(&seeds, Some(Path::new(PEERS_FILE)));
        println!("dht: {ok} Kandidaten erreichbar ({} Seeds), {} Kontakte", seeds.len(), node.routing_len());
    };
    // Mit der Liste vom letzten Lauf kann sofort gesucht werden, sonst erst nach dem Einstieg ins Netz
    let ready = load_list(&node);
    if !ready {
        join(&node);
    }
    let _ = NODE.set(node);
    let node = NODE.get().expect("NODE gesetzt");
    if ready {
        join(node);
    }
    if !crate::limits::phone() {
        keep_list(node); // auf dem Handy erst, wenn wirklich gesucht wird
    }
    crate::thr::spawn(move || netsize_loop(node));
    crate::thr::spawn(crate::geoip::ensure);
    let reannounce = Duration::from_secs(
        std::env::var("LBRY_DHT_REANNOUNCE_SECS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(DEFAULT_REANNOUNCE_SECS),
    );
    let parallel: usize = std::env::var("LBRY_DHT_PARALLEL")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .filter(|n| *n >= 1)
        .unwrap_or(DEFAULT_PARALLEL);
    let announce_all = std::env::var("LBRY_DHT_ANNOUNCE_ALL").as_deref() == Ok("1");
    let mut kinds: Kinds = Kinds::default();
    let mut last: HashMap<[u8; 48], Instant> = HashMap::new();
    let mut witnesses = Witnesses::default();
    load_announced(&mut last, reannounce, &mut witnesses);
    let mut last_save = Instant::now();
    let mut bulk = Bulk::default();
    let mut last_reach: Option<Instant> = None;
    let mut reach_round = rand::random::<u16>() as usize;
    let mut looks = Looks::default();
    let mut mesh = crate::mesh::Entries::default();
    loop {
        if node.routing_len() == 0 {
            node.bootstrap_persistent(&seeds, Some(Path::new(PEERS_FILE)));
        }
        let mut backlog = false;
        let announce = announce_enabled(); // der Schalter gilt ohne Neustart
        let way = crate::way::now();
        let via_bridge = way.bridge || announce && !way.direct;
        if !announce && !way.bridge {
            if way.mesh {
                crate::stats::reach_set("mesh", "andere LBRY Oxide laden direkt bei dir, auch ohne offenen Port");
            } else if crate::limits::phone() {
                crate::stats::reach_set("handy", "das Handy trägt sich nicht ins LBRY-Netz ein");
            } else {
                crate::stats::reach_set("aus", "Sichtbarkeit ist aus, es wird nichts angekündigt");
            }
        }
        if via_bridge {
            crate::blobindex::tick(); // sonst übernimmt das die Ankündigung
            if way.mesh && !crate::bridge_iroh::linked() {
                crate::stats::reach_set("mesh", "andere LBRY Oxide laden direkt bei dir, auch ohne offenen Port");
            } else if !way.bridge {
                crate::stats::reach_set("zu", "von außen kommt niemand durch, deshalb trägt sich dein Node nicht als Anbieter ein");
            } else if crate::bridge_iroh::linked() {
                crate::stats::reach_set("bruecke", "die Brücke kündigt deine Videos mit ihrer Adresse an");
            } else {
                crate::stats::reach_set("suche", "noch keine Brücke verbunden, bis dahin kann niemand bei dir holen");
            }
        } else if announce && crate::settings::node_on() {
            keep_list(node);
            if witnesses.due() && witnesses.moved(node) {
                MOVES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                last.clear();
                (bulk, looks) = (Bulk::default(), Looks::default());
                last_reach = Some(Instant::now());
            }
            backlog = announce_tick(node, &mut last, &mut kinds, announce_all, reannounce, parallel, &mut bulk);
        }
        if way.mesh {
            keep_list(node);
        }
        backlog |= crate::mesh::tick(node, &mut mesh, reannounce);
        // Der Erreichbarkeitstest läuft nach der ersten Ankündigung, nicht erst, wenn kein Rückstand mehr da ist
        // (neue Blobs erzeugen ständig einen kleinen Rückstand: der Test käme sonst nach einem Neustart erst nach über einer Stunde).
        if announce && !via_bridge && crate::settings::node_on() && !last.is_empty() {
            let due = reach_due(last_reach.map(|t| t.elapsed()));
            if due {
                reach_check(node, reach_round, &mut looks);
                reach_round += 1;
                last_reach = Some(Instant::now());
            }
        }
        if last_save.elapsed() > Duration::from_secs(if last.len() > MANY_HASHES { 1800 } else { 300 }) {
            let _ = node.save_peers(Path::new(PEERS_FILE));
            save_announced(&last, reannounce, &witnesses);
            last_save = Instant::now();
        }
        let secs = if backlog { 1 } else { TICK.as_secs() };
        for _ in 0..secs {
            if WAKE.swap(false, std::sync::atomic::Ordering::Relaxed) {
                break;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    }
}

/// Ist der nächste Erreichbarkeitstest fällig? Erster Test sofort, danach alle 5 Minuten.
fn reach_due(since_last: Option<Duration>) -> bool {
    since_last.map(|t| t > Duration::from_secs(300)).unwrap_or(true)
}

const ANNOUNCED_FILE: &str = "dht_announced.txt";

/// Merkt sich, wann welcher Blob zuletzt angekündigt wurde, damit ein Neustart (Update)
/// nicht alles von vorn ankündigt. Nur Einträge, die noch jünger als das Intervall sind.
fn save_announced(last: &HashMap<[u8; 48], Instant>, reannounce: Duration, witnesses: &Witnesses) {
    let now_unix = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut out = format!("{MARK}\n{}", witnesses.lines());
    for (h, t) in last {
        let age = t.elapsed();
        if age < reannounce {
            out.push_str(&format!("{} {}\n", lbry_dht::id::hex(h), now_unix.saturating_sub(age.as_secs())));
        }
    }
    let tmp = format!("{ANNOUNCED_FILE}.tmp");
    if std::fs::write(&tmp, out).is_ok() {
        let _ = std::fs::rename(&tmp, ANNOUNCED_FILE);
    }
}

fn load_announced(last: &mut HashMap<[u8; 48], Instant>, reannounce: Duration, witnesses: &mut Witnesses) {
    let Ok(text) = std::fs::read_to_string(ANNOUNCED_FILE) else { return };
    if !text.starts_with(MARK) {
        println!("dht: Ankündigungen aus der letzten Sitzung kamen noch vom eigenen Port, alles wird neu eingetragen");
        return;
    }
    *witnesses = Witnesses::read(&text);
    let now_unix = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut n = 0usize;
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let (Some(h), Some(t)) = (it.next(), it.next()) else { continue };
        let (Some(h), Ok(t)) = (from_hex::<48>(h), t.parse::<u64>()) else { continue };
        let age = Duration::from_secs(now_unix.saturating_sub(t));
        if age < reannounce {
            if let Some(at) = Instant::now().checked_sub(age) {
                last.insert(h, at);
                n += 1;
            }
        }
    }
    println!("dht: {n} Ankündigungen aus der letzten Sitzung übernommen");
}

/// Alle Blobs in `blobs/`, deren Dateiname ein SHA-384-Hash (96 Hex) ist.
/// Zähler für die Diagnose: wie viele Ankündigungen neu waren, wie viele wiederholt wurden und wie viele Einträge
/// aus dem Merkzettel gestrichen wurden, weil ihr Hash gerade nicht mehr zur Ankündigung bestimmt war.
static ANN_NEW: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static ANN_AGAIN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static ANN_FORGOT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn ann_split() -> (u64, u64, u64) {
    use std::sync::atomic::Ordering::Relaxed;
    (ANN_NEW.load(Relaxed), ANN_AGAIN.load(Relaxed), ANN_FORGOT.load(Relaxed))
}

fn local_blob_hashes() -> Vec<[u8; 48]> {
    let mut out = Vec::new();
    for e in crate::shelf::entries() {
        if let Some(name) = e.file_name().to_str() {
            if name.len() == 96 {
                if let Some(h) = from_hex::<48>(name) {
                    out.push(h);
                }
            }
        }
    }
    out.shrink_to_fit();
    out.sort_unstable();
    out
}

type LocalCache = Option<(Option<std::time::SystemTime>, Instant, u64, std::sync::Arc<Vec<[u8; 48]>>)>;

static LOCAL: std::sync::Mutex<LocalCache> = std::sync::Mutex::new(None);

/// Für die Diagnose: Einträge anderer Nodes, die wir für das Netz aufheben, und ihr Arbeitsspeicher.
pub fn foreign() -> (usize, usize) {
    NODE.get().map_or((0, 0), |n| n.stored())
}

/// Alle zwei Minuten: Sobald der Blob-Index steht, braucht die Liste niemand mehr.
pub fn tidy() {
    if crate::blobindex::active() {
        *LOCAL.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// Hashes aller lokalen Blobs, gemerkt, solange sich die Änderungszeit des Blob-Ordners nicht ändert (höchstens 10 Minuten).
/// Ohne das las die Ankündigungsschleife alle 30 s den ganzen Ordner (bei 150 000 Blobs rund 1 s CPU je Durchlauf).
/// Die Zahl ändert sich mit jeder neuen Liste; wer die Liste weiterverarbeitet, kann damit Unverändertes überspringen.
fn local_blob_hashes_cached() -> (std::sync::Arc<Vec<[u8; 48]>>, u64) {
    let mt = crate::shelf::changed();
    let mut g = LOCAL.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((m0, t, gen, v)) = g.as_ref() {
        if mt.is_some() && *m0 == mt && t.elapsed() < Duration::from_secs(600) {
            return (v.clone(), *gen);
        }
    }
    let gen = g.as_ref().map(|c| c.2 + 1).unwrap_or(1);
    let v = std::sync::Arc::new(local_blob_hashes());
    *g = Some((mt, Instant::now(), gen, v.clone()));
    (v, gen)
}

/// SD-Blobs sind Klartext-JSON mit "stream_hash"; ihr erster Daten-Blob ("Head") steht darin.
/// Ergebnis pro Blob gemerkt: None = normaler Daten-Blob, Some(head) = SD-Blob (head optional).
///
/// Gemerkt wird nur, was nötig ist: die SD-Blobs (mit Head) einzeln, alle übrigen Blobs nur als 16-Byte-Kürzel.
/// Früher stand jeder Blob mit seinem vollen Hash in der Tabelle (bei einer Million Blobs rund 100 MB).
#[derive(Default)]
struct Kinds {
    sd: HashMap<[u8; 48], Option<[u8; 48]>>,
    other: std::collections::HashSet<u128>,
    /// Nummer der Blob-Liste, mit der zuletzt abgeglichen wurde (0 = noch nie).
    gen: u64,
}

fn k128(h: &[u8; 48]) -> u128 {
    let mut a = [0u8; 16];
    a.copy_from_slice(&h[..16]);
    u128::from_be_bytes(a)
}

impl Kinds {
    /// Gleicht mit der aktuellen Menge ab: Verschwundenes wird vergessen, Neues wird einmal eingeordnet.
    fn refresh<'a, I: Iterator<Item = &'a [u8; 48]>>(&mut self, hs: I) {
        let mut sd = HashMap::with_capacity(self.sd.len());
        let mut other = std::collections::HashSet::with_capacity(self.other.len());
        for h in hs {
            if let Some(v) = self.sd.get(h) {
                sd.insert(*h, *v);
                continue;
            }
            let k = k128(h);
            if self.other.contains(&k) {
                other.insert(k);
                continue;
            }
            match classify(h) {
                Some(head) => {
                    sd.insert(*h, head);
                }
                None => {
                    other.insert(k);
                }
            }
        }
        self.sd = sd;
        self.other = other;
    }
}

fn classify(h: &[u8; 48]) -> Option<Option<[u8; 48]>> {
    classify_in("blobs", h)
}

/// Wie `classify`, aber in einem frei wählbaren Ordner (für den Blob-Index und Tests).
pub(crate) fn classify_in(dir: &str, h: &[u8; 48]) -> Option<Option<[u8; 48]>> {
    use std::io::Read;
    let mut f = crate::shelf::open_in(dir, &lbry_dht::id::hex(h)).ok()?;
    // Volle Daten-Blobs haben genau diese Größe, SD-Blobs nie: nicht erst lesen (auf Festplatten spart das eine Kopfbewegung)
    if f.metadata().map(|m| m.len() == 2 * 1024 * 1024).unwrap_or(false) {
        return None;
    }
    let mut first = [0u8; 1];
    if f.read(&mut first).ok()? != 1 || first[0] != b'{' {
        return None;
    }
    let mut text = String::new();
    f.read_to_string(&mut text).ok()?;
    let text = format!("{{{text}");
    if !text.contains("\"stream_hash\"") {
        return None;
    }
    // erster "blob_hash" der Liste "blobs" (blob_num 0); gelesen ohne JSON-Bibliothek
    let head = text.find("\"blobs\"").and_then(|i| {
        let rest = &text[i..];
        let j = rest.find("\"blob_hash\"")?;
        let after = &rest[j + "\"blob_hash\"".len()..];
        let q1 = after.find('"')?;
        let val = &after[q1 + 1..];
        let q2 = val.find('"')?;
        from_hex::<48>(&val[..q2])
    });
    Some(head)
}

/// Für den Seeder: Liste aller lokalen Blobs (nur ohne Blob-Index) und alle SD-Blobs mit ihrem Head-Blob.
/// Unverändertes kostet nichts: die Liste wird nur neu gelesen, wenn sich der Blob-Ordner geändert hat.
pub fn local_sds() -> (Option<std::sync::Arc<Vec<[u8; 48]>>>, Vec<([u8; 48], Option<[u8; 48]>)>) {
    static K: std::sync::Mutex<Option<Kinds>> = std::sync::Mutex::new(None);
    if let Some(v) = crate::blobindex::sd_list() {
        *K.lock().unwrap_or_else(|e| e.into_inner()) = None;
        return (None, v);
    }
    let (local, gen) = local_blob_hashes_cached();
    let mut g = K.lock().unwrap_or_else(|e| e.into_inner());
    let k = g.get_or_insert_with(Kinds::default);
    if k.gen != gen {
        k.refresh(local.iter());
        k.gen = gen;
    }
    let v = k.sd.iter().map(|(a, b)| (*a, *b)).collect();
    (Some(local), v)
}

static SDHEAD_CACHE: std::sync::Mutex<Option<Kinds>> = std::sync::Mutex::new(None);

/// Aus einer Menge Blob-Hashes (Hex) die SD-Blobs und deren Head-Blobs (erster Blob des Streams, falls in der Menge).
/// Das kündigt auch das alte SDK an (`announce_head_and_sd_only`). Ergebnis je Hash wird gemerkt (Blobs ändern sich nicht).
pub fn sd_head_subset(set: &std::collections::HashSet<String>) -> std::collections::HashSet<String> {
    let mut g = SDHEAD_CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let cache = g.get_or_insert_with(Kinds::default);
    let bs: Vec<[u8; 48]> = set.iter().filter_map(|h| from_hex::<48>(h)).collect();
    cache.refresh(bs.iter());
    let mut out = std::collections::HashSet::new();
    for b in &bs {
        if let Some(head) = cache.sd.get(b) {
            out.insert(lbry_dht::id::hex(b));
            if let Some(hd) = head {
                let hs = lbry_dht::id::hex(hd);
                if set.contains(&hs) {
                    out.insert(hs);
                }
            }
        }
    }
    out
}

/// Kündigt alle Blobs an, deren letzte Ankündigung länger als `reannounce` her ist
/// (neue Blobs zuerst, danach die ältesten). Pro Aufruf höchstens `parallel * 4` Blobs,
/// verteilt auf `parallel` Threads, damit die Schleife nicht minutenlang blockiert.
/// Gibt `true` zurück, wenn noch Blobs auf ihre Ankündigung warten (dann sofort weitermachen).
fn announce_tick(
    node: &DhtNode,
    last: &mut HashMap<[u8; 48], Instant>,
    kinds: &mut Kinds,
    announce_all: bool,
    reannounce: Duration,
    parallel: usize,
    bulk: &mut Bulk,
) -> bool {
    crate::blobindex::tick();
    if crate::blobindex::building_first() {
        return false; // gleich steht die Auswahl fertig im Index
    }
    // Ab sehr vielen Blobs kommt die Auswahl aus dem Blob-Index statt aus dem Ordner (nicht bei LBRY_DHT_ANNOUNCE_ALL=1: das braucht alle Hashes).
    let sd_idx: Option<Vec<([u8; 48], Option<[u8; 48]>)>> = if announce_all { None } else { crate::blobindex::sd_list() };
    let via_index = sd_idx.is_some();
    let (local, gen) = if via_index { (std::sync::Arc::new(Vec::new()), 0) } else { local_blob_hashes_cached() };
    let local_n = if via_index { crate::blobindex::usage().map(|u| u.0).unwrap_or(0) } else { local.len() };
    if !via_index && kinds.gen != gen {
        kinds.refresh(local.iter());
        kinds.gen = gen;
    }
    // Standard: nur SD-Blobs und deren Head-Blob. Mit LBRY_DHT_ANNOUNCE_ALL=1 alle Blobs.
    let mut all: Vec<[u8; 48]> = if announce_all {
        (*local).clone()
    } else if let Some(sds) = &sd_idx {
        let mut v: Vec<[u8; 48]> = Vec::new();
        for (h, head) in sds {
            v.push(*h);
            if let Some(hd) = head {
                if crate::blobindex::contains_hash(hd) == Some(true) {
                    v.push(*hd);
                }
            }
        }
        v.sort();
        v.dedup();
        v
    } else {
        let mut v: Vec<[u8; 48]> = Vec::new();
        for (h, head) in kinds.sd.iter() {
            v.push(*h);
            if let Some(hd) = head {
                if local.binary_search(hd).is_ok() {
                    v.push(*hd);
                }
            }
        }
        v.sort();
        v.dedup();
        v
    };
    // Abos mit "nicht anbieten": SD-Blob und Head-Blob bleiben unangekündigt.
    let noann = crate::subs_run::not_offered();
    if !noann.is_empty() {
        let mut ex: std::collections::HashSet<[u8; 48]> = std::collections::HashSet::new();
        for n in &noann {
            if let Some(b) = from_hex::<48>(n) {
                ex.insert(b);
                let head = if via_index { crate::blobindex::sd_head(&b) } else { kinds.sd.get(&b).copied().flatten() };
                if let Some(hd) = head {
                    ex.insert(hd);
                }
            }
        }
        all.retain(|h| !ex.contains(h));
    }
    // Hashes verbundener Seeder mit dem Zeitpunkt, an dem sie zum ersten Mal gemeldet wurden.
    // Sie kommen bei der Ankündigung zuerst dran (neueste zuerst): der alte Daemon sucht sie
    // gleich nach der Meldung, ein Stau aus tausenden Alt-Hashes darf sie nicht aufhalten.
    #[allow(unused_mut)]
    let mut prio: HashMap<[u8; 48], Instant> = HashMap::new();
    {
        static SEEN: std::sync::OnceLock<std::sync::Mutex<HashMap<[u8; 48], Instant>>> = std::sync::OnceLock::new();
        let mut seen = SEEN.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
        let now0 = Instant::now();
        // Blobs, die verbundene iroh-Seeder haben: solange sie verbunden sind, ankündigen.
        // Alte Clients suchen nur nach dem SD-Blob: diese zuerst, Head-Blobs danach (zählen eine Stunde älter).
        let (sds, rest) = crate::bridge_iroh::announceable();
        let later = now0.checked_sub(Duration::from_secs(3600)).unwrap_or(now0);
        for (list, first) in [(sds, now0), (rest, later)] {
            for b in list {
                all.push(b);
                let t = *seen.entry(b).or_insert(first);
                prio.insert(b, t);
            }
        }
        seen.retain(|h, _| prio.contains_key(h));
        all.sort();
        all.dedup();
    }
    let before = last.len();
    last.retain(|h, _| all.binary_search(h).is_ok()); // nicht mehr gewünschte Blobs vergessen
    ANN_FORGOT.fetch_add((before - last.len()) as u64, std::sync::atomic::Ordering::Relaxed);
    let now = Instant::now();
    if BULK_TEST.load(std::sync::atomic::Ordering::Relaxed) && node.routing_len() > 0 && !all.is_empty() {
        BULK_TEST.store(false, std::sync::atomic::Ordering::Relaxed);
        bulk_test_run(node, &all, last, bulk);
        return true;
    }
    let mut due: Vec<([u8; 48], Option<Instant>)> = all
        .iter()
        .filter_map(|h| match last.get(h) {
            None => Some((*h, None)),
            Some(t) if now.duration_since(*t) >= reannounce => Some((*h, Some(*t))),
            _ => None,
        })
        .collect();
    // Ohne Kontakt zum Netz nichts versuchen: sonst gälte alles als „fehlgeschlagen“ und käme erst viel später wieder dran.
    // Die Liste vom letzten Lauf genügt dafür nicht, beim Hochfahren ist das WLAN oft noch nicht da
    if due.is_empty() || node.routing_len() == 0 {
        return false;
    }
    // Die Liste ist nach Hash sortiert, benachbarte Hashes landen bei denselben Nodes: vorher mischen, damit sich die Last
    // verteilt (die Sortierung darunter lässt Gleichrangige in dieser Reihenfolge).
    {
        use rand::seq::SliceRandom;
        due.shuffle(&mut rand::rng());
    }
    // Neue Seeder-Hashes zuerst (neueste Meldung vorn), dann übrige neue, dann die ältesten.
    due.sort_by(|(ha, ta), (hb, tb)| {
        let pa = if ta.is_none() { prio.get(ha) } else { None };
        let pb = if tb.is_none() { prio.get(hb) } else { None };
        match (pa, pb) {
            (Some(a), Some(b)) => b.cmp(a),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => ta.cmp(tb), // None (neu) zuerst, dann älteste
        }
    });
    // Viele auf einmal: gesammelt ankündigen
    let mut collected: Option<Vec<([u8; 48], bool, bool)>> = None;
    if bulk.usable(due.len()) {
        due.truncate(20_000);
        let keys: Vec<[u8; 48]> = due.iter().map(|d| d.0).collect();
        if let Some(r) = bulk.run(node, &keys) {
            let fresh: std::collections::HashSet<[u8; 48]> = due.iter().filter(|d| d.1.is_none()).map(|d| d.0).collect();
            collected = Some(r.into_iter().map(|(h, ok)| (h, fresh.contains(&h), ok)).collect());
        }
    }
    let done = match collected {
        Some(d) => d,
        None => announce_single(node, due, if all.len() > MANY_HASHES { 4096 } else { 0 }, parallel),
    };
    let (total, ok_n) = (done.len(), done.iter().filter(|d| d.2).count());
    let n_new = done.iter().filter(|d| d.1).count() as u64;
    ANN_NEW.fetch_add(n_new, std::sync::atomic::Ordering::Relaxed);
    ANN_AGAIN.fetch_add(total as u64 - n_new, std::sync::atomic::Ordering::Relaxed);
    let ts = Instant::now();
    // Fehlgeschlagene kommen nach einer Stunde wieder dran, nicht erst nach dem ganzen Intervall
    let retry = ts.checked_sub(reannounce.saturating_sub(Duration::from_secs(3600))).unwrap_or(ts);
    for (h, _, ok) in &done {
        last.insert(*h, if *ok { ts } else { retry });
    }
    let offen = all.iter().filter(|h| !last.contains_key(*h)).count();
    println!(
        "dht: {} von {} Blobs angekündigt ({} lokal, {} zur Ankündigung bestimmt, {} noch offen)",
        ok_n,
        total,
        local_n,
        all.len(),
        offen
    );
    crate::stats::announced(
        ok_n as u64,
        total as u64,
        all.len() as u64,
        offen as u64,
    );
    offen > 0
}

/// Testlauf der Sammel-Ankündigung: alle Hashes, danach suchen eine zweite, fremde DHT-Identität zehn davon.
fn bulk_test_run(node: &DhtNode, all: &[[u8; 48]], last: &mut HashMap<[u8; 48], Instant>, bulk: &mut Bulk) {
    use rand::seq::SliceRandom;
    println!("dht: Sammeltest beginnt mit {} Einträgen", all.len());
    let mut keys = all.to_vec();
    keys.shuffle(&mut rand::rng());
    bulk.map = None;
    let Some(done) = bulk.run(node, &keys) else {
        println!("dht: Sammeltest nicht bestanden, es bleibt beim einzelnen Ankündigen");
        return;
    };
    let ts = Instant::now();
    let good: Vec<[u8; 48]> = done.iter().filter(|d| d.1).map(|d| d.0).collect();
    for h in &good {
        last.insert(*h, ts);
    }
    let seen: Vec<(usize, usize)> = good.iter().take(10).filter_map(|h| outside_probe(node, *h)).map(|p| (p.seen, p.asked)).collect();
    println!(
        "dht: Sammeltest: {} von {} bestätigt, von außen sichtbar {} von {} geprüften, eingetragen bei {} von {} befragten Nodes",
        good.len(),
        done.len(),
        seen.iter().filter(|s| s.0 > 0).count(),
        seen.len(),
        seen.iter().map(|s| s.0).sum::<usize>(),
        seen.iter().map(|s| s.1).sum::<usize>()
    );
}

/// Einzeln ankündigen: für jeden Hash die nächsten Nodes suchen und dort eintragen. Zurück: Hash, war neu, geklappt.
/// Bei sehr vielen Hashes kostet jede Runde Rechenzeit (Liste bilden und sortieren): dann (`many` > 0) länger an einer Liste
/// arbeiten, aber höchstens eine Minute, damit neu gemeldete Videos bald vorn stehen.
fn announce_single(node: &DhtNode, mut due: Vec<([u8; 48], Option<Instant>)>, many: usize, parallel: usize) -> Vec<([u8; 48], bool, bool)> {
    let min_n = parallel * 4;
    due.truncate(min_n.max(many));
    let round = Instant::now();
    let done = std::sync::Mutex::new(Vec::<([u8; 48], bool, bool)>::new()); // Hash, war neu, geklappt
    let planned = due.len();
    let mut q0 = due;
    q0.reverse(); // pop() holt vom Ende: so kommen neue Blobs zuerst dran
    let queue = std::sync::Mutex::new(q0);
    std::thread::scope(|s| {
        for _ in 0..parallel.min(planned) {
            s.spawn(|| loop {
                let next = queue.lock().ok().and_then(|mut q| {
                    if planned - q.len() >= min_n && round.elapsed() > Duration::from_secs(60) {
                        return None;
                    }
                    q.pop()
                });
                let Some((h, t)) = next else { break };
                let ok = node.announce(h) > 0;
                if let Ok(mut d) = done.lock() {
                    d.push((h, t.is_none(), ok));
                }
            });
        }
    });
    done.into_inner().unwrap_or_else(|e| e.into_inner())
}

/// Gerade entsteht eine neue Liste aller Nodes.
static LIST_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Weder Kontakte noch eine brauchbare Liste: Suchen und Eintragen haben keinen Sinn.
fn offline(node: &DhtNode) -> bool {
    node.routing_len() == 0 && !node.listed()
}

/// Liste aller Nodes vom letzten Lauf übernehmen. `true`, wenn sie für die direkte Suche reicht.
fn load_list(node: &DhtNode) -> bool {
    let p = Path::new(LIST_FILE);
    let age = std::fs::metadata(p).and_then(|m| m.modified()).ok().map(|t| t.elapsed().unwrap_or_default());
    match age.filter(|_| std::fs::read_to_string(p).is_ok_and(|t| t.starts_with(MARK))) {
        Some(a) if a < Duration::from_secs(14 * 86_400) => node.set_directory(lbry_dht::bootstrap::load_contacts(p), a),
        _ => return false,
    }
    node.listed()
}

/// Adressen der DHT-Nodes, die zuletzt geantwortet haben.
pub fn living() -> Vec<Ipv4Addr> {
    NODE.get().map(|n| n.directory().iter().map(|c| *c.addr.ip()).collect()).unwrap_or_default()
}

fn save_list(node: &DhtNode) {
    if let Err(e) = lbry_dht::bootstrap::save_contacts(Path::new(LIST_FILE), MARK, &node.directory()) {
        log::warn!("DHT: Liste der Nodes nicht gespeichert: {e}");
    }
}

/// Erneuert die Liste aller Nodes im Hintergrund, wenn sie fehlt oder alt ist. Das kostet rund ein halbes MB, deshalb nur bei
/// Bedarf: beim Start, beim Suchen und beim Ankündigen, alle 6 Stunden, auf dem Handy höchstens einmal am Tag.
fn keep_list(node: &'static DhtNode) {
    static FAILED: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);
    let max = Duration::from_secs(if crate::limits::phone() { 86_400 } else { 6 * 3600 });
    if node.directory_age().is_some_and(|a| a < max) || node.routing_len() == 0 {
        return;
    }
    if FAILED.lock().unwrap_or_else(|e| e.into_inner()).is_some_and(|t| t.elapsed() < Duration::from_secs(1800)) || LIST_BUSY.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    crate::thr::spawn(move || {
        let t = Instant::now();
        let map = node.net_map(None);
        match &map {
            Some(m) => {
                save_list(node);
                println!("dht: Liste aller Nodes: {} in {:.0} s, {} Adressen ohne Antwort", m.len(), t.elapsed().as_secs_f64(), m.dead());
            }
            None => println!("dht: Liste aller Nodes nicht möglich, es bleibt bei der gewöhnlichen Suche"),
        }
        *FAILED.lock().unwrap_or_else(|e| e.into_inner()) = map.is_none().then(Instant::now);
        LIST_BUSY.store(false, std::sync::atomic::Ordering::SeqCst);
    });
}

/// Ermittelt die eigene IPv4 ohne Konfiguration: ein UDP-Socket "verbindet" sich mit einer
/// öffentlichen Adresse (es wird nichts gesendet), das Betriebssystem wählt die Quell-IP.
/// Bei einem VPS ist das die öffentliche IP; private Adressen (NAT) gelten als unbekannt.
fn detect_public_ip() -> Option<std::net::Ipv4Addr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("8.8.8.8:80").ok()?;
    match s.local_addr().ok()?.ip() {
        std::net::IpAddr::V4(ip)
            if !(ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified()
                || (ip.octets()[0] == 100 && (64..128).contains(&ip.octets()[1]))) =>
        {
            Some(ip)
        }
        _ => None,
    }
}

/// Zweite, kurzlebige DHT-Identität (zufällige Node-ID, freier UDP-Port) für den Blick "von außen".
fn outside_probe(node: &DhtNode, h: [u8; 48]) -> Option<lbry_dht::node::Probe> {
    let mut cfg = Config::new(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0));
    if std::env::var("LBRY_DHT_INTS").as_deref() == Ok("1") {
        cfg.key_style = KeyStyle::Int;
    }
    if let Some(ms) = env_u16("LBRY_DHT_TIMEOUT_MS") {
        cfg.rpc_timeout = Duration::from_millis(ms as u64);
    }
    let probe = DhtNode::start(cfg).ok()?;
    let look = || probe.announce_probe(h, &node.node_id(), own_public_ip());
    if node.listed() {
        probe.set_directory(node.directory(), Duration::ZERO);
        let p = look();
        if p.asked > 0 {
            return Some(p);
        }
    }
    let mut seeds = seeds_or_default();
    if let Ok(p) = std::env::var("LBRY_DHT_PING") {
        seeds.extend(parse_seeds(&p));
    }
    if probe.bootstrap(&seeds) == 0 {
        return None;
    }
    Some(look())
}

/// Merkt, wenn unsere Internet-Adresse eine andere geworden ist (zu Hause oft jede Nacht), ohne irgendwo danach zu fragen: Das
/// Token, das ein Node für Einträge ausgibt, gilt nur für die IP des Fragenden. Im lbry-sdk bleibt es gleich, bis der andere Node
/// neu startet. Ist es bei fast allen zugleich ein anderes, sind wir umgezogen.
#[derive(Default)]
struct Witnesses {
    seen: HashMap<SocketAddrV4, Witness>,
    at: Option<Instant>,
    /// Pause bis zur nächsten Runde.
    rest: Duration,
}

#[derive(Debug, PartialEq)]
struct Witness {
    token: Vec<u8>,
    /// Seit wann es dasselbe ist. `None`: lange genug, der Node zählt.
    since: Option<Instant>,
    /// Runden in Folge ohne Antwort.
    missed: u8,
}

impl Witnesses {
    const EVERY: Duration = Duration::from_secs(120);
    /// LBRY Oxide erneuert sein Token alle fünf Minuten. Wer es länger behält, taugt als Zeuge.
    const PROOF: Duration = Duration::from_secs(360);
    const WANT: usize = 10;

    fn due(&self) -> bool {
        self.at.map_or(true, |t| t.elapsed() > self.rest)
    }

    fn moved(&mut self, node: &DhtNode) -> bool {
        use rand::seq::SliceRandom;
        let mut asked: Vec<SocketAddrV4> = self.seen.keys().copied().collect();
        let mut more: Vec<SocketAddrV4> = node.directory().iter().map(|c| c.addr).filter(|a| !self.seen.contains_key(a)).collect();
        more.shuffle(&mut rand::rng());
        asked.extend(more.into_iter().take(Self::WANT.saturating_sub(asked.len())));
        if asked.is_empty() {
            return false; // die Liste der Nodes entsteht gerade erst
        }
        let now = Instant::now();
        self.at = Some(now);
        let moved = self.judge(node.tokens(&asked), now);
        self.pause(moved);
        moved
    }

    /// Manche Anbieter wechseln die Adresse ständig. Dann wird nicht jedes Mal gleich wieder alles neu eingetragen.
    fn pause(&mut self, moved: bool) {
        self.rest = if moved {
            (self.rest * 2).clamp(Duration::from_secs(600), Duration::from_secs(21_600))
        } else {
            (self.rest * 3 / 4).max(Self::EVERY)
        };
    }

    /// Wertet die Antworten einer Runde aus.
    fn judge(&mut self, got: Vec<(SocketAddrV4, Vec<u8>)>, now: Instant) -> bool {
        if got.is_empty() {
            return false; // gerade kein Netz
        }
        let mut got: HashMap<SocketAddrV4, Vec<u8>> = got.into_iter().collect();
        let (mut same, mut other) = (0, Vec::new());
        self.seen.retain(|a, w| match got.remove(a) {
            Some(t) if t == w.token => {
                same += 1;
                w.missed = 0;
                w.since = w.since.filter(|s| now.duration_since(*s) < Self::PROOF);
                true
            }
            Some(t) if w.since.is_none() => {
                other.push(*a);
                *w = Witness { token: t, since: None, missed: 0 };
                true
            }
            Some(_) => false,
            None => {
                w.missed += 1;
                w.missed < 3
            }
        });
        let moved = other.len() >= 3 && other.len() >= 4 * same;
        if moved {
            println!("dht: neue Internet-Adresse (bemerkt an {} Nodes), alles wird neu eingetragen", other.len());
        } else {
            // einzelne Nodes haben neu gestartet und müssen sich erst wieder bewähren
            for a in &other {
                self.seen.get_mut(a).unwrap().since = Some(now);
            }
        }
        self.seen.extend(got.into_iter().map(|(a, token)| (a, Witness { token, since: Some(now), missed: 0 })));
        moved
    }

    /// Zeilen für `dht_announced.txt`: So fällt auch ein Wechsel auf, während der Node aus war.
    fn lines(&self) -> String {
        let hex = |t: &[u8]| t.iter().map(|b| format!("{b:02x}")).collect::<String>();
        self.seen.iter().filter(|(_, w)| w.since.is_none()).map(|(a, w)| format!("# zeuge {a} {}\n", hex(&w.token))).collect()
    }

    fn read(text: &str) -> Witnesses {
        let bytes = |h: &str| (0..h.len() / 2).map(|i| u8::from_str_radix(h.get(2 * i..2 * i + 2)?, 16).ok()).collect::<Option<Vec<u8>>>();
        let line = |l: &str| {
            let (a, t) = l.strip_prefix("# zeuge ")?.split_once(' ')?;
            Some((a.parse().ok()?, Witness { token: bytes(t.trim())?, since: None, missed: 0 }))
        };
        Witnesses { seen: text.lines().filter_map(line).take(Self::WANT).collect(), ..Default::default() }
    }
}

/// Die letzten Blicke von außen: je Prüfung ein Video, bei wie vielen der befragten Nodes es stand.
#[derive(Default)]
struct Looks(std::collections::VecDeque<(usize, usize)>);

impl Looks {
    /// Eine Stunde.
    const KEEP: usize = 12;
    /// So viele Prüfungen in Folge ohne Treffer, bevor die Anzeige warnt. Eine einzelne sagt wenig: Von acht Nodes ist immer
    /// einmal einer weg, und danach wird das Video gleich neu eingetragen.
    const WARN: usize = 3;

    fn add(&mut self, hit: usize, asked: usize) {
        self.0.push_back((hit, asked));
        while self.0.len() > Self::KEEP {
            self.0.pop_front();
        }
    }

    /// Zustand und Text für die Oberfläche.
    fn verdict(&self) -> (&'static str, String) {
        let missed = self.0.iter().rev().take_while(|l| l.0 == 0).count();
        if missed >= Self::WARN {
            return ("fehlt", format!("Bei den letzten {missed} Prüfungen hat dich kein anderer Node gezeigt"));
        }
        if missed == self.0.len() {
            return ("prueft", "Noch zeigt dich kein anderer Node, in 5 Minuten schaut dein Node wieder nach".into());
        }
        let (hit, asked) = self.0.iter().fold((0, 0), |a, l| (a.0 + l.0, a.1 + l.1));
        let of8 = 8.0 * hit as f64 / asked.max(1) as f64;
        ("ok", format!("Im Schnitt zeigen dich {} von 8 Nodes", format!("{of8:.1}").replace('.', ",")))
    }
}

/// Das wievielte von `n` sortierten Videos in dieser Runde an die Reihe kommt. Nachbarn in der Liste liegen bei denselben Nodes,
/// der Goldene Schnitt springt gleichmäßig durch das ganze Netz.
fn spread(round: usize, n: usize) -> usize {
    ((round as f64 * 0.618_033_988_749_895).fract() * n as f64) as usize
}

/// Selbsttest: sucht ein eigenes Video im DHT, so wie ein Fremder es täte: mit einer kurzlebigen zweiten Identität (andere
/// Node-ID, anderer UDP-Port), denn das lbry-sdk verschweigt dem Fragenden den eigenen Eintrag. `round` wählt jedes Mal ein
/// anderes Video. Das Ergebnis geht an die UI (stats::reach_set).
fn reach_check(node: &DhtNode, round: usize, looks: &mut Looks) {
    let noann = crate::subs_run::not_offered();
    let mut sds: Vec<[u8; 48]> = local_blob_hashes()
        .into_iter()
        .filter(|h| matches!(classify(h), Some(_)))
        .filter(|h| !noann.contains(&lbry_dht::id::hex(h)))
        .collect();
    if sds.is_empty() {
        crate::stats::reach_set("keine_sd", "noch kein Stream (SD-Blob) vorhanden");
        return;
    }
    sds.sort();
    let h = sds[spread(round, sds.len())];
    let hex8: String = h[..4].iter().map(|b| format!("{b:02x}")).collect();
    let Some(o) = outside_probe(node, h).filter(|o| o.asked > 0) else {
        println!("dht: Erreichbarkeit {hex8}…: kein Node hat geantwortet, die Prüfung zählt nicht");
        return;
    };
    looks.add(o.seen, o.asked);
    match own_public_ip() {
        Some(ip) if o.seen == 0 && !o.other_ips.is_empty() => {
            let ips: Vec<String> = o.other_ips.iter().map(|i| i.to_string()).collect();
            crate::stats::reach_set("fehlt", &format!("wir stehen unter anderer IP {} (erkannt: {ip}); LBRY_PUBLIC_IP korrekt setzen", ips.join(",")));
        }
        _ => {
            let (state, text) = looks.verdict();
            crate::stats::reach_set(state, &text);
        }
    }
    if o.seen > 0 {
        println!("dht: Erreichbarkeit {hex8}…: von außen sichtbar bei {}/{} Knoten ({} Einträge gesehen)", o.seen, o.asked, o.total);
        return;
    }
    // Nirgends zu sehen: neu eintragen und noch einmal von außen nachsehen
    let rep = node.announce_verbose(h);
    let after = outside_probe(node, h).unwrap_or_default();
    println!(
        "dht: Erreichbarkeit {hex8}…: von außen nirgends sichtbar ({} Nodes gefragt, {} Einträge gesehen), neu eingetragen bei {} von {}{}, danach zu sehen bei {} von {}",
        o.asked,
        o.total,
        rep.stored,
        rep.closest,
        if rep.first_err.is_empty() { String::new() } else { format!(" (Fehler: {})", rep.first_err) },
        after.seen,
        after.asked
    );
}

/// Download-Orte für einen Blob als `ip:tcp-port`, passend für `peer_list`/`fetch_stream`, fertig kurz nach dem ersten Treffer.
/// Leer, solange die DHT-Node nicht läuft oder nichts gefunden wurde.
pub fn find_peers(blob_hash_hex: &str) -> Vec<String> {
    peers_of(blob_hash_hex, DhtNode::find_first)
}

/// Alle Einträge zu einem Schlüssel, möglichst mit einer einzigen Runde: Meistens steht dort nichts.
pub fn find_listed(key: [u8; 48]) -> Vec<lbry_dht::wire::CompactPeer> {
    let Some(node) = NODE.get() else { return Vec::new() };
    let v = node.find_listed(key).unwrap_or_else(|| node.find_all(key));
    keep_list(node);
    v
}

/// Wie viele Nodes diesen Blob anbieten. Wartet auf alle Antworten.
pub fn count_peers(blob_hash_hex: &str) -> usize {
    peers_of(blob_hash_hex, DhtNode::find_all).len()
}

/// Wie viele andere diesen Blob anbieten, jede Internet-Adresse einmal gezählt. Nicht dabei sind dieser Node selbst, andere Geräte
/// an demselben Anschluss und die Brücken, mit denen er verbunden ist: Unter ihrer Adresse steht auch, was er selbst abgibt.
/// `None`: Das LBRY-Netz hat nicht geantwortet.
pub fn count_others(blob_hash_hex: &str) -> Option<usize> {
    let (node, key) = (NODE.get()?, from_hex::<48>(blob_hash_hex.trim())?);
    let peers = node.find_sure(key);
    keep_list(node);
    let (me, mut own) = (node.node_id(), crate::bridge_iroh::link_ips());
    own.extend(own_ips());
    let mut ips: Vec<Ipv4Addr> = peers?.into_iter().filter(|p| p.node_id != me).map(|p| p.ip).collect();
    ips.extend(crate::mesh::homes(blob_hash_hex));
    ips.retain(|ip| !own.contains(ip));
    ips.sort_unstable();
    ips.dedup();
    Some(ips.len())
}

fn peers_of(hash: &str, find: impl Fn(&DhtNode, [u8; 48]) -> Vec<lbry_dht::wire::CompactPeer>) -> Vec<String> {
    let (Some(node), Some(key)) = (NODE.get(), from_hex::<48>(hash.trim())) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for p in find(node, key) {
        let s = format!("{}:{}", p.ip, p.tcp_port);
        if !out.contains(&s) {
            out.push(s);
        }
    }
    keep_list(node);
    out
}

/// Wartet, bis die DHT-Node gestartet und gebootstrapt ist (oder das Zeitlimit abläuft).
#[allow(dead_code)]
pub fn wait_ready(max: Duration) -> bool {
    if crate::anon::on() {
        return false; // kein DHT im Anonym-Modus: gar nicht erst warten
    }
    let t0 = std::time::Instant::now();
    // Auch ohne Wartezeit einmal nachsehen
    loop {
        if NODE.get().map(|n| n.listed() || n.routing_len() > 0).unwrap_or(false) {
            return true;
        }
        if t0.elapsed() >= max {
            return false;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Kennzahlen für die UI: (Kontakte in der Routing-Tabelle, ob die Node läuft).
#[allow(dead_code)]
pub fn stats() -> (usize, bool) {
    match NODE.get() {
        Some(n) => (n.routing_len(), true),
        None => (0, false),
    }
}

/// Anzahl lokaler Blobs und Gesamtgröße in Bytes.
#[allow(dead_code)]
pub fn local_usage() -> (usize, u64) {
    // Ab einer großen Blob-Zahl kommt die Antwort aus dem Blob-Index (kein Durchlauf über den Ordner)
    if let Some(u) = crate::blobindex::usage() {
        return u;
    }
    crate::network::Network::usage()
}

// ---- Netzgröße (geschätzt) ----

const NETSIZE_FILE: &str = "dht_netsize.tsv";
const NETSIZE_KEEP: usize = 96;
static NETSIZE: std::sync::Mutex<Vec<(u64, u32)>> = std::sync::Mutex::new(Vec::new());

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn netsize_load() {
    let mut v: Vec<(u64, u32)> = Vec::new();
    if let Ok(t) = std::fs::read_to_string(NETSIZE_FILE) {
        for l in t.lines() {
            let mut it = l.split('\t');
            if let (Some(a), Some(b)) = (it.next().and_then(|x| x.parse().ok()), it.next().and_then(|x| x.parse().ok())) {
                v.push((a, b));
            }
        }
    }
    let n = v.len();
    if n > NETSIZE_KEEP {
        v.drain(..n - NETSIZE_KEEP);
    }
    if let Ok(mut g) = NETSIZE.lock() {
        *g = v;
    }
}

fn netsize_loop(node: &'static DhtNode) {
    netsize_load();
    std::thread::sleep(Duration::from_secs(30));
    let mut first = true;
    // Eine einzelne Schätzung schwankt stark (z. B. 207 gegen 386). Angezeigt und gespeichert wird der
    // Mittelwert der Mitte (Median) der letzten 5 Messungen, damit oben und im Diagramm dieselbe Zahl steht.
    let mut recent: Vec<u32> = Vec::new();
    loop {
        if node.routing_len() > 0 {
            if let Some(n) = node.estimate_network(if first { 2 } else { 5 }) {
                let raw = n.round().clamp(0.0, 4e9) as u32;
                recent.push(raw);
                if recent.len() > 5 {
                    recent.remove(0);
                }
                let n = median(&recent);
                let text = {
                    let mut g = match NETSIZE.lock() {
                        Ok(g) => g,
                        Err(_) => return,
                    };
                    g.push((now_secs(), n));
                    let len = g.len();
                    if len > NETSIZE_KEEP {
                        g.drain(..len - NETSIZE_KEEP);
                    }
                    g.iter().map(|(t, n)| format!("{t}\t{n}\n")).collect::<String>()
                };
                let _ = std::fs::write(NETSIZE_FILE, text);
                crate::netlog::append(now_secs(), n);
            }
        }
        let had = NETSIZE.lock().map(|g| !g.is_empty()).unwrap_or(false);
        first = false;
        // ohne Wert bald nochmal versuchen, sonst alle 30 Minuten
        std::thread::sleep(Duration::from_secs(if had { 1800 } else { 60 }));
    }
}

fn median(v: &[u32]) -> u32 {
    let mut s = v.to_vec();
    s.sort_unstable();
    match s.len() {
        0 => 0,
        n if n % 2 == 1 => s[n / 2],
        n => ((s[n / 2 - 1] as u64 + s[n / 2] as u64) / 2) as u32,
    }
}

/// JSON-Felder für die Statusseite: letzte Schätzung (oder null) und Verlauf.
pub fn netsize_fields() -> String {
    let g = NETSIZE.lock().map(|g| g.clone()).unwrap_or_default();
    let now = g.last().map(|x| x.1.to_string()).unwrap_or_else(|| "null".to_string());
    let age = g.last().map(|x| now_secs().saturating_sub(x.0) as i64).unwrap_or(-1);
    let hist: Vec<String> = g.iter().map(|x| x.1.to_string()).collect();
    format!("\"netsize\":{now},\"netsize_age\":{age},\"netsize_hist\":[{}]", hist.join(","))
}

// ---- Netz-Ansicht (Ring) ----

/// Position auf dem Ring: die ersten 4 Byte der Id als Bruchteil 0..1.
fn ring_pos(id: &[u8]) -> f64 {
    if id.len() < 4 {
        return 0.0;
    }
    u32::from_be_bytes([id[0], id[1], id[2], id[3]]) as f64 / 4294967296.0
}

/// Ort einer Adresse für die Netz-Ansicht: auf 0,25 Grad (etwa 28 km) gerundet, Ergebnis gemerkt.
pub fn geo_of(ip: std::net::Ipv4Addr) -> Option<(f32, f32)> {
    static CACHE: std::sync::Mutex<Option<std::collections::HashMap<u32, Option<(f32, f32)>>>> = std::sync::Mutex::new(None);
    let k = u32::from(ip);
    if let Ok(g) = CACHE.lock() {
        if let Some(v) = g.as_ref().and_then(|m| m.get(&k)) {
            return *v;
        }
    }
    let v = crate::geoip::locate(ip, 0.25);
    if crate::geoip::ready() {
        if let Ok(mut g) = CACHE.lock() {
            let m = g.get_or_insert_with(Default::default);
            if m.len() > 4000 {
                m.clear();
            }
            m.insert(k, v);
        }
    }
    v
}

fn own_geo() -> Option<(f32, f32)> {
    static OWN: std::sync::OnceLock<Option<std::net::Ipv4Addr>> = std::sync::OnceLock::new();
    let ip = OWN.get_or_init(|| std::env::var("LBRY_PUBLIC_IP").ok().and_then(|v| v.trim().parse().ok()).or_else(detect_public_ip));
    geo_of((*ip)?)
}

/// JSON für die Netz-Ansicht: eigene Position, bekannte Kontakte, letzte Suchläufe, jeweils auf dem
/// ID-Kreis (`ring`) und, wenn die Ortsdatei da ist, auf der Erde (`geo`). Es gehen nur gerundete
/// Positionen hinaus, keine IP-Adressen und keine Ortsnamen.
pub fn ring_json() -> String {
    let Some(node) = NODE.get() else { return "{\"ok\":false,\"error\":\"DHT läuft nicht\"}".to_string() };
    let own = ring_pos(&node.node_id());
    let geo = crate::geoip::ready();
    let ll = |a: &SocketAddrV4| geo_of(*a.ip());
    let pt = |p: (f32, f32)| format!("[{:.2},{:.2}]", p.0, p.1);
    let contacts = node.contact_addrs();
    let nodes: Vec<String> = contacts.iter().map(|(i, _)| format!("{:.5}", ring_pos(i))).collect();
    let gnodes: Vec<String> = if geo { contacts.iter().filter_map(|(_, a)| ll(a)).map(pt).collect() } else { Vec::new() };
    let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    let traces: Vec<String> = node
        .recent_traces()
        .iter()
        .rev()
        .take(8)
        .map(|t| {
            let hops: Vec<String> = t.hops.iter().map(|(i, _, ok)| format!("[{:.5},{}]", ring_pos(i), if *ok { 1 } else { 0 })).collect();
            let ghops: Vec<String> = if geo {
                t.hops.iter().filter_map(|(_, a, ok)| ll(a).map(|p| format!("[{:.2},{:.2},{}]", p.0, p.1, if *ok { 1 } else { 0 }))).collect()
            } else {
                Vec::new()
            };
            let ago = now_ms.saturating_sub(t.at_ms);
            format!("{{\"ago_ms\":{ago},\"key\":{:.5},\"value\":{},\"hops\":[{}],\"ghops\":[{}]}}", ring_pos(&t.key), t.value, hops.join(","), ghops.join(","))
        })
        .collect();
    let me = if geo { own_geo().map(pt).unwrap_or_else(|| "null".to_string()) } else { "null".to_string() };
    // Datenverkehr der letzten 20 s (gerundete Orte, keine IPs): [Breite, Länge, 1 = eingehend / 0 = ausgehend, Alter in ms]
    let traffic: Vec<String> = if geo {
        let mut v: Vec<String> = node
            .recent_traffic(20_000)
            .iter()
            .rev()
            .filter_map(|(t, a, inc)| ll(a).map(|p| format!("[{:.2},{:.2},{},{}]", p.0, p.1, if *inc { 1 } else { 0 }, now_ms.saturating_sub(*t))))
            .take(80)
            .collect();
        v.reverse();
        v
    } else {
        Vec::new()
    };
    format!(
        "{{\"ok\":true,\"self\":{own:.5},\"nodes\":[{}],\"geo\":{geo},\"geo_state\":\"{}\",\"me\":{me},\"gnodes\":[{}],{},\"traces\":[{}],\"traffic\":[{}]}}",
        nodes.join(","),
        crate::geoip::state(),
        gnodes.join(","),
        netsize_fields(),
        traces.join(","),
        traffic.join(",")
    )
}

// ------------------------------------------------------------------ Test: nehmen fremde Nodes einen Reflector-Schlüssel an?
//
// Der Node kündigt einen festen Test-Schlüssel an (wie einen Blob-Hash). Danach fragt eine zweite, kurzlebige
// DHT-Identität nach 1, 5, 30, 60 und 120 Minuten, ob unsere IP bei den nächsten Nodes unter diesem Schlüssel
// steht. Es wird nicht neu angekündigt, so sieht man, wie lange fremde Nodes den Eintrag behalten.

const TEST_SECS: [u64; 5] = [60, 300, 1800, 3600, 7200];

#[derive(Clone, Default)]
struct DhtTest {
    running: bool,
    started: u64,
    ip: String,
    error: String,
    closest: usize,
    with_token: usize,
    no_token: usize,
    stored: usize,
    first_err: String,
    /// (Minuten nach der Ankündigung, Zeitpunkt, befragt, Treffer unter unserer IP, Einträge gesamt)
    checks: Vec<(u64, u64, usize, usize, usize)>,
}

static DHT_TEST: std::sync::Mutex<Option<DhtTest>> = std::sync::Mutex::new(None);

fn dt_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn dt_with<R>(f: impl FnOnce(&mut DhtTest) -> R) -> R {
    let mut g = DHT_TEST.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(DhtTest::default))
}

/// Treffpunkt im DHT: Unter einem festen Namen finden sich Brücken, Reflektoren, Feed-Nodes und der Zensus.
/// Prüfläufe (`LBRY_TEST_NET=1`) treffen sich woanders, damit sie nicht bei fremden Nodes anklopfen und dort in der Liste stehen.
pub fn meeting_key(name: &str) -> [u8; 48] {
    key_of(name, test_net())
}

/// Ebenso ein Schlüssel zu einem Namen und einem Hash.
pub fn meeting_key_of(name: &str, hash: &[u8; 48]) -> [u8; 48] {
    key_of_bytes(name, hash, test_net())
}

fn test_net() -> bool {
    static TEST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *TEST.get_or_init(|| std::env::var("LBRY_TEST_NET").as_deref() == Ok("1"))
}

fn key_of(name: &str, test: bool) -> [u8; 48] {
    key_of_bytes(name, b"", test)
}

pub fn key_of_bytes(name: &str, more: &[u8], test: bool) -> [u8; 48] {
    use sha2::{Digest, Sha384};
    let mut h = Sha384::new_with_prefix(if test { "test:" } else { "" });
    h.update(name);
    h.update(more);
    h.finalize().into()
}

pub fn reflector_test_key() -> [u8; 48] {
    meeting_key("lbry-node-reflector-test-v1")
}

/// Startet den Test im Hintergrund. `false`, wenn schon einer läuft.
pub fn reflector_test_start() -> Result<bool, String> {
    entry_allowed()?;
    let node = NODE.get().ok_or("DHT läuft nicht")?;
    let ip = own_public_ip().ok_or("Öffentliche IP nicht erkennbar (hinter NAT?). Mit LBRY_PUBLIC_IP setzen.")?;
    if dt_with(|t| std::mem::replace(&mut t.running, true)) {
        return Ok(false);
    }
    dt_with(|t| *t = DhtTest { running: true, started: dt_now(), ip: ip.to_string(), ..Default::default() });
    crate::thr::spawn(move || {
        let key = reflector_test_key();
        let rep = node.announce_verbose(key);
        dt_with(|t| {
            t.closest = rep.closest;
            t.with_token = rep.with_token;
            t.no_token = rep.no_token;
            t.stored = rep.stored;
            t.first_err = rep.first_err.clone();
        });
        if rep.stored == 0 {
            dt_with(|t| {
                t.error = "Kein Node hat den Schlüssel gespeichert".to_string();
                t.running = false;
            });
            return;
        }
        let t0 = Instant::now();
        for secs in TEST_SECS {
            let wait = Duration::from_secs(secs).saturating_sub(t0.elapsed());
            std::thread::sleep(wait);
            match outside_probe(node, key) {
                Some(p) => dt_with(|t| t.checks.push((secs / 60, dt_now(), p.asked, p.seen, p.total))),
                None => dt_with(|t| t.checks.push((secs / 60, dt_now(), 0, 0, 0))),
            }
        }
        dt_with(|t| t.running = false);
    });
    Ok(true)
}

pub fn reflector_test_json() -> String {
    let t = dt_with(|t| t.clone());
    if t.started == 0 {
        return "{\"ok\":true,\"state\":\"idle\"}".to_string();
    }
    let checks: Vec<String> = t
        .checks
        .iter()
        .map(|(m, at, asked, hits, total)| format!("{{\"min\":{m},\"at\":{at},\"asked\":{asked},\"hits\":{hits},\"total\":{total}}}"))
        .collect();
    let verdict = if !t.error.is_empty() {
        "Fremde Nodes nehmen den Schlüssel nicht an. Die DHT eignet sich dann nicht."
    } else if let Some(last) = t.checks.last() {
        let any_before = t.checks.iter().any(|c| c.3 > 0);
        if last.3 > 0 && !t.running {
            "Funktioniert: Fremde Nodes haben den Eintrag auch nach 2 Stunden noch."
        } else if last.3 > 0 {
            "Bisher gut: Der Eintrag wird noch gefunden. Die Messung läuft weiter."
        } else if any_before {
            "Der Eintrag wird gefunden, verschwindet aber nach einiger Zeit. Dann muss regelmäßig neu angekündigt werden."
        } else if t.running {
            "Bisher nicht gefunden. Die Messung läuft weiter."
        } else {
            "Der Eintrag wird nicht gefunden. Die DHT eignet sich dann nicht."
        }
    } else {
        "Angekündigt, die erste Prüfung kommt nach einer Minute."
    };
    format!(
        "{{\"ok\":true,\"state\":{},\"started\":{},\"ip\":{},\"error\":{},\"closest\":{},\"with_token\":{},\"no_token\":{},\"stored\":{},\"first_err\":{},\"verdict\":{},\"checks\":[{}]}}",
        crate::stats::json_str(if t.running { "running" } else { "done" }),
        t.started,
        crate::stats::json_str(&t.ip),
        crate::stats::json_str(&t.error),
        t.closest,
        t.with_token,
        t.no_token,
        t.stored,
        crate::stats::json_str(&t.first_err),
        crate::stats::json_str(verdict),
        checks.join(",")
    )
}

// ------------------------------------------------------------------ Reflector-Verzeichnis über die DHT
//
// Ein Node mit eingeschaltetem Reflector kündigt diesen Schlüssel an; andere Reflector-Betreiber suchen ihn
// regelmäßig und prüfen die gefundenen Adressen (siehe `reflectors.rs`). Die DHT speichert nur IP und Blob-Port,
// als Reflector-Port gilt deshalb immer 5566.

pub fn reflector_key() -> [u8; 48] {
    meeting_key("lbry-node-reflector-v1")
}

/// Eigene öffentliche IPv4 (LBRY_PUBLIC_IP oder erkannt).
pub fn own_public_ip() -> Option<Ipv4Addr> {
    std::env::var("LBRY_PUBLIC_IP").ok().and_then(|v| v.trim().parse::<Ipv4Addr>().ok()).or_else(detect_public_ip)
}

/// Die eigenen Internet-Adressen, soweit bekannt: von der Netzkarte, von einer Brücke und vom Router.
pub fn own_ips() -> Vec<Ipv4Addr> {
    let mut v: Vec<Ipv4Addr> = own_public_ip().into_iter().collect();
    v.extend(crate::bridge_iroh::own_ip().parse::<Ipv4Addr>());
    v.extend(crate::portmap::ext_ip());
    v
}

/// Kündigt den Reflector-Schlüssel an. Gibt die Zahl der Nodes zurück, die ihn gespeichert haben.
pub fn reflector_announce() -> Result<usize, String> {
    entry_allowed()?;
    let node = NODE.get().ok_or("DHT läuft nicht")?;
    if offline(node) {
        return Err("DHT hat noch keine Kontakte".into());
    }
    Ok(node.announce_verbose(reflector_key()).stored)
}

/// Alle IPs, die bei den nächsten Nodes unter dem Schlüssel stehen.
fn find_ips(key: [u8; 48]) -> Vec<Ipv4Addr> {
    let Some(node) = NODE.get() else { return Vec::new() };
    if offline(node) {
        return Vec::new();
    }
    keep_list(node);
    if let Some(p) = node.find_listed(key) {
        let mut ips: Vec<Ipv4Addr> = p.iter().map(|p| p.ip).collect();
        ips.sort();
        ips.dedup();
        return ips;
    }
    let l = node.iterative_find(key, true);
    let mut ips: Vec<Ipv4Addr> = l.peers.iter().map(|p| p.ip).collect();
    for c in l.closest.iter().take(10) {
        let Ok(first) = node.find_value(c.addr, key, None) else { continue };
        ips.extend(first.peers.iter().map(|p| p.ip));
        let pages = first.pages.unwrap_or(0).clamp(0, 8) as u32;
        for pg in 1..pages {
            if let Ok(more) = node.find_value(c.addr, key, Some(pg)) {
                ips.extend(more.peers.iter().map(|p| p.ip));
            }
        }
    }
    ips.sort();
    ips.dedup();
    ips
}

/// Sucht Reflector-Betreiber.
pub fn reflector_find() -> Vec<Ipv4Addr> {
    find_ips(reflector_key())
}

// ------------------------------------------------------------------ Brücken-Verzeichnis über die DHT
// Eine Brücke (Verzeichnis oder Onramp) kündigt diesen Schlüssel an. Die DHT speichert nur die IP;
// die iroh-ID holt der Suchende über den Hello-Port (siehe bridge_iroh.rs).

#[allow(dead_code)]
pub fn bridge_key() -> [u8; 48] {
    meeting_key("lbry-node-bridge-v1")
}

#[allow(dead_code)]
pub fn bridge_announce() -> Result<usize, String> {
    entry_allowed()?;
    let node = NODE.get().ok_or("DHT läuft nicht")?;
    if offline(node) {
        return Err("DHT hat noch keine Kontakte".into());
    }
    Ok(node.announce_verbose(bridge_key()).stored)
}

#[allow(dead_code)]
pub fn bridge_find() -> Vec<Ipv4Addr> {
    find_ips(bridge_key())
}

// ------------------------------------------------------------------ Zensus der Nodes (siehe census.rs und docs/TECHNICAL.md, Abschnitt 9)
// Schlüssel je Halbtag und Stunde (UTC). Die DHT speichert Kennung, IP und Blob-Port; die Zahlen holt der Suchende beim Node selbst.

/// Kennung dieses Nodes im DHT.
pub fn own_id() -> Option<[u8; 48]> {
    NODE.get().map(|n| n.node_id())
}

/// Unter einer anderen Kennung und mit einem anderen Port eintragen. Geht nur mit der Liste aller Nodes, sonst gibt es 0 zurück.
pub fn announce_as(key: [u8; 48], id: [u8; 48], port: u16) -> usize {
    let Some(node) = NODE.get().filter(|_| entry_allowed().is_ok()) else { return 0 };
    let Some(mut map) = node.net_map_listed() else { return 0 };
    node.announce_bulk_as(&mut map, &[key], Duration::from_secs(20), id, port).first().map_or(0, |b| b.stored)
}

/// Unter einem festen Schlüssel eintragen (IP und Blob-Port), für Zensus und Feed-Einstieg (feed_meet.rs).
pub fn announce_key(key: [u8; 48]) -> Result<usize, String> {
    entry_allowed()?;
    let node = NODE.get().ok_or("DHT läuft nicht")?;
    if offline(node) {
        return Err("DHT hat noch keine Kontakte".into());
    }
    Ok(node.announce_verbose(key).stored)
}

/// Darf dieser Node im DHT stehen (Sichtbarkeit an, kein Zuschauer-Modus, Node an)?
pub fn visible() -> bool {
    announce_enabled() && crate::settings::node_on()
}

/// Alle Einträge unter einem Schlüssel des Zensus. `None`: Das LBRY-Netz hat nicht geantwortet.
pub fn census_find(key: [u8; 48]) -> Option<Vec<lbry_dht::wire::CompactPeer>> {
    let node = NODE.get().filter(|n| !offline(n))?;
    keep_list(node);
    let mut out = node.find_sure(key)?;
    out.retain(|p| p.tcp_port != 0 && !p.ip.is_private() && !p.ip.is_loopback());
    Some(out)
}

/// Alle (IP, Port) unter einem Schlüssel, ungefiltert.
pub fn find_addrs(key: [u8; 48]) -> Vec<(Ipv4Addr, u16)> {
    let Some(node) = NODE.get() else { return Vec::new() };
    if offline(node) {
        return Vec::new();
    }
    keep_list(node);
    if let Some(p) = node.find_listed(key) {
        let mut out: Vec<(Ipv4Addr, u16)> = p.iter().map(|p| (p.ip, p.tcp_port)).collect();
        out.sort();
        out.dedup();
        return out;
    }
    let l = node.iterative_find(key, true);
    let mut out: Vec<(Ipv4Addr, u16)> = l.peers.iter().map(|p| (p.ip, p.tcp_port)).collect();
    for c in l.closest.iter().take(10) {
        let Ok(first) = node.find_value(c.addr, key, None) else { continue };
        out.extend(first.peers.iter().map(|p| (p.ip, p.tcp_port)));
        let pages = first.pages.unwrap_or(0).clamp(0, 8) as u32;
        for pg in 1..pages {
            if let Ok(more) = node.find_value(c.addr, key, Some(pg)) {
                out.extend(more.peers.iter().map(|p| (p.ip, p.tcp_port)));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

// ------------------------------------------------------------------ iroh-Adressen über die DHT
// Eine iroh-Node kündigt unter einem aus ihrer Endpoint-ID abgeleiteten Schlüssel ihren iroh-UDP-Port an.
// Die DHT speichert dazu die IP, von der die Ankündigung kam. Wer die ID kennt, berechnet denselben Schlüssel
// und bekommt IP:Port. Der Eintrag ist nicht signiert; iroh prüft die ID beim Verbindungsaufbau (TLS),
// ein falscher Eintrag führt also nur zu einer gescheiterten Verbindung.

pub fn iroh_key(endpoint_id: &[u8; 32]) -> [u8; 48] {
    use sha2::{Digest, Sha384};
    let mut h = Sha384::new();
    h.update(b"lbry-node-iroh-v1");
    h.update(endpoint_id);
    let mut k = [0u8; 48];
    k.copy_from_slice(&h.finalize());
    k
}

/// Kündigt die eigene iroh-Adresse (UDP-Port) an. Gibt die Zahl der Nodes zurück, die sie gespeichert haben.
pub fn iroh_announce(endpoint_id: &[u8; 32], udp_port: u16) -> Result<usize, String> {
    entry_allowed()?;
    let node = NODE.get().ok_or("DHT läuft nicht")?;
    if offline(node) {
        return Err("DHT hat noch keine Kontakte".into());
    }
    Ok(node.announce_port_verbose(iroh_key(endpoint_id), udp_port).stored)
}

/// Öffentliche IPv4-Adressen mit UDP-Port, unter denen die iroh-Node mit dieser ID angekündigt ist.
pub fn iroh_find(endpoint_id: &[u8; 32]) -> Vec<(Ipv4Addr, u16)> {
    let mut v = find_addrs(iroh_key(endpoint_id));
    v.retain(|(ip, p)| iroh_addr_ok(*ip, *p));
    v
}

/// Brauchbare Ziele: Port gesetzt, keine private, Loopback-, Link-lokale oder Multicast-Adresse.
pub fn iroh_addr_ok(ip: Ipv4Addr, port: u16) -> bool {
    port != 0 && !ip.is_private() && !ip.is_loopback() && !ip.is_link_local() && !ip.is_multicast() && !ip.is_unspecified() && !ip.is_broadcast()
}

#[cfg(test)]
mod iroh_tests {
    use super::*;

    /// Diese Schlüssel dürfen sich nie ändern, sonst finden sich alte und neue Nodes nicht mehr.
    #[test]
    fn treffpunkte_bleiben_wo_sie_sind() {
        let hex = |k: [u8; 48]| crate::claim::to_hex(&k)[..24].to_string();
        assert_eq!(hex(key_of("lbry-node-bridge-v1", false)), "930031ca7511480f9dff31ff");
        assert_eq!(hex(key_of("lbry-node-reflector-v1", false)), "3c0dd7485d2c6c444ca40591");
        assert_eq!(hex(key_of("lbry-feed-nodes-v1", false)), "52fbf2556e68108c060963ab");
        assert_eq!(hex(key_of("lbry-node-census-v1:2026-12-04T12", false)), "243f3c9adcb6f060acec9187");
        // Ohne LBRY_TEST_NET gelten die echten, Prüfläufe treffen sich woanders
        assert_eq!(bridge_key(), key_of("lbry-node-bridge-v1", false));
        assert_ne!(key_of("lbry-node-bridge-v1", true), bridge_key());
    }

    #[test]
    fn iroh_schluessel_ist_stabil_und_je_id_verschieden() {
        let a = [1u8; 32];
        let b = [2u8; 32];
        assert_eq!(iroh_key(&a), iroh_key(&a));
        assert_ne!(iroh_key(&a), iroh_key(&b));
        assert_ne!(iroh_key(&a), bridge_key());
        assert_ne!(iroh_key(&a), reflector_key());
    }

    #[test]
    fn iroh_adressen_filter() {
        assert!(iroh_addr_ok(Ipv4Addr::new(8, 8, 8, 8), 7843));
        assert!(!iroh_addr_ok(Ipv4Addr::new(8, 8, 8, 8), 0));
        assert!(!iroh_addr_ok(Ipv4Addr::new(192, 168, 1, 5), 7843));
        assert!(!iroh_addr_ok(Ipv4Addr::LOCALHOST, 7843));
        assert!(!iroh_addr_ok(Ipv4Addr::new(169, 254, 1, 1), 7843));
    }
}

/// Läuft hier ein sichtbarer Reflector? Nur dann wird angekündigt und automatisch übernommen.
pub fn reflector_operator() -> bool {
    crate::config::NodeConfig::load("node_config.json").map(|c| c.reflector_gb > 0 && c.visible).unwrap_or(false)
}

#[cfg(test)]
mod reach_tests {
    use super::*;

    #[test]
    fn anzeige_warnt_erst_nach_mehreren_blicken() {
        let mut l = Looks::default();
        l.add(0, 8);
        assert_eq!(l.verdict().0, "prueft", "ein einzelner Blick sagt noch nichts");
        l.add(5, 8);
        l.add(7, 8);
        assert_eq!(l.verdict(), ("ok", "Im Schnitt zeigen dich 4,0 von 8 Nodes".into()));
        l.add(0, 8);
        l.add(0, 7);
        assert_eq!(l.verdict().0, "ok");
        l.add(0, 8);
        assert_eq!(l.verdict(), ("fehlt", "Bei den letzten 3 Prüfungen hat dich kein anderer Node gezeigt".into()));
        l.add(6, 6);
        assert_eq!(l.verdict().0, "ok");
        (0..20).for_each(|_| l.add(8, 8));
        assert_eq!((l.0.len(), l.verdict().1.as_str()), (12, "Im Schnitt zeigen dich 8,0 von 8 Nodes"), "es zählt die letzte Stunde");
    }

    #[test]
    fn neue_adresse_faellt_an_den_token_auf() {
        let a = |i: u8| SocketAddrV4::new(Ipv4Addr::new(9, 9, 9, i), 4444);
        // Antworten der Nodes `who`, wenn wir unter der Adresse `ip` fragen
        let round = |ip: u8, who: std::ops::RangeInclusive<u8>| who.map(|i| (a(i), vec![i, ip])).collect::<Vec<_>>();
        let t0 = Instant::now();
        let at = |min: u64| t0 + Duration::from_secs(60 * min);
        let learned = || {
            let mut w = Witnesses::default();
            (0..4).for_each(|r| assert!(!w.judge(round(1, 1..=10), at(2 * r)), "die ersten Runden lernen nur"));
            w
        };
        let proven = |w: &Witnesses| w.seen.values().filter(|x| x.since.is_none()).count();
        let mut w = learned();
        assert_eq!(proven(&w), 10);
        assert!(!w.judge(Vec::new(), at(8)), "ohne Netz antwortet niemand, das ist kein Umzug");
        assert!(!w.judge([round(7, 1..=2), round(1, 3..=9)].concat(), at(10)), "zwei Nodes haben neu gestartet");
        assert_eq!((w.seen.len(), proven(&w)), (10, 8));
        (6..8).for_each(|r| assert!(!w.judge([round(7, 1..=2), round(1, 3..=9)].concat(), at(2 * r))));
        assert!(w.seen.len() == 9 && !w.seen.contains_key(&a(10)), "wer dreimal schweigt, macht Platz");
        // Neustart mit neuer Adresse: Die Zeugen stehen in der Datei
        let w = learned();
        let mut again = Witnesses::read(&format!("{MARK}\n{}00ff 123\n", w.lines()));
        assert_eq!(again.seen, w.seen);
        assert!(again.judge(round(2, 1..=10), at(0)));
        // und im Betrieb, auch wenn einer noch das alte nennt und andere schweigen
        let mut w = learned();
        assert!(w.judge([round(1, 1..=1), round(2, 2..=7)].concat(), at(8)));
        assert!(!w.judge(round(2, 1..=10), at(10)), "danach ist wieder Ruhe");
        assert!(w.judge(round(3, 1..=10), at(12)), "der nächste Wechsel fällt genauso auf");
        // LBRY Oxide wechselt sein Token alle fünf Minuten, daran ist nichts abzulesen
        let mut w = Witnesses::default();
        assert!((0..60).all(|r| !w.judge(round((r * 2 / 5) as u8, 1..=10), at(2 * r))));
        assert_eq!(proven(&w), 0);
    }

    #[test]
    fn staendig_neue_adressen_loesen_keinen_sturm_aus() {
        let mut w = Witnesses::default();
        assert!(w.due());
        w.pause(false);
        assert_eq!(w.rest, Witnesses::EVERY);
        w.pause(true);
        assert_eq!(w.rest.as_secs(), 600, "ein Wechsel am Tag kostet nichts");
        (0..12).for_each(|_| w.pause(false));
        assert_eq!(w.rest, Witnesses::EVERY);
        (0..10).for_each(|_| w.pause(true));
        assert_eq!(w.rest.as_secs(), 21_600);
    }

    #[test]
    fn pruefungen_verteilen_sich_ueber_das_netz() {
        for start in [0, 777, 65_535] {
            let mut at: Vec<usize> = (start..start + 12).map(|r| spread(r, 2600)).collect();
            at.sort();
            assert!(at[11] < 2600 && at.windows(2).all(|w| w[1] - w[0] > 60), "{at:?}");
        }
        assert_eq!(spread(9, 1), 0);
    }

    #[test]
    fn erreichbarkeitstest_ist_ohne_rueckstand_unabhaengig_faellig() {
        assert!(reach_due(None));
        assert!(!reach_due(Some(Duration::from_secs(60))));
        assert!(reach_due(Some(Duration::from_secs(301))));
    }
}
