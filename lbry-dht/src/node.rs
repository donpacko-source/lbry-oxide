//! DHT-Node: UDP-Socket, Request-Handler (ping/findNode/findValue/store),
//! Client-Aufrufe, iterative Suche und Announce. Reines `std::thread`, kein Async.

use crate::id::{cmp_distance, random_bytes, NodeId};
use crate::routing::{Contact, RoutingTable};
use crate::token::TokenManager;
use crate::wire::{
    contact_value, decode_message, encode_message, CompactPeer, ContactInfo, ErrorMsg, FindValue, KeyStyle,
    Message, Method, Request, Response, RpcId, MAX_DATAGRAM, PROTOCOL_VERSION, RPC_ID_LEN,
};
use crate::bencode::Value;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex, Weak};
use std::thread;
use std::time::{Duration, Instant};

#[path = "bulk.rs"]
mod bulk;
#[path = "direct.rs"]
mod direct;
pub use bulk::{Bulked, NetMap};

/// Peers pro `findValue`-Seite. 16 * 57 Byte bleiben sicher unter 1400 Byte.
pub const PEERS_PER_PAGE: usize = 16;
/// Laut lbry-sdk-Commit: `findNode` liefert bis zu 2k Kontakte, `findValue` bis zu k.
const FIND_NODE_CONTACTS: usize = 16;
const FIND_VALUE_CONTACTS: usize = 8;

// Härtung. Großzügig gewählt, damit ehrliche Hosts nie anstoßen.
/// Anfragen pro Quell-IP und Sekunde; mehr wird stumm verworfen.
const MAX_REQ_PER_SEC: u32 = 80;
/// Höchstens so viele Hosts pro Blob-Hash im Store.
const MAX_PEERS_PER_KEY: usize = 500;
/// Höchstens so viele Einträge, die eine einzelne IP im Store halten darf.
const MAX_ENTRIES_PER_IP: usize = 20_000;
/// Gesamtgrenze des Stores (grob 40 MB Arbeitsspeicher).
const MAX_STORE_TOTAL: usize = 400_000;
/// Wartende, noch ungeprüfte Kontakte.
const MAX_CANDIDATES: usize = 64;
const PURGE_EVERY: Duration = Duration::from_secs(60);
/// So viele Fehlschläge in Folge, bevor ein Kontakt entfernt wird.
const MAX_STRIKES: u8 = 3;
/// Eine Suchrunde geht weiter, sobald so viele Antworten da sind (Rest bekommt kurz Nachfrist).
const QUORUM: usize = 3;
/// Wartezeit im zweiten, gründlichen Durchlauf und bei Einzelanfragen.
const SLOW_TIMEOUT: Duration = Duration::from_secs(5);
const GRACE: Duration = Duration::from_millis(300);
/// So lange verschickt ein `Sender` Einträge. Das Original pingt einen neuen Absender nach 5 Minuten zum ersten Mal an.
const SENDER_USE: Duration = Duration::from_secs(240);

#[derive(Clone, Debug)]
pub struct Config {
    pub node_id: NodeId,
    pub bind: SocketAddrV4,
    /// TCP-Port, auf dem dieser Node Blobs anbietet (landet im Compact-Peer).
    pub peer_port: u16,
    pub key_style: KeyStyle,
    pub protocol_version: i64,
    pub rpc_timeout: Duration,
    pub bucket_size: usize,
    pub alpha: usize,
    /// Wie lange angekündigte Peers gespeichert bleiben. Muss gegen
    /// `lbry/dht/constants.py` abgeglichen werden (dort nicht verifiziert).
    pub data_expiration: Duration,
    /// Mit zwei weiteren Adressen arbeiten: einer fremden, die neue Kontakte prüft (`Inner::stranger`), und immer wieder
    /// frischen, die Einträge verschicken (`Sender`). Für einen Node, der dauerhaft läuft.
    pub extra_sockets: bool,
    /// Fragt nur und antwortet niemandem.
    pub(crate) quiet: bool,
}

impl Config {
    pub fn new(bind: SocketAddrV4) -> Self {
        Config {
            node_id: crate::id::random_id(),
            bind,
            peer_port: 3333,
            key_style: KeyStyle::Bytes,
            protocol_version: PROTOCOL_VERSION,
            rpc_timeout: Duration::from_millis(1500),
            bucket_size: 8,
            alpha: 5,
            data_expiration: Duration::from_secs(86_400),
            extra_sockets: false,
            quiet: false,
        }
    }
}

#[derive(Debug)]
pub enum RpcError {
    Io(io::Error),
    Timeout,
    Remote(ErrorMsg),
    Malformed(&'static str),
}

impl std::fmt::Display for RpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RpcError::Io(e) => write!(f, "I/O-Fehler: {e}"),
            RpcError::Timeout => write!(f, "Timeout"),
            RpcError::Remote(e) => write!(
                f,
                "Fehler vom Peer: {} {}",
                String::from_utf8_lossy(&e.exception),
                String::from_utf8_lossy(&e.message)
            ),
            RpcError::Malformed(w) => write!(f, "unerwartete Antwort: {w}"),
        }
    }
}

impl std::error::Error for RpcError {}

#[derive(Default)]
struct StoreState {
    map: HashMap<NodeId, Vec<StoredPeer>>,
    per_ip: HashMap<Ipv4Addr, usize>,
    total: usize,
}

impl StoreState {
    fn dec(&mut self, ip: Ipv4Addr, n: usize) {
        if n == 0 {
            return;
        }
        self.total = self.total.saturating_sub(n);
        if let Some(c) = self.per_ip.get_mut(&ip) {
            *c = c.saturating_sub(n);
            if *c == 0 {
                self.per_ip.remove(&ip);
            }
        }
    }

    /// Entfernt abgelaufene Einträge; leere Hashes verschwinden ganz.
    fn purge(&mut self, ttl: Duration) {
        let mut gone: Vec<Ipv4Addr> = Vec::new();
        self.map.retain(|_, list| {
            list.retain(|p| {
                let keep = p.stored_at.elapsed() < ttl;
                if !keep {
                    gone.push(p.ip);
                }
                keep
            });
            !list.is_empty()
        });
        for ip in gone {
            self.dec(ip, 1);
        }
    }

    /// `false`, wenn die Grenzen den Eintrag verbieten.
    fn insert(&mut self, key: NodeId, peer: StoredPeer) -> bool {
        // Gleiche Node-ID: ersetzen statt verdoppeln.
        let mut removed: Vec<Ipv4Addr> = Vec::new();
        {
            let list = self.map.entry(key).or_default();
            list.retain(|p| {
                let same = p.node_id == peer.node_id;
                if same {
                    removed.push(p.ip);
                }
                !same
            });
        }
        for ip in removed {
            self.dec(ip, 1);
        }
        if self.per_ip.get(&peer.ip).copied().unwrap_or(0) >= MAX_ENTRIES_PER_IP
            || self.total >= MAX_STORE_TOTAL
        {
            if self.map.get(&key).map_or(false, |l| l.is_empty()) {
                self.map.remove(&key);
            }
            return false;
        }
        let ip = peer.ip;
        let list = self.map.entry(key).or_default();
        let evicted = if list.len() >= MAX_PEERS_PER_KEY { Some(list.remove(0).ip) } else { None };
        list.push(peer);
        if let Some(old) = evicted {
            self.dec(old, 1);
        }
        self.total += 1;
        *self.per_ip.entry(ip).or_insert(0) += 1;
        true
    }
}

struct StoredPeer {
    ip: Ipv4Addr,
    tcp_port: u16,
    node_id: NodeId,
    stored_at: Instant,
}

/// Was ein Blick auf die nächsten Nodes eines Schlüssels ergeben hat.
#[derive(Default)]
pub struct Probe {
    /// So viele haben geantwortet.
    pub asked: usize,
    /// So viele davon nennen den Gesuchten.
    pub seen: usize,
    /// Alle genannten Einträge.
    pub total: usize,
    /// Andere als die erwartete Adresse, unter denen er genannt wird.
    pub other_ips: Vec<Ipv4Addr>,
}

#[derive(Default, Debug)]
pub struct AnnounceReport {
    pub closest: usize,
    pub with_token: usize,
    pub no_token: usize,
    pub stored: usize,
    pub first_err: String,
}

#[derive(Default)]
pub struct Lookup {
    /// Die k nächsten erfolgreich befragten Kontakte.
    pub closest: Vec<Contact>,
    /// Gefundene Download-Orte (nur bei `value = true`).
    pub peers: Vec<CompactPeer>,
    /// Token je Kontakt (aus `findValue`-Antworten), für `store`.
    pub tokens: HashMap<NodeId, (SocketAddrV4, Vec<u8>)>,
}

/// Absender für eigene Einträge. Er antwortet nie und wird nach vier Minuten durch einen neuen ersetzt.
///
/// Das Original-SDK merkt sich für jede Adresse, ob sie antwortet. Hat sie es einmal getan und bleibt später eine einzige
/// Antwort aus (ein verlorenes Paket genügt), gilt sie als schlecht, bis der andere Node neu startet: Er bestätigt ihre
/// Einträge weiter, zeigt sie aber niemandem mehr. Eine Adresse, die nie geantwortet hat, trifft das nicht. Sie wird nach
/// jedem vergeblichen Ping nur für 12 Minuten ausgeblendet, das ist einmal in der Stunde.
///
/// Die Node-ID im Eintrag bleibt unsere eigene. Sonst stünden wir nach jeder Erneuerung einmal mehr in der Antwort, und
/// LBRY-Apps lüden denselben Blob mehrfach.
struct Sender {
    sock: UdpSocket,
    id: NodeId,
    born: Instant,
}

struct Inner {
    /// Für Threads, die unterwegs entstehen.
    me: Weak<Inner>,
    cfg: Config,
    sock: UdpSocket,
    /// Zweite Adresse, die sonst niemand kennt. Ein Node hinter einem Router antwortet uns, solange er uns kurz vorher selbst
    /// geschrieben hat, einem Fremden nie. Er darf suchen und laden, taugt aber nicht als Ablage: Dort käme niemand an unsere
    /// Einträge heran. Deshalb prüft diese Adresse jeden neuen Kontakt und fragt sich für die Liste aller Nodes durchs Netz.
    /// (Das Original wartet zu demselben Zweck 5 Minuten mit dem ersten Ping.)
    stranger: Option<Node>,
    /// Seit wann die fremde Adresse nicht durchkommt, obwohl man uns antwortet.
    deaf: Mutex<Option<Instant>>,
    /// Die aktuellen Absender für Einträge, einer je Kennung (gewöhnlich nur unsere eigene).
    senders: Mutex<Vec<Arc<Sender>>>,
    routing: Mutex<RoutingTable>,
    tokens: TokenManager,
    store: Mutex<StoreState>,
    /// Absender pro IP: (Beginn des Sekundenfensters, Anzahl).
    limits: Mutex<HashMap<Ipv4Addr, (Instant, u32)>>,
    /// Neue Kontakte, die erst nach einem Ping in die Routing-Tabelle kommen.
    candidates: Mutex<VecDeque<(NodeId, SocketAddrV4)>>,
    /// Weckt den Prüf-Thread, sobald ein neuer Kontakt wartet (statt fünfmal je Sekunde nachzusehen).
    candidate_ready: Condvar,
    last_purge: Mutex<Instant>,
    pending: Mutex<HashMap<RpcId, (SocketAddrV4, mpsc::Sender<Message>)>>,
    running: AtomicBool,
    /// Fehlschläge in Folge je Kontakt; erst ab `MAX_STRIKES` fliegt er aus der Routing-Tabelle (UDP verliert Pakete).
    strikes: Mutex<HashMap<NodeId, u8>>,
    /// Alle bekannten Nodes des Netzes, für die direkte Suche.
    dir: Mutex<direct::Directory>,
    /// Letzte Suchpfade (für die Netz-Ansicht der Oberfläche).
    traces: Mutex<VecDeque<TraceRec>>,
    /// Letzter Datenverkehr (Zeit in ms, Gegenstelle, true = eingehende Anfrage) für die Live-Ansicht.
    traffic: Mutex<VecDeque<(u64, SocketAddrV4, bool)>>,
}

/// Ein aufgezeichneter Suchlauf: Ziel, befragte Kontakte in Reihenfolge (Id, antwortete) und Zeitpunkt.
#[derive(Clone, Debug)]
pub struct TraceRec {
    pub at_ms: u64,
    pub key: NodeId,
    pub hops: Vec<(NodeId, SocketAddrV4, bool)>,
    pub value: bool,
}

pub struct Node {
    inner: Arc<Inner>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Node {
    pub fn start(cfg: Config) -> io::Result<Node> {
        let sock = UdpSocket::bind(cfg.bind)?;
        // Nur fürs Aufräumen: Pakete wecken den Thread sofort, und beim Beenden schickt sich der Node selbst eines
        sock.set_read_timeout(Some(Duration::from_secs(if cfg.quiet { 30 } else { 2 })))?;
        let stranger = if cfg.extra_sockets {
            let mut c = Config::new(SocketAddrV4::new(*cfg.bind.ip(), 0));
            (c.key_style, c.protocol_version, c.rpc_timeout, c.quiet) = (cfg.key_style, cfg.protocol_version, cfg.rpc_timeout, true);
            Some(Node::start(c)?)
        } else {
            None
        };
        let inner = Arc::new_cyclic(|me| Inner {
            me: me.clone(),
            stranger,
            deaf: Mutex::new(None),
            senders: Mutex::new(Vec::new()),
            routing: Mutex::new(RoutingTable::new(cfg.node_id, cfg.bucket_size)),
            tokens: TokenManager::new(),
            store: Mutex::new(StoreState::default()),
            limits: Mutex::new(HashMap::new()),
            candidates: Mutex::new(VecDeque::new()),
            candidate_ready: Condvar::new(),
            last_purge: Mutex::new(Instant::now()),
            pending: Mutex::new(HashMap::new()),
            running: AtomicBool::new(true),
            strikes: Mutex::new(HashMap::new()),
            dir: Mutex::new(direct::Directory::default()),
            traces: Mutex::new(VecDeque::new()),
            traffic: Mutex::new(VecDeque::new()),
            sock,
            cfg,
        });
        let worker = inner.clone();
        let handle = thread::spawn(move || worker.recv_loop());
        if !inner.cfg.quiet {
            let verifier = inner.clone();
            thread::spawn(move || verifier.verify_loop());
        }
        Ok(Node { inner, handle: Some(handle) })
    }

    pub fn node_id(&self) -> NodeId {
        self.inner.cfg.node_id
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.inner.sock.local_addr().expect("lokale Adresse")
    }

    pub(crate) fn routing_snapshot(&self) -> Vec<Contact> {
        self.inner.routing.lock().unwrap().all()
    }

    /// Pingt alle auf einmal und nimmt die Antwortenden auf.
    pub(crate) fn check_all(&self, addrs: &[SocketAddrV4]) -> Vec<SocketAddrV4> {
        self.inner.check_all(addrs, false, Vec::new)
    }

    pub(crate) fn iterative_find_self(&self) {
        self.inner.iterative_find(self.inner.cfg.node_id, false);
    }

    /// Alle Kontakte der Routing-Tabelle (nur Ids, für die Netz-Ansicht).
    pub fn contact_ids(&self) -> Vec<NodeId> {
        self.inner.routing.lock().unwrap().all().into_iter().map(|c| c.id).collect()
    }

    /// Wie `contact_ids`, mit Adresse (nur zur Ortung im Node, wird nicht an die Oberfläche gegeben).
    pub fn contact_addrs(&self) -> Vec<(NodeId, SocketAddrV4)> {
        self.inner.routing.lock().unwrap().all().into_iter().map(|c| (c.id, c.addr)).collect()
    }

    /// Die letzten Suchläufe, älteste zuerst.
    pub fn recent_traces(&self) -> Vec<TraceRec> {
        self.inner.traces.lock().unwrap().iter().cloned().collect()
    }

    /// Datenverkehr der letzten `within_ms` Millisekunden: (Zeit in ms seit 1970, Gegenstelle, eingehend).
    pub fn recent_traffic(&self, within_ms: u64) -> Vec<(u64, SocketAddrV4, bool)> {
        let now = Inner::now_ms();
        self.inner.traffic.lock().unwrap().iter().filter(|t| now.saturating_sub(t.0) <= within_ms).cloned().collect()
    }

    pub fn routing_len(&self) -> usize {
        self.inner.routing.lock().unwrap().len()
    }

    pub fn stored_peer_count(&self, key: &NodeId) -> usize {
        self.inner.peers_for(key, None).len()
    }

    pub fn ping(&self, addr: SocketAddrV4) -> Result<NodeId, RpcError> {
        self.inner.ping(addr)
    }

    pub fn find_node(&self, addr: SocketAddrV4, key: NodeId) -> Result<Vec<ContactInfo>, RpcError> {
        self.inner.find_node(addr, key, None, self.inner.slow_timeout())
    }

    pub fn find_value(&self, addr: SocketAddrV4, key: NodeId, page: Option<u32>) -> Result<FindValue, RpcError> {
        self.inner.find_value(addr, key, page, None, self.inner.slow_timeout())
    }

    pub fn store(&self, addr: SocketAddrV4, key: NodeId, token: Vec<u8>) -> Result<(), RpcError> {
        self.inner.store(addr, key, token)
    }

    /// Schätzt die Zahl aktiver Nodes im Netz: Zu einem zufälligen Schlüssel liegen bei N gleich verteilten
    /// Nodes die k nächsten im Mittel `k/N` des Schlüsselraums weit weg. Median über `samples` Messungen.
    pub fn estimate_network(&self, samples: usize) -> Option<f64> {
        let mut v: Vec<f64> = Vec::new();
        for _ in 0..samples.max(1) {
            let key = crate::id::random_id();
            let l = self.inner.nearest_nodes(key, false);
            let ids: Vec<NodeId> = l.closest.iter().map(|c| c.id).collect();
            if let Some(n) = estimate_from_closest(&key, &ids) {
                v.push(n);
            }
        }
        median(&mut v)
    }

    pub fn iterative_find(&self, key: NodeId, want_value: bool) -> Lookup {
        self.inner.iterative_find(key, want_value)
    }

    /// Kündigt `key` (z. B. einen Blob-Hash) bei den k nächsten Nodes an.
    /// Gibt die Zahl erfolgreicher `store`-Aufrufe zurück.
    pub fn announce_verbose(&self, key: NodeId) -> AnnounceReport {
        self.announce_port_verbose(key, self.inner.cfg.peer_port)
    }

    /// Wie `announce_verbose`, aber mit eigenem Port im Eintrag (z. B. der iroh-UDP-Port statt des Blob-Ports).
    pub fn announce_port_verbose(&self, key: NodeId, port: u16) -> AnnounceReport {
        let l = self.inner.nearest_nodes(key, true);
        let mut r = AnnounceReport { closest: l.closest.len(), ..Default::default() };
        let mut jobs: Vec<(SocketAddrV4, Vec<u8>)> = Vec::new();
        for c in &l.closest {
            match l.tokens.get(&c.id) {
                None => r.no_token += 1,
                Some((addr, token)) => {
                    r.with_token += 1;
                    jobs.push((*addr, token.clone()));
                }
            }
        }
        (r.stored, r.first_err) = self.inner.store_all(&jobs, key, port);
        r
    }

    pub fn announce(&self, key: NodeId) -> usize {
        self.announce_verbose(key).stored
    }

    /// Nennen die nächsten Nodes `who` als Anbieter für `key`? `ip` ist seine Adresse, falls bekannt. Fragen muss jemand
    /// anderes: Das Original verschweigt einem Node den eigenen Eintrag.
    pub fn announce_probe(&self, key: NodeId, who: &NodeId, ip: Option<Ipv4Addr>) -> Probe {
        // Reine Knotensuche: Knoten mit Einträgen schicken keine Kontakte mit,
        // eine Wertsuche bräche früh ab und fände nicht die wirklich nächsten.
        let l = self.inner.nearest_nodes(key, false);
        let mut out = Probe::default();
        for c in l.closest.iter().take(10) {
            let ask = |page| self.inner.find_value(c.addr, key, page, None, self.inner.slow_timeout());
            let Ok(first) = ask(None) else { continue };
            out.asked += 1;
            let mut look = |peers: &[CompactPeer]| {
                out.total += peers.len();
                let mut seen = false;
                for p in peers.iter().filter(|p| p.node_id == *who) {
                    if ip.map_or(true, |ip| ip == p.ip) {
                        seen = true;
                    } else if !out.other_ips.contains(&p.ip) {
                        out.other_ips.push(p.ip);
                    }
                }
                seen
            };
            let mut seen = look(&first.peers);
            for page in 1..first.pages.unwrap_or(0).clamp(0, 16) as u32 {
                if seen {
                    break;
                }
                seen = ask(Some(page)).is_ok_and(|more| look(&more.peers));
            }
            out.seen += seen as usize;
        }
        out
    }

    /// Pingt die Seeds und sucht danach die eigene ID, um die Tabelle zu füllen.
    /// Gibt die Zahl der erreichbaren Seeds zurück.
    pub fn bootstrap(&self, seeds: &[SocketAddrV4]) -> usize {
        let ok = self.check_all(seeds).len();
        if ok > 0 {
            self.inner.iterative_find(self.inner.cfg.node_id, false);
        }
        ok
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        self.inner.running.store(false, Ordering::SeqCst);
        self.inner.candidate_ready.notify_all();
        if let Ok(a) = self.inner.sock.local_addr() {
            let ip = if a.ip().is_unspecified() { Ipv4Addr::LOCALHOST.into() } else { a.ip() };
            let _ = self.inner.sock.send_to(b"", SocketAddr::new(ip, a.port()));
        }
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

struct Queried {
    contacts: Vec<ContactInfo>,
    peers: Vec<CompactPeer>,
    token: Option<Vec<u8>>,
}

impl Inner {
    // ------------------------------------------------------------- Empfang

    fn recv_loop(&self) {
        let mut buf = [0u8; 2048];
        while self.running.load(Ordering::SeqCst) {
            match self.sock.recv_from(&mut buf) {
                Ok((n, SocketAddr::V4(src))) => {
                    if let Ok(msg) = decode_message(&buf[..n]) {
                        self.handle_message(msg, src);
                    }
                }
                Ok(_) => {}
                Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {}
                Err(_) => thread::sleep(Duration::from_millis(50)),
            }
            self.maybe_purge();
        }
    }

    fn handle_message(&self, msg: Message, src: SocketAddrV4) {
        match msg {
            Message::Request(req) => self.handle_request(req, src),
            Message::Response(ref r) => self.deliver(r.rpc_id, src, msg.clone()),
            Message::Error(ref e) => self.deliver(e.rpc_id, src, msg.clone()),
        }
    }

    fn deliver(&self, rpc_id: RpcId, src: SocketAddrV4, msg: Message) {
        let mut p = self.pending.lock().unwrap();
        // Nur die Antwort von der Adresse annehmen, an die wir gefragt haben.
        if p.get(&rpc_id).map_or(false, |(addr, _)| *addr == src) {
            if let Some((_, tx)) = p.remove(&rpc_id) {
                let _ = tx.send(msg);
            }
        }
    }

    fn now_ms() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
    }

    fn note_traffic(&self, addr: SocketAddrV4, incoming: bool) {
        let now = Inner::now_ms();
        let mut t = self.traffic.lock().unwrap();
        t.push_back((now, addr, incoming));
        while t.len() > 400 || t.front().map_or(false, |f| now.saturating_sub(f.0) > 60_000) {
            t.pop_front();
        }
    }

    fn send(&self, msg: &Message, to: SocketAddrV4) {
        self.send_by(None, msg, to);
    }

    /// Verschickt über den eigenen Port oder über einen `Sender`.
    fn send_by(&self, by: Option<&Sender>, msg: &Message, to: SocketAddrV4) {
        self.note_traffic(to, false);
        let bytes = encode_message(msg, self.cfg.key_style, self.cfg.protocol_version);
        let _ = by.map_or(&self.sock, |s| &s.sock).send_to(&bytes, to);
    }

    /// Eine Frage samt Kennung des Absenders.
    fn question(&self, by: Option<&Sender>, rpc_id: RpcId, method: Method) -> Message {
        Message::Request(Request { rpc_id, node_id: by.map_or(self.cfg.node_id, |s| s.id), method })
    }

    /// Ein neuer Absender mit der Kennung `id`. `None`: ohne eigene Adressen, dann geht alles über den eigenen Port.
    fn fresh(&self, id: NodeId) -> Option<Arc<Sender>> {
        if !self.cfg.extra_sockets {
            return None;
        }
        let sock = UdpSocket::bind(SocketAddrV4::new(*self.cfg.bind.ip(), 0)).ok()?;
        sock.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
        let s = Arc::new(Sender { sock, id, born: Instant::now() });
        let (me, ear) = (self.me.upgrade()?, s.clone());
        thread::Builder::new().name("dht-absender".into()).stack_size(256 * 1024).spawn(move || me.listen(&ear)).ok()?;
        Some(s)
    }

    /// Der Absender für die nächsten Einträge.
    fn sender(&self) -> Option<Arc<Sender>> {
        self.sender_of(self.cfg.node_id)
    }

    /// Der Absender für Einträge unter der Kennung `id`. Nach `SENDER_USE` tritt ein neuer an seine Stelle.
    fn sender_of(&self, id: NodeId) -> Option<Arc<Sender>> {
        let mut g = self.senders.lock().unwrap();
        if let Some(s) = g.iter().find(|s| s.id == id && s.born.elapsed() <= SENDER_USE) {
            return Some(s.clone());
        }
        g.retain(|s| s.id != id);
        let s = self.fresh(id)?;
        g.push(s.clone());
        Some(s)
    }

    /// Nimmt die Bestätigungen eines Absenders entgegen, Fragen überhört er. Wer unseren eigenen Port kennt, bestätigt dorthin,
    /// deshalb liegen die offenen Anfragen für beide an einer Stelle.
    fn listen(&self, s: &Sender) {
        let mut buf = [0u8; 2048];
        while self.running.load(Ordering::Relaxed) && s.born.elapsed() < SENDER_USE + Duration::from_secs(60) {
            match s.sock.recv_from(&mut buf) {
                Ok((n, SocketAddr::V4(src))) => match decode_message(&buf[..n]) {
                    Ok(Message::Request(_)) | Err(_) => {}
                    Ok(m) => self.handle_message(m, src),
                },
                Err(e) if !matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => thread::sleep(Duration::from_millis(50)),
                _ => {}
            }
        }
        self.senders.lock().unwrap().retain(|x| !std::ptr::eq(&**x, s));
    }

    fn reply(&self, req: &Request, result: Value) -> Message {
        Message::Response(Response { rpc_id: req.rpc_id, node_id: self.cfg.node_id, result })
    }

    fn error(&self, req: &Request, exception: &str, text: &str) -> Message {
        Message::Error(ErrorMsg {
            rpc_id: req.rpc_id,
            node_id: self.cfg.node_id,
            exception: exception.as_bytes().to_vec(),
            message: text.as_bytes().to_vec(),
        })
    }

    fn contacts_value(&self, key: &NodeId, requester: &NodeId, asker: Ipv4Addr, n: usize) -> Value {
        let list = self.routing.lock().unwrap().closest(key, usize::MAX, Some(requester));
        let fit = list.iter().filter(|c| presentable(*c.addr.ip(), c.addr.port(), asker));
        Value::List(fit.take(n).map(|c| contact_value(&c.id, c.addr)).collect())
    }

    /// Alle nicht abgelaufenen Peers zu `key`, deterministisch nach Node-ID sortiert. `asker`: nur, was man ihm nennen darf.
    fn peers_for(&self, key: &NodeId, asker: Option<Ipv4Addr>) -> Vec<CompactPeer> {
        let ttl = self.cfg.data_expiration;
        let mut st = self.store.lock().unwrap();
        let mut gone: Vec<Ipv4Addr> = Vec::new();
        let Some(list) = st.map.get_mut(key) else {
            return Vec::new();
        };
        list.retain(|p| {
            let keep = p.stored_at.elapsed() < ttl;
            if !keep {
                gone.push(p.ip);
            }
            keep
        });
        let mut out: Vec<CompactPeer> = list
            .iter()
            .filter(|p| asker.map_or(true, |a| presentable(p.ip, p.tcp_port, a)))
            .map(|p| CompactPeer { ip: p.ip, tcp_port: p.tcp_port, node_id: p.node_id })
            .collect();
        for ip in gone {
            st.dec(ip, 1);
        }
        out.sort_by(|a, b| a.node_id.cmp(&b.node_id));
        out
    }

    /// `true`, wenn diese IP gerade zu viele Anfragen schickt.
    fn rate_limited(&self, ip: Ipv4Addr) -> bool {
        let mut m = self.limits.lock().unwrap();
        if m.len() > 5000 {
            m.retain(|_, (t, _)| t.elapsed() < Duration::from_secs(2));
        }
        let e = m.entry(ip).or_insert((Instant::now(), 0));
        if e.0.elapsed() >= Duration::from_secs(1) {
            *e = (Instant::now(), 0);
        }
        e.1 += 1;
        e.1 > MAX_REQ_PER_SEC
    }

    /// Bekannte Kontakte werden aufgefrischt. Unbekannte (oder mit neuer
    /// Adresse) wandern in die Warteschlange und kommen erst nach einem Ping
    /// in die Tabelle, denn UDP-Absender lassen sich fälschen.
    fn note_contact(&self, id: NodeId, addr: SocketAddrV4) {
        let (listed, silent) = {
            let d = self.dir.lock().unwrap();
            (d.nodes.get(&addr).is_some_and(|n| n.0 == id), d.dead.get(&addr).is_some_and(|t| t.elapsed() < direct::DEAD_FOR))
        };
        if listed || self.routing.lock().unwrap().knows(&id, &addr) {
            self.routing.lock().unwrap().add(Contact { id, addr });
            return;
        }
        if silent && self.stranger.is_some() {
            return; // hat einem Fremden gerade erst nicht geantwortet
        }
        let mut q = self.candidates.lock().unwrap();
        if q.len() < MAX_CANDIDATES && !q.iter().any(|(i, a)| *i == id && *a == addr) {
            q.push_back((id, addr));
            self.candidate_ready.notify_one();
        }
    }

    fn verify_loop(&self) {
        while self.running.load(Ordering::SeqCst) {
            {
                let q = self.candidates.lock().unwrap();
                if q.is_empty() && self.candidate_ready.wait_timeout(q, Duration::from_secs(5)).unwrap().0.is_empty() {
                    continue;
                }
            }
            // Kurz warten, bis unsere Antwort beim neuen Kontakt ist: Käme der Ping vorher an, kennte er uns noch nicht und
            // pingte seinerseits zurück.
            thread::sleep(Duration::from_millis(200));
            let next = || self.candidates.lock().unwrap().drain(..).map(|c| c.1).collect::<Vec<_>>();
            self.check_all(&next(), true, next);
        }
    }

    fn maybe_purge(&self) {
        let mut last = self.last_purge.lock().unwrap();
        if last.elapsed() >= PURGE_EVERY {
            *last = Instant::now();
            drop(last);
            let ttl = self.cfg.data_expiration;
            self.store.lock().unwrap().purge(ttl);
        }
    }

    fn handle_request(&self, req: Request, src: SocketAddrV4) {
        if self.cfg.quiet || self.rate_limited(*src.ip()) {
            return;
        }
        self.note_traffic(src, true);
        self.note_contact(req.node_id, src);
        let out = match &req.method {
            Method::Ping => self.reply(&req, Value::bytes("pong")),
            Method::FindNode { key } => {
                let v = self.contacts_value(key, &req.node_id, *src.ip(), FIND_NODE_CONTACTS);
                self.reply(&req, v)
            }
            Method::FindValue { key, page } => {
                let peers = self.peers_for(key, Some(*src.ip()));
                let pages = peers.chunks(PEERS_PER_PAGE).count() as i64;
                let mut d: BTreeMap<Vec<u8>, Value> = BTreeMap::new();
                d.insert(b"protocolVersion".to_vec(), Value::Int(PROTOCOL_VERSION));
                d.insert(b"token".to_vec(), Value::Bytes(self.tokens.generate(*src.ip())));
                d.insert(b"p".to_vec(), Value::Int(pages));
                if peers.is_empty() {
                    d.insert(b"contacts".to_vec(), self.contacts_value(key, &req.node_id, *src.ip(), FIND_VALUE_CONTACTS));
                } else {
                    let idx = page.unwrap_or(0) as usize;
                    let chunk: Vec<Value> = peers
                        .chunks(PEERS_PER_PAGE)
                        .nth(idx)
                        .unwrap_or(&[])
                        .iter()
                        .map(|p| Value::bytes(p.to_bytes()))
                        .collect();
                    d.insert(key.to_vec(), Value::List(chunk));
                }
                self.reply(&req, Value::Dict(d))
            }
            Method::Store { key, token, port, publisher: _, age: _ } => {
                if !self.tokens.verify(*src.ip(), token) {
                    self.error(&req, "ValueError", "Invalid token")
                } else {
                    let ok = self.store.lock().unwrap().insert(
                        *key,
                        StoredPeer {
                            ip: *src.ip(),
                            tcp_port: *port,
                            node_id: req.node_id,
                            stored_at: Instant::now(),
                        },
                    );
                    if ok {
                        self.reply(&req, Value::bytes("OK"))
                    } else {
                        self.error(&req, "ValueError", "Store voll")
                    }
                }
            }
            Method::Unknown(_) => self.error(&req, "ValueError", "Unknown method"),
        };
        self.send(&out, src);
    }

    // -------------------------------------------------------------- Client

    /// Volle Wartezeit (langsame, alte Knoten antworten oft erst nach mehreren Sekunden).
    fn slow_timeout(&self) -> Duration {
        self.cfg.rpc_timeout.max(SLOW_TIMEOUT)
    }

    fn request(&self, addr: SocketAddrV4, method: Method) -> Result<Response, RpcError> {
        self.request_cut(addr, method, None, self.slow_timeout())
    }

    /// Wie `request`, gibt aber vorzeitig auf (Timeout), sobald `cut` gesetzt wird.
    fn request_cut(&self, addr: SocketAddrV4, method: Method, cut: Option<&AtomicBool>, to: Duration) -> Result<Response, RpcError> {
        let rpc_id: RpcId = random_bytes::<RPC_ID_LEN>();
        let (tx, rx) = mpsc::channel();
        self.pending.lock().unwrap().insert(rpc_id, (addr, tx));
        let msg = Message::Request(Request { rpc_id, node_id: self.cfg.node_id, method });
        let bytes = encode_message(&msg, self.cfg.key_style, self.cfg.protocol_version);
        debug_assert!(bytes.len() <= MAX_DATAGRAM);
        self.note_traffic(addr, false);
        if let Err(e) = self.sock.send_to(&bytes, addr) {
            self.pending.lock().unwrap().remove(&rpc_id);
            return Err(RpcError::Io(e));
        }
        let t_end = Instant::now() + to;
        let got = loop {
            let left = t_end.saturating_duration_since(Instant::now());
            if left.is_zero() || cut.map(|c| c.load(Ordering::Relaxed)).unwrap_or(false) {
                break Err(mpsc::RecvTimeoutError::Timeout);
            }
            match rx.recv_timeout(left.min(Duration::from_millis(40))) {
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                other => break other,
            }
        };
        self.pending.lock().unwrap().remove(&rpc_id);
        match got {
            Ok(Message::Response(r)) => {
                self.alive(r.node_id, addr);
                Ok(r)
            }
            Ok(Message::Error(e)) => Err(RpcError::Remote(e)),
            Ok(_) => Err(RpcError::Malformed("unerwarteter Nachrichtentyp")),
            Err(_) => Err(RpcError::Timeout),
        }
    }

    /// Merkt einen Fehlschlag; erst nach `MAX_STRIKES` in Folge wird der Kontakt entfernt.
    fn strike(&self, id: &NodeId) {
        let gone = {
            let mut m = self.strikes.lock().unwrap();
            let n = m.entry(*id).or_insert(0);
            *n += 1;
            if *n >= MAX_STRIKES {
                m.remove(id);
                true
            } else {
                false
            }
        };
        if gone {
            self.routing.lock().unwrap().remove(id);
        }
    }

    fn ping(&self, addr: SocketAddrV4) -> Result<NodeId, RpcError> {
        let r = self.request(addr, Method::Ping)?;
        if r.is_pong() {
            Ok(r.node_id)
        } else {
            Err(RpcError::Malformed("kein pong"))
        }
    }

    fn find_node(&self, addr: SocketAddrV4, key: NodeId, cut: Option<&AtomicBool>, to: Duration) -> Result<Vec<ContactInfo>, RpcError> {
        self.request_cut(addr, Method::FindNode { key }, cut, to)?
            .contacts()
            .ok_or(RpcError::Malformed("findNode-Antwort ist keine Liste"))
    }

    fn find_value(&self, addr: SocketAddrV4, key: NodeId, page: Option<u32>, cut: Option<&AtomicBool>, to: Duration) -> Result<FindValue, RpcError> {
        self.request_cut(addr, Method::FindValue { key, page }, cut, to)?
            .find_value()
            .ok_or(RpcError::Malformed("findValue-Antwort ist kein Dictionary"))
    }

    fn store(&self, addr: SocketAddrV4, key: NodeId, token: Vec<u8>) -> Result<(), RpcError> {
        let entry = Method::Store { key, token, port: self.cfg.peer_port, publisher: self.cfg.node_id, age: 0 };
        if self.request(addr, entry)?.is_ok() {
            Ok(())
        } else {
            Err(RpcError::Malformed("store nicht mit OK beantwortet"))
        }
    }

    fn query(&self, c: Contact, key: NodeId, want_value: bool, cut: Option<&AtomicBool>, to: Duration) -> Result<Queried, RpcError> {
        if !want_value {
            let contacts = self.find_node(c.addr, key, cut, to)?;
            return Ok(Queried { contacts, peers: Vec::new(), token: None });
        }
        let first = self.find_value(c.addr, key, None, cut, to)?;
        let mut peers = first.peers.clone();
        let pages = first.pages.unwrap_or(0).clamp(0, 16) as u32;
        for p in 1..pages {
            // Seitenindex 0-basiert angenommen (Seite 0 kam ohne "p"-Argument).
            if let Ok(more) = self.find_value(c.addr, key, Some(p), cut, to) {
                peers.extend(more.peers);
            }
        }
        Ok(Queried { contacts: first.contacts, peers, token: first.token })
    }

    /// Gründlicher Durchlauf ohne Abkürzung: nötig, wo die wirklich nächsten Knoten zählen
    /// (Ankündigen und Prüfen), denn die schnelle Suche lässt langsame Knoten aus.
    fn iterative_find_thorough(&self, key: NodeId, want_value: bool) -> Lookup {
        self.iterative_find_mode(key, want_value, false, false)
    }

    /// Die nächsten Nodes zu `key` (mit `tokens` samt Token zum Eintragen): mit der Liste aller Nodes in einer Runde,
    /// sonst gründlich gesucht.
    fn nearest_nodes(&self, key: NodeId, tokens: bool) -> Lookup {
        match self.find_direct(key, false) {
            Some(l) if l.closest.len() >= self.cfg.bucket_size => l,
            _ => self.iterative_find_thorough(key, tokens),
        }
    }

    /// Erst schnell (kurze Wartezeit, weiter bei Teilantworten). Liefert das zu wenig, folgt ein
    /// gründlicher Durchlauf mit voller Wartezeit, damit langsame alte Knoten nicht verloren gehen.
    fn iterative_find(&self, key: NodeId, want_value: bool) -> Lookup {
        let fast = self.iterative_find_mode(key, want_value, true, false);
        let thin = fast.closest.len() < self.cfg.bucket_size.min(4) || (want_value && fast.peers.is_empty());
        if !thin {
            return fast;
        }
        let mut slow = self.iterative_find_mode(key, want_value, false, false);
        for p in fast.peers {
            if !slow.peers.iter().any(|q| q.to_bytes() == p.to_bytes()) {
                slow.peers.push(p);
            }
        }
        for (id, t) in fast.tokens {
            slow.tokens.entry(id).or_insert(t);
        }
        slow
    }

    /// `stop`: Die Runde mit dem ersten Treffer ist die letzte.
    fn iterative_find_mode(&self, key: NodeId, want_value: bool, fast: bool, stop: bool) -> Lookup {
        let to = if fast { self.cfg.rpc_timeout } else { self.slow_timeout() };
        #[derive(PartialEq, Clone, Copy)]
        enum St {
            New,
            Done,
            Failed,
        }
        let own = self.cfg.node_id;
        let k = self.cfg.bucket_size;
        let mut cand: Vec<(Contact, St)> = self
            .routing
            .lock()
            .unwrap()
            .closest(&key, k, None)
            .into_iter()
            .map(|c| (c, St::New))
            .collect();
        let mut out = Lookup::default();
        let mut seen: HashSet<[u8; 54]> = HashSet::new();
        let mut hops: Vec<(NodeId, SocketAddrV4, bool)> = Vec::new();

        for _round in 0..32 {
            cand.sort_by(|a, b| cmp_distance(&key, &a.0.id, &b.0.id));
            let batch: Vec<usize> = cand
                .iter()
                .enumerate()
                .filter(|(_, (_, s))| *s != St::Failed)
                .take(k)
                .filter(|(_, (_, s))| *s == St::New)
                .map(|(i, _)| i)
                .take(self.cfg.alpha)
                .collect();
            if batch.is_empty() {
                break;
            }
            let cut = AtomicBool::new(false);
            let results: Vec<Result<Queried, RpcError>> = thread::scope(|s| {
                let (tx, rx) = mpsc::channel::<()>();
                let hs: Vec<_> = batch
                    .iter()
                    .map(|&i| {
                        let c = cand[i].0;
                        let tx = tx.clone();
                        let cut = &cut;
                        s.spawn(move || {
                            let r = self.query(c, key, want_value, Some(cut), to);
                            let _ = tx.send(());
                            r
                        })
                    })
                    .collect();
                drop(tx);
                // weiter, sobald QUORUM Antworten da sind; die Übrigen bekommen nur kurz Nachfrist
                let need = if fast { QUORUM.min(batch.len()) } else { batch.len() };
                let mut got = 0;
                while got < need {
                    if rx.recv().is_err() {
                        break;
                    }
                    got += 1;
                }
                let end = Instant::now() + if fast { GRACE } else { Duration::ZERO };
                while got < batch.len() {
                    if rx.recv_timeout(end.saturating_duration_since(Instant::now())).is_err() {
                        break;
                    }
                    got += 1;
                }
                cut.store(true, Ordering::Relaxed);
                hs.into_iter().map(|h| h.join().expect("Abfrage-Thread")).collect()
            });
            for (&i, res) in batch.iter().zip(results) {
                match res {
                    Ok(q) => {
                        cand[i].1 = St::Done;
                        hops.push((cand[i].0.id, cand[i].0.addr, true));
                        let from = cand[i].0;
                        for ci in q.contacts {
                            if ci.id != own
                                && ci.addr.port() != 0
                                && !ci.addr.ip().is_unspecified()
                                && !cand.iter().any(|(c, _)| c.id == ci.id)
                            {
                                cand.push((Contact { id: ci.id, addr: ci.addr }, St::New));
                            }
                        }
                        for p in q.peers {
                            if seen.insert(p.to_bytes()) {
                                out.peers.push(p);
                            }
                        }
                        if let Some(t) = q.token {
                            out.tokens.insert(from.id, (from.addr, t));
                        }
                    }
                    Err(_) => {
                        cand[i].1 = St::Failed;
                        hops.push((cand[i].0.id, cand[i].0.addr, false));
                        // nur nach vollem Durchlauf zählt ein Fehlschlag; kurze Wartezeit ist kein Beweis
                        if !fast {
                            self.strike(&cand[i].0.id);
                        }
                    }
                }
            }
            if stop && !out.peers.is_empty() {
                break;
            }
        }
        cand.sort_by(|a, b| cmp_distance(&key, &a.0.id, &b.0.id));
        out.closest = cand.iter().filter(|(_, s)| *s == St::Done).take(k).map(|(c, _)| *c).collect();
        self.trace(key, hops, want_value);
        out
    }

    /// Suchweg für die Netz-Ansicht merken.
    fn trace(&self, key: NodeId, mut hops: Vec<(NodeId, SocketAddrV4, bool)>, value: bool) {
        if hops.is_empty() {
            return;
        }
        hops.truncate(48);
        let mut t = self.traces.lock().unwrap();
        t.push_back(TraceRec { at_ms: Inner::now_ms(), key, hops, value });
        while t.len() > 16 {
            t.pop_front();
        }
    }
}

/// Adressen, die im Internet gelten (dieselbe Liste wie `is_valid_public_ipv4` im Original).
fn public(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(matches!(a, 0 | 10 | 127 | 224..=255)
        || matches!((a, b), (100, 64..=127) | (169, 254) | (172, 16..=31) | (192, 168) | (198, 18 | 19))
        || matches!((a, b, c), (192, 0, 0 | 2) | (192, 88, 99) | (198, 51, 100) | (203, 0, 113)))
}

/// Darf man dem Fragenden diese Adresse nennen? Das Original verwirft Ports unter 1024 und Adressen aus Heimnetzen und wertet
/// die Antwort als Fehlverhalten dessen, der sie gibt. Wer selbst im Heimnetz sitzt, bekommt sie.
fn presentable(ip: Ipv4Addr, port: u16, asker: Ipv4Addr) -> bool {
    port >= 1024 && (public(ip) || !public(asker))
}

/// Schätzung aus den (antwortenden) nächsten Nodes eines Schlüssels. Braucht mindestens 4.
pub fn estimate_from_closest(key: &NodeId, ids: &[NodeId]) -> Option<f64> {
    if ids.len() < 4 {
        return None;
    }
    let mut d: Vec<NodeId> = ids.iter().map(|i| crate::id::xor(key, i)).collect();
    d.sort();
    let k = d.len().min(8);
    let far = d[k - 1];
    let top = u64::from_be_bytes([far[0], far[1], far[2], far[3], far[4], far[5], far[6], far[7]]);
    if top == 0 {
        return None;
    }
    let f = top as f64 / 18446744073709551616.0;
    Some((k as f64 / f - 1.0).max(k as f64))
}

fn median(v: &mut Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Some(v[v.len() / 2])
}

#[cfg(test)]
mod size_tests {
    use super::*;

    #[test]
    fn schaetzung_trifft_die_netzgroesse() {
        for n in [300usize, 3000, 20000] {
            let ids: Vec<NodeId> = (0..n).map(|_| crate::id::random_id()).collect();
            let mut est: Vec<f64> = Vec::new();
            for _ in 0..41 {
                let key = crate::id::random_id();
                let mut near = ids.clone();
                near.sort_by(|a, b| cmp_distance(&key, a, b));
                near.truncate(8);
                est.push(estimate_from_closest(&key, &near).unwrap());
            }
            let m = median(&mut est).unwrap();
            assert!(m > n as f64 * 0.6 && m < n as f64 * 1.6, "n={n} geschätzt {m}");
        }
    }

    #[test]
    fn zu_wenige_knoten_ergeben_keine_schaetzung() {
        let key = crate::id::random_id();
        assert!(estimate_from_closest(&key, &[crate::id::random_id(); 3]).is_none());
    }
}

#[cfg(test)]
mod store_tests {
    use super::*;

    #[test]
    fn nur_brauchbare_adressen_werden_genannt() {
        let ip = |s: &str| s.parse::<Ipv4Addr>().unwrap();
        for p in ["8.8.8.8", "169.253.1.1", "172.32.0.1", "100.128.0.1", "192.0.1.1", "198.20.0.1"] {
            assert!(public(ip(p)), "{p}");
        }
        for p in ["10.1.1.1", "127.0.0.1", "192.168.1.5", "172.16.0.1", "100.64.0.1", "169.254.1.1", "0.0.0.0", "224.0.0.1", "250.1.1.1", "192.88.99.1", "203.0.113.9"] {
            assert!(!public(ip(p)), "{p}");
        }
        assert!(presentable(ip("8.8.8.8"), 4444, ip("9.9.9.9")));
        assert!(!presentable(ip("8.8.8.8"), 80, ip("9.9.9.9")), "das Original verwirft Ports unter 1024");
        assert!(!presentable(ip("192.168.1.5"), 4444, ip("9.9.9.9")), "das Heimnetz geht Fremde nichts an");
        assert!(presentable(ip("192.168.1.5"), 4444, ip("192.168.1.9")));
    }

    fn peer(ip: [u8; 4], id: u8) -> StoredPeer {
        StoredPeer { ip: Ipv4Addr::from(ip), tcp_port: 4444, node_id: [id; 48], stored_at: Instant::now() }
    }

    #[test]
    fn pro_hash_wird_der_aelteste_verdraengt() {
        let mut st = StoreState::default();
        let key = [9u8; 48];
        for i in 0..(MAX_PEERS_PER_KEY + 10) {
            let mut id = [0u8; 48];
            id[..4].copy_from_slice(&(i as u32).to_be_bytes());
            let p = StoredPeer {
                ip: Ipv4Addr::new(10, 0, (i / 250) as u8, (i % 250) as u8),
                tcp_port: 4444,
                node_id: id,
                stored_at: Instant::now(),
            };
            assert!(st.insert(key, p));
        }
        assert_eq!(st.map[&key].len(), MAX_PEERS_PER_KEY);
        assert_eq!(st.total, MAX_PEERS_PER_KEY);
        assert_eq!(st.per_ip.values().sum::<usize>(), MAX_PEERS_PER_KEY);
    }

    #[test]
    fn gleiche_node_id_ersetzt_statt_zu_verdoppeln() {
        let mut st = StoreState::default();
        let key = [1u8; 48];
        assert!(st.insert(key, peer([1, 2, 3, 4], 7)));
        assert!(st.insert(key, peer([1, 2, 3, 4], 7)));
        assert_eq!(st.total, 1);
        assert_eq!(st.map[&key].len(), 1);
    }

    #[test]
    fn eine_ip_darf_den_store_nicht_fuellen() {
        let mut st = StoreState::default();
        let mut accepted = 0usize;
        for i in 0..(MAX_ENTRIES_PER_IP + 50) {
            let mut key = [0u8; 48];
            key[..4].copy_from_slice(&(i as u32).to_be_bytes());
            if st.insert(key, peer([6, 6, 6, 6], 1)) {
                accepted += 1;
            }
        }
        assert_eq!(accepted, MAX_ENTRIES_PER_IP);
        // eine andere IP ist davon nicht betroffen
        assert!(st.insert([255u8; 48], peer([7, 7, 7, 7], 1)));
    }

    #[test]
    fn abgelaufene_eintraege_werden_ohne_abfrage_entfernt() {
        let mut st = StoreState::default();
        assert!(st.insert([1u8; 48], peer([1, 1, 1, 1], 1)));
        assert!(st.insert([2u8; 48], peer([2, 2, 2, 2], 2)));
        std::thread::sleep(Duration::from_millis(30));
        st.purge(Duration::from_millis(10));
        assert_eq!(st.total, 0);
        assert!(st.map.is_empty());
        assert!(st.per_ip.is_empty());
    }
}
