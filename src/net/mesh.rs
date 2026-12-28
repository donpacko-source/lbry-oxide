//! Direkt von Haus zu Haus: Ein Seeder gibt seine Videos auch dann selbst ab, wenn ihn von außen niemand anrufen kann, ohne Brücke.
//!
//! Ein Eintrag im LBRY-Netz nennt gewöhnlich IPv4-Adresse, TCP-Port und Node-ID. Hinter einem Router oder an einem Anschluss ohne
//! eigene IPv4 führt diese Adresse nirgendwohin. iroh verbindet zwei Geräte auch dann, dazu genügt die ID des anderen. Sie steht hier
//! anstelle der Node-ID (32 Byte), dahinter die IPv6-Adresse (16 Byte, nur Nullen: keine), und als Port der von iroh.
//!
//! Der Eintrag steht unter einem eigenen Schlüssel je Video. Unter dem gewöhnlichen fänden ihn auch andere LBRY-Apps und wählten
//! vergeblich seinen TCP-Port.
//!
//! Videodaten gehen nur über einen wirklich direkten Weg. Die Vermittlungsserver von iroh helfen beim Verbinden, mehr nicht: Kommt
//! kein direkter Weg zustande, lädt der andere woanders.

use crate::bridge_core::{encode_req, encode_resp, h48, parse_req, parse_resp, Req, Resp, H48, MAX_LINE};
use crate::network::Network;
use iroh::endpoint::{Connection, RecvStream, SendStream};
use iroh::protocol::{AcceptError, ProtocolHandler};
use iroh::{Endpoint, EndpointAddr, EndpointId, SecretKey};
use lbry_dht::node::{NetMap, Node as DhtNode};
use lbry_dht::wire::CompactPeer;
use log::{info, warn};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Vor dem Hash des Videos, daraus entsteht der Schlüssel. Darf sich nie ändern.
const SALT: &str = "lbry-oxide iroh-seeder v1";
pub const ALPN: &[u8] = b"lbry-node/direct/0";
const MAX_BLOB: u64 = 2 * 1024 * 1024;
/// So heißt eine Quelle dieser Art in der Peer-Liste eines Downloads, dahinter steht die ID.
const PEER: &str = "iroh:";

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// ───────────── Der Eintrag ─────────────

fn key(sd: &H48) -> H48 {
    crate::dht::meeting_key_of(SALT, sd)
}

fn global(a: &Ipv6Addr) -> bool {
    a.segments()[0] & 0xe000 == 0x2000 && a.segments()[..2] != [0x2001, 0xdb8]
}

fn mark(id: &[u8; 32], v6: Option<Ipv6Addr>) -> H48 {
    let mut m = [0u8; 48];
    m[..32].copy_from_slice(id);
    m[32..].copy_from_slice(&v6.map_or([0; 16], |a| a.octets()));
    m
}

/// ID und Adressen aus einem Eintrag. `None`: So sieht keine ID aus.
fn read_mark(p: &CompactPeer) -> Option<(EndpointId, Vec<SocketAddr>)> {
    let id = EndpointId::from_bytes(p.node_id[..32].try_into().ok()?).ok()?;
    let v6 = Ipv6Addr::from(<[u8; 16]>::try_from(&p.node_id[32..]).ok()?);
    let mut at: Vec<SocketAddr> = Vec::new();
    if p.tcp_port != 0 && global(&v6) {
        at.push((v6, p.tcp_port).into());
    }
    if crate::dht::iroh_addr_ok(p.ip, p.tcp_port) {
        at.push((p.ip, p.tcp_port).into());
    }
    Some((id, at))
}

/// Unsere IPv6-Adresse im Internet. Gesendet wird dafür nichts, das Betriebssystem nennt nur die, die es nähme.
fn own_v6() -> Option<Ipv6Addr> {
    let s = std::net::UdpSocket::bind("[::]:0").ok()?;
    s.connect("[2001:4860:4860::8888]:53").ok()?;
    match s.local_addr().ok()?.ip() {
        IpAddr::V6(a) if global(&a) => Some(a),
        _ => None,
    }
}

// ───────────── Abgeben ─────────────

#[derive(Clone, Copy, PartialEq)]
struct Own {
    id: [u8; 32],
    port: u16,
    v6: bool,
}

static OWN: Mutex<Option<Own>> = Mutex::new(None);

/// Der Endpunkt des Seeders steht. Ein Eintrag hat nur Platz für einen Port, deshalb zählt IPv6 nur bei demselben.
pub fn opened(ep: &Endpoint) {
    let b = ep.bound_sockets();
    let port = b.iter().find(|a| a.is_ipv4()).map_or(0, |a| a.port());
    *lock(&OWN) = Some(Own { id: *ep.id().as_bytes(), port, v6: b.iter().any(|a| a.is_ipv6() && a.port() == port) });
}

pub fn closed() {
    *lock(&OWN) = None;
}

/// ID und Port, unter denen dieser Node direkt zu erreichen ist. `None`, solange er so nichts anbietet.
pub fn own() -> Option<([u8; 32], u16)> {
    lock(&OWN).filter(|o| o.port != 0 && crate::way::now().mesh).map(|o| (o.id, o.port))
}

/// Wann welches Video wieder dran ist, und ob es zuletzt geklappt hat.
#[derive(Default)]
pub struct Entries {
    own: Option<Own>,
    next: HashMap<H48, (Instant, bool)>,
    map: Option<NetMap>,
}

/// Für die Anzeige: Videos, davon eingetragen, letzte Runde.
static SHOWN: Mutex<(usize, usize, Option<Instant>)> = Mutex::new((0, 0, None));
static GIVEN: AtomicU64 = AtomicU64::new(0);
static TAKEN: AtomicU64 = AtomicU64::new(0);
static GUESTS: AtomicUsize = AtomicUsize::new(0);

/// Hält die Einträge aller vollständigen Videos aktuell. `true`: Es warten noch welche.
pub fn tick(node: &DhtNode, e: &mut Entries, every: Duration) -> bool {
    let Some(own) = lock(&OWN).filter(|o| o.port != 0 && crate::way::now().mesh) else {
        *e = Entries::default();
        *lock(&SHOWN) = (0, 0, None);
        return false;
    };
    if e.own != Some(own) {
        *e = Entries { own: Some(own), ..Entries::default() };
    }
    crate::seedset::start(crate::bridge_iroh::seedset_wanted); // läuft beim Seeder schon
    let vids = crate::seedset::current();
    e.next.retain(|h, _| vids.contains_key(h));
    let now = Instant::now();
    let mut due: Vec<H48> = vids.keys().filter(|h| e.next.get(*h).is_none_or(|x| x.0 <= now)).copied().collect();
    let shown = |e: &Entries, now| {
        let mut s = lock(&SHOWN);
        *s = (vids.len(), e.next.values().filter(|x| x.1).count(), if now { Some(Instant::now()) } else { s.2 });
    };
    // Ohne Kontakt zum Netz gälte alles als gescheitert und käme erst in einer Stunde wieder dran
    if due.is_empty() || node.routing_len() == 0 {
        e.map = None;
        shown(e, false);
        return false;
    }
    let Some(mut map) = e.map.take().filter(|m| m.built.elapsed() < Duration::from_secs(1200)).or_else(|| node.net_map_listed()) else {
        shown(e, false);
        return false; // die Liste aller Nodes entsteht noch
    };
    due.truncate(20_000);
    let keys: HashMap<H48, H48> = due.iter().map(|h| (key(h), *h)).collect();
    let v6 = if own.v6 { own_v6() } else { None };
    let res = node.announce_bulk_as(&mut map, &keys.keys().copied().collect::<Vec<_>>(), Duration::from_secs(60), mark(&own.id, v6), own.port);
    let ok = res.iter().filter(|b| b.stored >= 4).count();
    for b in &res {
        if let Some(h) = keys.get(&b.key) {
            let good = b.stored >= 4;
            e.next.insert(*h, (Instant::now() + if good { every } else { every.min(Duration::from_secs(3600)) }, good));
        }
    }
    println!("mesh: {ok} von {} Videos eingetragen (iroh-Port {}, IPv6 {}), {} insgesamt", res.len(), own.port, if v6.is_some() { "ja" } else { "nein" }, vids.len());
    shown(e, true);
    e.map = (!res.is_empty()).then_some(map);
    !res.is_empty() && e.next.len() < vids.len()
}

/// So viele Stücke liegen höchstens zugleich im Speicher, um verschickt zu werden (je 2 MB). Auf dem Handy ein Drittel davon.
static TURN: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(16);
/// So viele Stücke darf ein Besucher zugleich bestellen.
const ORDERS: u32 = 4;
/// Mehr Besucher auf einmal kommen nicht herein. Wie viele davon bedient werden, sagen wie am TCP-Port die Einstellungen.
const MAX_GUESTS: usize = 128;
/// Wer bestellt und dann so lange gar nichts abnimmt, bekommt den Rest nicht mehr. Langsam darf er sein.
const STALL: Duration = Duration::from_secs(120);
const FULL: &str = "voll";
const OFF: &str = "gibt nicht mehr direkt ab";

#[derive(Debug, Clone)]
pub struct Proto;

/// Belegter Platz eines Besuchers.
struct Guest;
impl Drop for Guest {
    fn drop(&mut self) {
        GUESTS.fetch_sub(1, Relaxed);
    }
}

type Seat = Arc<Mutex<Option<crate::network::Slot>>>;

impl ProtocolHandler for Proto {
    async fn accept(&self, conn: Connection) -> Result<(), AcceptError> {
        let full = GUESTS.fetch_add(1, Relaxed) >= MAX_GUESTS;
        let _guest = Guest;
        if full || !crate::way::mesh_allowed() {
            conn.close(4u32.into(), if full { FULL } else { OFF }.as_bytes());
            return Ok(());
        }
        conn.set_max_concurrent_bi_streams(ORDERS.into());
        let seat = Seat::default();
        // Wer nach einer halben Minute noch nichts bestellt hat, macht Platz
        let start = tokio::time::Instant::now();
        let until = |s: &Seat| if lock(s).is_some() { tokio::time::Instant::now() + 2 * IDLE } else { start + Duration::from_secs(30) };
        loop {
            match tokio::time::timeout_at(until(&seat), conn.accept_bi()).await {
                Ok(Ok((send, recv))) => drop(tokio::spawn(serve(conn.clone(), seat.clone(), send, recv))),
                Ok(Err(_)) => break,
                // Jede laufende Lieferung hält den Platz fest, auch eine sehr langsame
                Err(_) if Arc::strong_count(&seat) > 1 => tokio::time::sleep(Duration::from_secs(1)).await,
                Err(_) => break,
            }
        }
        conn.close(0u32.into(), b"fertig");
        Ok(())
    }
}

/// Beantwortet eine Frage. Bricht der direkte Weg mittendrin weg, geht der Rest nicht über den Vermittler.
async fn serve(conn: Connection, seat: Seat, mut send: SendStream, mut recv: RecvStream) {
    let Ok(Ok(b)) = tokio::time::timeout(Duration::from_secs(10), recv.read_to_end(MAX_LINE)).await else { return };
    let line = |r: Resp| encode_resp(&r).into_bytes();
    let hash = match parse_req(&String::from_utf8_lossy(&b)) {
        Ok(Req::Get(h)) => h,
        other => {
            let _ = send.write_all(&line(if matches!(other, Ok(Req::Ping)) { Resp::Ok } else { Resp::No("nur GET".into()) })).await;
            let _ = send.finish();
            return;
        }
    };
    if hash == crate::census::pseudo_hash() {
        // Zensus: Die Antwort ist der Bericht. Er zählt nicht als Blob und braucht keinen Platz unter den Besuchern
        let ip = crate::network::ip_of(&crate::bridge_iroh::ip_of(&conn));
        let told = tokio::task::spawn_blocking(move || crate::census::answer(&ip)).await.ok().flatten();
        match told {
            Some(b) => drop(pour(&mut send, b, Duration::from_secs(20)).await),
            None => {
                let _ = send.write_all(&line(Resp::No(HAVE_NOT.into()))).await;
                let _ = send.finish();
            }
        }
        return;
    }
    let turn = tokio::time::timeout(Duration::from_secs(10), TURN.acquire_many(if crate::limits::phone() { 3 } else { 1 })).await;
    let got = if turn.is_ok() { fetch(&conn, seat.clone(), hash.clone()).await } else { Err(FULL) };
    let (data, peer) = match got {
        Ok(x) => x,
        Err(w) => {
            let _ = send.write_all(&line(Resp::No(w.into()))).await;
            let _ = send.finish();
            return;
        }
    };
    let n = data.len() as u64;
    let done = tokio::select! {
        r = pour(&mut send, data, STALL) => r.is_some(),
        _ = detour(&conn) => false,
    };
    if done {
        GIVEN.fetch_add(n, Relaxed);
    } else {
        let _ = send.reset(7u32.into());
    }
    let _ = tokio::task::spawn_blocking(move || Network::given(&hash, &peer, n, done)).await;
    drop(seat); // erst jetzt: Daran sieht `accept`, dass die Verbindung noch gebraucht wird
}

/// Schickt ein Stück samt Kopfzeile. `None`: Es kam nicht ganz an.
async fn pour(send: &mut SendStream, data: Vec<u8>, stall: Duration) -> Option<()> {
    send.write_all(encode_resp(&Resp::Blob(data.len() as u64)).as_bytes()).await.ok()?;
    let mut all = [bytes::Bytes::from(data)];
    let mut rest = &mut all[..];
    while !rest.is_empty() {
        tokio::time::timeout(stall, send.write_many_chunks(&mut rest)).await.ok()?.ok()?;
    }
    send.finish().ok()?;
    matches!(send.stopped().await, Ok(None)).then_some(())
}

/// Holt das Stück aus dem Speicher, wenn der Besucher direkt verbunden ist und noch etwas bekommen darf. Zurück: Daten und seine Adresse.
async fn fetch(conn: &Connection, seat: Seat, hash: String) -> Result<(Vec<u8>, String), &'static str> {
    if !crate::way::mesh_allowed() {
        return Err(OFF);
    }
    if !direct_within(conn, Duration::from_secs(3)).await {
        return Err(NOT_DIRECT);
    }
    let peer = crate::bridge_iroh::ip_of(conn);
    let work = move || {
        {
            let mut s = lock(&seat);
            if s.is_none() {
                *s = Some(crate::network::seat(&peer).ok_or(FULL)?);
                crate::stats::session_open(&peer);
                crate::stats::session_valid(&peer);
                crate::stats::session_close(crate::stats::Who::Peer);
            }
        }
        Network::give(&hash, &peer).map(|d| (d, peer))
    };
    tokio::task::spawn_blocking(work).await.unwrap_or(Err("Fehler"))
}

// ───────────── Laden ─────────────

const NOT_DIRECT: &str = "kein direkter Weg";
const DIAL: Duration = Duration::from_secs(10);
const PUNCH: Duration = Duration::from_secs(8);
/// Eine unbenutzte Verbindung bleibt so lange offen, der ganze Endpunkt doppelt so lange.
const IDLE: Duration = Duration::from_secs(60);
/// Wer eben nicht zu erreichen war, wird so lange nicht wieder angerufen.
const AVOID: Duration = Duration::from_secs(60);

/// Holt dieser Node auch bei solchen Seedern? Sie sehen dabei seine Adresse, wie jeder andere, bei dem er lädt.
pub fn loading() -> bool {
    !crate::anon::on() && crate::settings::get("load_direct").as_deref() != Some("0")
}

/// Zuletzt gefundene Adressen je ID.
static ADDRS: Mutex<Option<HashMap<EndpointId, (Instant, Vec<SocketAddr>)>>> = Mutex::new(None);

/// Alle, die dieses Video auf diesem Weg anbieten, ohne uns selbst.
fn sellers(sd: &str) -> Vec<(EndpointId, Vec<SocketAddr>, std::net::Ipv4Addr)> {
    let Some(h) = h48(sd.trim()) else { return Vec::new() };
    let own = lock(&OWN).map(|o| o.id);
    let mut out: Vec<(EndpointId, Vec<SocketAddr>, std::net::Ipv4Addr)> = Vec::new();
    for p in crate::dht::find_listed(key(&h)) {
        let Some((id, at)) = read_mark(&p) else { continue };
        if own == Some(*id.as_bytes()) {
            continue;
        }
        match out.iter_mut().find(|x| x.0 == id) {
            Some(x) => x.1.extend(at.into_iter().filter(|a| !x.1.contains(a)).collect::<Vec<_>>()),
            None => out.push((id, at, p.ip)),
        }
    }
    out
}

/// Quellen für einen Download, als `iroh:<ID>`. Dabei sind auch Seeder, die auf „Wer hat das noch?“ geantwortet haben.
pub fn find(sd: &str) -> Vec<String> {
    if !loading() {
        return Vec::new();
    }
    let mut v = sellers(sd);
    {
        let mut g = lock(&ADDRS);
        let m = g.get_or_insert_with(HashMap::new);
        m.retain(|_, x| x.0.elapsed() < Duration::from_secs(3600));
        for (id, at, _) in &v {
            m.insert(*id, (Instant::now(), at.iter().take(6).copied().collect()));
        }
    }
    use rand::seq::SliceRandom;
    v.shuffle(&mut rand::rng());
    let mut out: Vec<String> = crate::whohas::seeders(sd).into_iter().chain(v.iter().map(|x| x.0.to_string())).collect();
    let mut seen = std::collections::HashSet::new();
    out.retain(|id| seen.insert(id.clone()));
    out.truncate(12);
    out.iter().map(|id| format!("{PEER}{id}")).collect()
}

/// Internet-Adressen (IPv4), unter denen das Video so angeboten wird. Fürs Zählen der Anbieter.
pub fn homes(sd: &str) -> Vec<std::net::Ipv4Addr> {
    sellers(sd).into_iter().map(|x| x.2).collect()
}

/// Die ID, wenn diese Quelle eine von hier ist.
pub fn id_of(peer: &str) -> Option<&str> {
    peer.strip_prefix(PEER)
}

/// Kurzer Name für die Quellenliste am Player.
pub fn shown(peer: &str) -> &str {
    match id_of(peer) {
        Some(_) => &peer[..peer.len().min(PEER.len() + 16)],
        None => peer,
    }
}

/// Die eine Verbindung zu einem Seeder. Alle Arbeiter eines Downloads teilen sie sich.
#[derive(Default)]
struct Door {
    conn: Mutex<Option<Connection>>,
    used: Mutex<Option<Instant>>,
}

/// Eigener Endpunkt fürs Laden mit einem Zufallsschlüssel: Der Seeder erfährt unsere Adresse, aber nicht die ID dieses Nodes. Er
/// entsteht beim ersten Gebrauch und verschwindet, wenn ihn eine Weile niemand braucht.
struct Client {
    rt: tokio::runtime::Runtime,
    ep: Endpoint,
    doors: HashMap<String, Arc<Door>>,
    used: Instant,
}

static CLIENT: Mutex<Option<Client>> = Mutex::new(None);
static SHUT: Mutex<Option<HashMap<String, (Instant, String)>>> = Mutex::new(None);

fn door(id: &str) -> Result<(tokio::runtime::Handle, Endpoint, Arc<Door>), String> {
    let mut g = lock(&CLIENT);
    if g.is_none() {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).thread_name("iroh-lade").enable_all().build().map_err(|e| e.to_string())?;
        let ep = rt.block_on(crate::bridge_iroh::guest_endpoint(SecretKey::generate()))?;
        *g = Some(Client { rt, ep, doors: HashMap::new(), used: Instant::now() });
        crate::thr::spawn(sweep);
    }
    let c = g.as_mut().ok_or("kein Endpunkt")?;
    c.used = Instant::now();
    Ok((c.rt.handle().clone(), c.ep.clone(), c.doors.entry(id.to_string()).or_default().clone()))
}

/// Schließt, was niemand mehr braucht, zuletzt den Endpunkt samt seinem Speicher.
fn sweep() {
    loop {
        std::thread::sleep(Duration::from_secs(10));
        let mut g = lock(&CLIENT);
        let Some(c) = g.as_mut() else { return };
        c.doors.retain(|_, d| {
            let busy = Arc::strong_count(d) > 1 || lock(&d.used).is_some_and(|t| t.elapsed() < IDLE);
            if !busy {
                if let Some(x) = lock(&d.conn).take() {
                    x.close(0u32.into(), b"fertig");
                }
            }
            busy
        });
        if !c.doors.is_empty() {
            c.used = Instant::now();
        }
        if c.used.elapsed() < IDLE {
            continue;
        }
        let Some(c) = g.take() else { return };
        drop(g);
        let _ = c.rt.block_on(async { tokio::time::timeout(Duration::from_secs(2), c.ep.close()).await });
        c.rt.shutdown_timeout(Duration::from_secs(1));
        return;
    }
}

/// Eine Verbindung zu einem Seeder, bereit für Bestellungen.
pub struct Link {
    rt: tokio::runtime::Handle,
    conn: Connection,
    door: Arc<Door>,
    /// Zuletzt kam nichts mehr an.
    stuck: Arc<AtomicBool>,
}

impl Drop for Link {
    fn drop(&mut self) {
        *lock(&self.door.used) = Some(Instant::now());
    }
}

/// Verbindet mit dem Seeder `id`, wenn es noch keine Verbindung gibt. Fehler, wenn kein direkter Weg zustande kommt.
pub fn connect(id: &str) -> Result<Link, String> {
    let who: EndpointId = id.parse().map_err(|_| "keine gültige ID".to_string())?;
    let avoid = |id: &str| lock(&SHUT).as_ref().and_then(|m| m.get(id)).filter(|x| x.0.elapsed() < AVOID).map(|x| x.1.clone());
    if let Some(e) = avoid(id) {
        return Err(e);
    }
    let (rt, ep, door) = door(id)?;
    let mut g = lock(&door.conn);
    let link = |conn: Connection| Link { rt: rt.clone(), conn, door: door.clone(), stuck: Default::default() };
    if let Some(c) = g.as_ref().filter(|c| c.close_reason().is_none()) {
        return Ok(link(c.clone()));
    }
    if let Some(e) = avoid(id) {
        return Err(e); // eben ist ein anderer Arbeiter daran gescheitert
    }
    let at = lock(&ADDRS).as_ref().and_then(|m| m.get(&who)).map(|x| x.1.clone()).unwrap_or_default();
    let t = Instant::now();
    match rt.block_on(dial(&ep, who, at)) {
        Ok(c) => {
            info!("mesh: direkt mit {} verbunden in {:.1} s ({})", shown(&format!("{PEER}{id}")), t.elapsed().as_secs_f32(), crate::bridge_iroh::ip_of(&c));
            *g = Some(c.clone());
            Ok(link(c))
        }
        Err(e) => {
            warn!("mesh: {} nach {:.1} s: {e}", shown(&format!("{PEER}{id}")), t.elapsed().as_secs_f32());
            let mut s = lock(&SHUT);
            let m = s.get_or_insert_with(HashMap::new);
            m.retain(|_, x| x.0.elapsed() < AVOID);
            m.insert(id.to_string(), (Instant::now(), e.clone()));
            Err(e)
        }
    }
}

/// Holt eine kleine Auskunft (Zensus) von einem Node, den man nur direkt erreicht. `at`: Adresse aus seinem Eintrag.
pub fn note(id: &[u8; 32], at: SocketAddr, hash: &str) -> Result<Vec<u8>, String> {
    use std::io::Read;
    if !loading() {
        return Err("direkter Weg ist aus".into());
    }
    let id = EndpointId::from_bytes(id).map_err(|_| "keine gültige ID".to_string())?;
    lock(&ADDRS).get_or_insert_with(HashMap::new).entry(id).or_insert_with(|| (Instant::now(), vec![at]));
    let mut a = connect(&id.to_string())?.ask(hash)?;
    let n = a.len;
    let mut b = Vec::with_capacity(n);
    (&mut a).take(n as u64).read_to_end(&mut b).map_err(|e| e.to_string())?;
    if b.len() == n { Ok(b) } else { Err("unvollständig".into()) }
}

async fn dial(ep: &Endpoint, id: EndpointId, at: Vec<SocketAddr>) -> Result<Connection, String> {
    // Unter der IPv4-Adresse aus dem Eintrag meldet sich vielleicht ein anderer: das zweite Gerät hinter demselben Router oder ein
    // Nachbar am selben Anschluss. Seine Antwort bräche den Aufbau ab. Deshalb zuerst ohne sie, den richtigen findet iroh über den
    // Vermittler. Gebraucht wird sie nur, wenn der nicht zu erreichen ist
    let (v6, v4): (Vec<_>, Vec<_>) = at.into_iter().partition(|a| a.is_ipv6());
    let c = match call(ep, id, &v6, DIAL).await {
        Err(e) if !v4.is_empty() => call(ep, id, &v4, DIAL / 2).await.map_err(|_| e)?,
        r => r?,
    };
    if direct_within(&c, PUNCH).await {
        return Ok(c);
    }
    let why = c.close_reason().map_or(NOT_DIRECT.to_string(), |e| format!("{REFUSED}: {e}"));
    c.close(6u32.into(), NOT_DIRECT.as_bytes());
    Err(why)
}

async fn call(ep: &Endpoint, id: EndpointId, at: &[SocketAddr], max: Duration) -> Result<Connection, String> {
    let to = at.iter().fold(EndpointAddr::new(id), |t, a| t.with_ip_addr(*a));
    match tokio::time::timeout(max, ep.connect(crate::bridge_iroh::with_relay(to), ALPN)).await {
        Ok(r) => r.map_err(|e| format!("nicht erreichbar: {e}")),
        Err(_) => Err("nicht erreichbar (timeout)".into()),
    }
}

/// Wartet, bis die Verbindung direkt läuft.
async fn direct_within(c: &Connection, max: Duration) -> bool {
    let t = Instant::now();
    while crate::bridge_iroh::selected_kind(c) != "direkt" {
        if t.elapsed() > max || c.close_reason().is_some() {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    true
}

/// Kommt zurück, sobald die Verbindung über einen Vermittler läuft statt direkt.
async fn detour(c: &Connection) {
    while crate::bridge_iroh::selected_kind(c) != "Relay" {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

impl Link {
    /// Adresse des Seeders, `IP:Port`.
    pub fn addr(&self) -> String {
        crate::bridge_iroh::ip_of(&self.conn)
    }

    /// Bestellt ein Stück. Die Antwort beginnt mit seiner Größe, der Rest wird gelesen, wie er kommt.
    pub fn ask(&self, hash: &str) -> Result<Answer, String> {
        let line = encode_req(&Req::Get(hash.to_string()));
        let work = async {
            if !direct_within(&self.conn, Duration::from_secs(3)).await {
                return Err(self.conn.close_reason().map_or(NOT_DIRECT.to_string(), |e| e.to_string()));
            }
            let (mut send, mut recv) = self.conn.open_bi().await.map_err(|e| e.to_string())?;
            send.write_all(line.as_bytes()).await.map_err(|e| e.to_string())?;
            send.finish().map_err(|e| e.to_string())?;
            let (mut buf, mut got) = (vec![0u8; 16 * 1024], 0);
            loop {
                let n = recv.read(&mut buf[got..]).await.map_err(|e| e.to_string())?.ok_or("Verbindung beendet")?;
                got += n;
                if let Some(nl) = buf[..got].iter().position(|b| *b == b'\n') {
                    return Ok((String::from_utf8_lossy(&buf[..nl]).to_string(), buf[nl + 1..got].to_vec(), recv));
                }
                if got > 1000 {
                    return Err("keine Kopfzeile".to_string());
                }
            }
        };
        let r = self.rt.block_on(async { tokio::time::timeout(Duration::from_secs(20), work).await }).unwrap_or_else(|_| Err("timeout".into()));
        self.stuck.store(r.is_err(), Relaxed);
        let (head, rest, recv) = r?;
        match parse_resp(&head)? {
            Resp::Blob(n) if n > 0 && n <= MAX_BLOB => {
                Ok(Answer { len: n as usize, rest, at: 0, reads: 0, recv, conn: self.conn.clone(), rt: self.rt.clone(), stuck: self.stuck.clone() })
            }
            Resp::No(w) if w == HAVE_NOT => Err(format!("miss {hash}: {w}")),
            Resp::No(w) => Err(format!("{REFUSED}: {w}")),
            _ => Err("unerwartete Antwort".into()),
        }
    }

    /// Ist die Verbindung abgerissen oder hängt sie? Dann wird sie geschlossen, und `connect` baut eine neue auf, für alle Arbeiter
    /// dieselbe. Hat der Seeder nur etwas nicht oder lehnt er ab, bleibt sie stehen.
    pub fn again(&self) -> bool {
        let gone = self.stuck.load(Relaxed) || self.conn.close_reason().is_some();
        if gone {
            self.conn.close(7u32.into(), b"neuer Anlauf");
        }
        gone
    }
}

const REFUSED: &str = "abgewiesen";

/// Mit diesem Wort sagt ein Seeder, dass er ein Stück nicht hat.
pub const HAVE_NOT: &str = "habe ich nicht";

/// Ein Stück unterwegs. Liest sich wie eine TCP-Verbindung mit acht Sekunden Geduld.
pub struct Answer {
    pub len: usize,
    rest: Vec<u8>,
    at: usize,
    reads: u32,
    recv: RecvStream,
    conn: Connection,
    rt: tokio::runtime::Handle,
    stuck: Arc<AtomicBool>,
}

impl std::io::Read for Answer {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        use std::io::{Error, ErrorKind};
        let n = if self.at < self.rest.len() {
            let n = buf.len().min(self.rest.len() - self.at);
            buf[..n].copy_from_slice(&self.rest[self.at..self.at + n]);
            self.at += n;
            n
        } else {
            self.reads += 1;
            let detour = self.reads % 16 == 0 && crate::bridge_iroh::selected_kind(&self.conn) == "Relay";
            let recv = &mut self.recv;
            let r = match detour {
                true => Err(Error::other(NOT_DIRECT)),
                false => match self.rt.block_on(async { tokio::time::timeout(Duration::from_secs(8), recv.read(buf)).await }) {
                    Ok(Ok(n)) => Ok(n.unwrap_or(0)),
                    Ok(Err(e)) => Err(Error::other(e.to_string())),
                    Err(_) => Err(Error::from(ErrorKind::TimedOut)),
                },
            };
            self.stuck.store(!matches!(r, Ok(1..)), Relaxed);
            r?
        };
        TAKEN.fetch_add(n as u64, Relaxed);
        Ok(n)
    }
}

/// Für die Oberfläche und die Diagnose.
pub fn json() -> String {
    let (videos, entered, at) = *lock(&SHOWN);
    let asked = crate::settings::get("seed_direct").is_some_and(|v| !v.is_empty());
    format!(
        "{{\"on\":{},\"allowed\":{},\"asked\":{asked},\"load\":{},\"videos\":{videos},\"entered\":{entered},\"ago\":{},\"guests\":{},\"given\":{},\"taken\":{}}}",
        crate::way::now().mesh,
        crate::way::mesh_allowed(),
        loading(),
        at.map_or(-1, |t| t.elapsed().as_secs() as i64),
        GUESTS.load(Relaxed),
        GIVEN.load(Relaxed),
        TAKEN.load(Relaxed)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    fn entry(node_id: H48, ip: [u8; 4], tcp_port: u16) -> CompactPeer {
        CompactPeer { ip: Ipv4Addr::from(ip), tcp_port, node_id }
    }

    /// Unter diesem Schlüssel suchen alle anderen. Er darf sich nie ändern.
    #[test]
    fn der_schluessel_bleibt() {
        let k = crate::dht::key_of_bytes(SALT, &[7; 48], false);
        assert_eq!(crate::bridge_core::hex(&k)[..24], *"25173e4562db3080583648a2");
        assert_ne!(k, crate::dht::key_of_bytes(SALT, &[7; 48], true), "Prüfläufe stehen woanders");
        assert_ne!(k, crate::dht::key_of_bytes(SALT, &[8; 48], false));
    }

    #[test]
    fn kennung_hin_und_zurueck() {
        let id = SecretKey::from_bytes(&[3; 32]).public();
        let v6: Ipv6Addr = "2a02:8109:1:2::3".parse().unwrap();
        let (got, at) = read_mark(&entry(mark(id.as_bytes(), Some(v6)), [93, 184, 216, 34], 7843)).unwrap();
        assert_eq!(got, id);
        assert_eq!(at, vec![SocketAddr::from((v6, 7843)), SocketAddr::from(([93, 184, 216, 34], 7843))]);
        let (_, at) = read_mark(&entry(mark(id.as_bytes(), None), [93, 184, 216, 34], 7843)).unwrap();
        assert_eq!(at.len(), 1, "ohne IPv6 nur die eine");
        // Ein Eintrag darf uns nicht ins eigene Netz schicken
        for bad in ["fe80::1", "fd00::1", "::1", "::ffff:192.168.1.1", "ff02::1", "2001:db8::1"] {
            let (_, at) = read_mark(&entry(mark(id.as_bytes(), Some(bad.parse().unwrap())), [192, 168, 1, 5], 7843)).unwrap();
            assert!(at.is_empty(), "{bad}: {at:?}");
        }
        assert!(read_mark(&entry(mark(id.as_bytes(), Some(v6)), [93, 184, 216, 34], 0)).unwrap().1.is_empty());
    }

    #[test]
    fn gewoehnliche_node_ids_stoeren_nicht() {
        // Rund die Hälfte aller zufälligen Bytes ist keine ID, die andere führt nur zu einem vergeblichen Anruf
        let n = (0u8..200).filter(|i| read_mark(&entry(crate::lbrykeys::sha384(&[*i]), [93, 184, 216, 34], 4444)).is_some()).count();
        assert!((60..140).contains(&n), "{n}");
    }

    /// Wer bestellt und nie liest, darf den Platz nicht für immer halten. Wer liest, bekommt alles.
    #[tokio::test]
    async fn wer_nicht_liest_haelt_niemanden_auf() {
        let local = || async {
            let b = Endpoint::builder(iroh::endpoint::presets::Minimal).relay_mode(iroh::RelayMode::Disabled).alpns(vec![ALPN.to_vec()]);
            b.bind().await.unwrap()
        };
        let (seeder, visitor) = (local().await, local().await);
        let port = seeder.bound_sockets().iter().find(|a| a.is_ipv4()).unwrap().port();
        let to = EndpointAddr::new(seeder.id()).with_ip_addr(([127, 0, 0, 1], port).into());
        let (there, here) = tokio::join!(async { seeder.accept().await.unwrap().await.unwrap() }, async { visitor.connect(to, ALPN).await.unwrap() });
        for reads in [true, false] {
            let (mut s, mut r) = here.open_bi().await.unwrap();
            s.write_all(b"GET\n").await.unwrap();
            let (mut send, _recv) = there.accept_bi().await.unwrap();
            let t = Instant::now();
            let give = pour(&mut send, vec![5; MAX_BLOB as usize], Duration::from_secs(1));
            let take = async { if reads { r.read_to_end(3 << 20).await.unwrap().len() } else { 0 } };
            let (gave, got) = tokio::join!(give, take);
            assert_eq!((gave.is_some(), got > MAX_BLOB as usize), (reads, reads));
            assert!(t.elapsed() < Duration::from_secs(10), "{:?}", t.elapsed());
        }
    }

    #[test]
    fn quelle_wird_erkannt_und_gekuerzt() {
        let p = format!("{PEER}{}", "a".repeat(64));
        assert_eq!(id_of(&p), Some("a".repeat(64).as_str()));
        assert_eq!(shown(&p), format!("{PEER}{}", "a".repeat(16)));
        assert_eq!((id_of("1.2.3.4:5567"), shown("1.2.3.4:5567")), (None, "1.2.3.4:5567"));
        assert!(connect("keine-id").is_err());
    }
}
