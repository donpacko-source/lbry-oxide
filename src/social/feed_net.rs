//! Feed im Netz: ein iroh-gossip-Thema je Kanal. Der Feed nutzt den einen iroh-Endpunkt des Nodes
//! (gleiche ID und gleicher UDP-Port wie die Brücke bzw. der Seeder, siehe bridge_iroh.rs). Aus, solange
//! die Einstellung `feed` auf 0 steht.
//!
//! Themen: eigene Kanäle der Wallet und die Abos (`subscriptions.txt`), höchstens MAX_TOPICS gleichzeitig.
//! Neue Nachbarn bekommen die letzten Beiträge des Kanals nachgereicht (alles wird beim Annehmen geprüft und
//! doppelte fallen weg). Erste Kontaktpunkte: Einstellung `feed_peers` (ID oder ID@IP:PORT, durch Komma getrennt)
//! und die eingetragene Brücke `bridge_id`, dazu gefundene Feed-Nodes und Brücken. Leute mit demselben Thema: feed_meet.rs.

use bytes::Bytes;
use iroh::{address_lookup::memory::MemoryLookup, Endpoint, EndpointAddr, EndpointId};
use iroh_gossip::{Event, Gossip, GossipSender, TopicId};
use n0_future::StreamExt;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

pub const MAX_TOPICS: usize = 20;
const CATCHUP: usize = 20;

pub struct Status {
    pub running: bool,
    pub id: String,
    pub topics: Vec<(String, usize)>,
    pub received: u64,
    pub rejected: u64,
    pub last_error: String,
}

static STATUS: Mutex<Status> = Mutex::new(Status { running: false, id: String::new(), topics: Vec::new(), received: 0, rejected: 0, last_error: String::new() });
/// Aktuelle Nachbarn je Thema (Kanal-ID -> Endpunkt-IDs), für den Zustellzähler.
static NB: Mutex<Option<HashMap<String, std::collections::HashSet<String>>>> = Mutex::new(None);

fn nb_set(ch: &str, id: &str, up: bool) {
    let mut g = NB.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    if up {
        m.entry(ch.to_string()).or_default().insert(id.to_string());
    } else if let Some(s) = m.get_mut(ch) {
        s.remove(id);
    }
}

fn nb_clear(ch: &str) {
    if let Some(m) = NB.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        m.remove(ch);
    }
}

pub fn nb_of(ch: &str) -> Vec<String> {
    NB.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(ch)).map(|s| s.iter().cloned().collect()).unwrap_or_default()
}

static EP: Mutex<Option<(Endpoint, tokio::runtime::Handle)>> = Mutex::new(None);

/// Endpunkt und Laufzeit des Feeds (für das Holen von Bildern), solange der Feed läuft.
pub fn endpoint_and_handle() -> Option<(Endpoint, tokio::runtime::Handle)> {
    EP.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Eigene iroh-ID (Hex), solange der Feed läuft.
pub fn endpoint_id() -> Option<String> {
    endpoint_and_handle().map(|(ep, _)| ep.id().to_string())
}

/// Alle aktuellen Nachbarn über alle Themen (ohne Doppelte).
/// Anzahl der Nachbarn in einem Thema.
pub fn neighbors_of(key: &str) -> usize {
    nb_of(key).len()
}

pub fn all_neighbors() -> Vec<String> {
    let g = NB.lock().unwrap_or_else(|e| e.into_inner());
    let mut v: Vec<String> = g.as_ref().map(|m| m.values().flat_map(|s| s.iter().cloned()).collect()).unwrap_or_default();
    v.sort();
    v.dedup();
    v
}

/// Auf Zeit geöffnete Themen (Video "v:<Claim-ID>", Live-Raum "l:<Sitzung>", Kanal, dem man geantwortet hat) mit Ablaufzeit: höchstens
/// MAX_VIDEOS gleichzeitig, je 30 Minuten ab dem letzten Öffnen.
static VIDEOS: Mutex<Vec<(String, std::time::Instant)>> = Mutex::new(Vec::new());
pub const MAX_VIDEOS: usize = 6;
const VIDEO_TTL: Duration = Duration::from_secs(1800);

fn video_keys() -> Vec<String> {
    let mut g = VIDEOS.lock().unwrap_or_else(|e| e.into_inner());
    g.retain(|(_, t)| t.elapsed() < VIDEO_TTL);
    g.iter().map(|(k, _)| k.clone()).collect()
}

/// Diskussion zu einem Video betreten (nur auf ausdrücklichen Wunsch, denn Nachbarn sehen, dass man dieses Thema verfolgt).
/// Gibt false zurück, wenn der Feed nicht läuft oder die Claim-ID ungültig ist.
pub fn open_video(vid: &str) -> bool {
    let vid = vid.trim().to_ascii_lowercase();
    if !crate::subs::is_hex40(&vid) {
        return false;
    }
    open_key(format!("v:{vid}"))
}

/// Raum eines Live-Streams ("l:<Sitzung>") betreten: Chat und anonyme Zuschauerzahl.
pub fn open_live(sess: &str) -> bool {
    let sess = sess.trim().to_ascii_lowercase();
    if sess.len() != 64 || !sess.bytes().all(|b| b.is_ascii_hexdigit()) {
        return false;
    }
    open_key(format!("l:{sess}"))
}

fn open_key(key: String) -> bool {
    if !enabled() {
        return false;
    }
    {
        let mut g = VIDEOS.lock().unwrap_or_else(|e| e.into_inner());
        g.retain(|(_, t)| t.elapsed() < VIDEO_TTL);
        match g.iter_mut().find(|(k, _)| *k == key) {
            Some(e) => e.1 = std::time::Instant::now(),
            None => {
                if g.len() >= MAX_VIDEOS {
                    g.remove(0); // das älteste verlassen
                }
                g.push((key.clone(), std::time::Instant::now()));
            }
        }
    }
    publish(&key, ""); // leere Zeile = nur das Thema öffnen
    true
}

/// Themen, denen der Node gerade beigetreten ist.
static JOINED: Mutex<Vec<String>> = Mutex::new(Vec::new());
static OWN: Mutex<Option<(String, u16)>> = Mutex::new(None);
static MEM: Mutex<Option<MemoryLookup>> = Mutex::new(None);
/// Suchen in Folge ohne einen einzigen Nachbarn.
static LONELY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Gefundene Einstiegspunkte (`ID@IP:PORT`) mit Zeitpunkt der letzten Suche.
static ENTRIES: Mutex<(Vec<String>, Option<std::time::Instant>)> = Mutex::new((Vec::new(), None));
static OUT: Mutex<Option<tokio::sync::mpsc::UnboundedSender<(String, String)>>> = Mutex::new(None);

pub fn status_json() -> String {
    // zuerst die Nachbarn holen (eigene Sperre), dann erst den Status sperren: so warten beide Sperren nie gegenseitig
    let nb_all = all_neighbors();
    let s = STATUS.lock().unwrap_or_else(|e| e.into_inner());
    let t: Vec<String> = s.topics.iter().filter(|(c, _)| !c.starts_with("v:") && !c.starts_with("l:")).map(|(c, n)| format!("{{\"ch\":{},\"neighbors\":{}}}", crate::hub::jstr(c), n)).collect();
    let vt: Vec<String> = s.topics.iter().filter_map(|(c, n)| c.strip_prefix("v:").map(|v| format!("{{\"vid\":{},\"neighbors\":{}}}", crate::hub::jstr(v), n))).collect();
    // Verschiedene Nachbarn (jeder nur einmal, auch wenn er in mehreren Themen sitzt); nur die ersten 8 Zeichen der ID
    let short = |x: &str| x.chars().take(8).collect::<String>();
    let nb: Vec<String> = nb_all.iter().map(|x| crate::hub::jstr(&short(x))).collect();
    let me = crate::hub::jstr(&short(&s.id));
    format!(
        "{{\"ok\":true,\"enabled\":{},\"running\":{},\"id\":{},\"nb_total\":{},\"entries\":{},\"listed\":{},\"nb\":[{}],\"me\":{},\"topics\":[{}],\"videos\":[{}],\"received\":{},\"rejected\":{},\"error\":{}}}",
        enabled(),
        s.running,
        crate::hub::jstr(&s.id),
        nb_all.len(),
        ENTRIES.lock().unwrap_or_else(|e| e.into_inner()).0.len(),
        crate::feed_meet::listed(),
        nb.join(","),
        me,
        t.join(","),
        vt.join(","),
        s.received,
        s.rejected,
        crate::hub::jstr(&s.last_error)
    )
}

/// Beigetretenes Thema zu einer Themen-Kennung (SHA-256 hex, wie sie im Netz steht).
pub fn topic_key(topic: &str) -> Option<String> {
    let g = JOINED.lock().unwrap_or_else(|e| e.into_inner());
    g.iter().find(|k| crate::claim::to_hex(&crate::feed::topic_bytes(k)) == topic).cloned()
}

/// Feed-ID und UDP-Port dieses Nodes, sobald der Feed läuft. Die Brücke nennt sie im Hello (Einstieg für andere).
pub fn own_entry() -> Option<(String, u16)> {
    OWN.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn enabled() -> bool {
    !crate::anon::on() && crate::settings::get("feed").map(|v| v == "1").unwrap_or(false)
}

/// Eigenen Beitrag ins Netz geben (Kanal-ID, Zeile). Kein Fehler, wenn das Netz aus ist: er liegt dann nur lokal.
pub fn publish(ch: &str, line: &str) {
    if let Some(tx) = OUT.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = tx.send((ch.to_string(), line.to_string()));
    }
}

/// Eigenen Beitrag an alle geben, die er angeht: das Thema des Kanals, das Video, den Kanal, auf dessen Beitrag er sich bezieht, und die
/// Erwähnten.
pub fn deliver(p: &crate::feed::Post) {
    let line = crate::feed::to_line(p);
    let known = wanted_channels();
    let to = move |key: &str, line: &str| {
        // Ein Thema, dem der Node sonst nicht folgt, betritt er für eine halbe Stunde. Findet sich dort erst später jemand, bekommt er den
        // Beitrag beim Nachreichen.
        if !known.iter().any(|k| k == key) {
            open_key(key.to_string());
        }
        publish(key, line);
    };
    let keys = crate::feed::with_store(|s| s.audience(p));
    for k in &keys {
        to(k, &line);
    }
    let names: Vec<String> = if p.kind == "del" { Vec::new() } else { crate::feed::mentioned(&p.text).into_iter().take(3).collect() };
    if names.is_empty() || !enabled() {
        return;
    }
    // Der Name allein reicht nicht, das Thema heißt nach der Kanal-ID: zuerst bekannte Kanäle, sonst fragt der Node den Suchserver
    crate::thr::spawn(move || {
        for n in names {
            let mut ids = crate::feed::with_store(|s| s.named(&n));
            ids.extend(crate::subs::parse(&std::fs::read_to_string("subscriptions.txt").unwrap_or_default()).into_iter().filter(|s| s.name.trim_start_matches('@').to_lowercase() == n).map(|s| s.id));
            if ids.is_empty() {
                ids.extend(crate::hub::resolve(&format!("@{n}")).ok().and_then(|a| a.items.into_iter().find(|r| r.info.kind == "channel")).map(|r| r.claim_id.to_ascii_lowercase()));
            }
            ids.sort();
            ids.dedup();
            for id in ids.iter().filter(|i| crate::subs::is_hex40(i) && !keys.contains(i)).take(3) {
                to(id, &line);
            }
        }
    });
}

fn set_err(e: &str) {
    STATUS.lock().unwrap_or_else(|x| x.into_inner()).last_error = e.chars().take(200).collect();
}

/// Kanäle, deren Beiträge wir verfolgen: eigene und Abos.
pub fn wanted_channels() -> Vec<String> {
    let mut v: Vec<String> = own_channel_ids();
    for s in crate::subs::parse(&std::fs::read_to_string("subscriptions.txt").unwrap_or_default()) {
        v.push(s.id);
    }
    v.extend(crate::settings::get("feed_follow").unwrap_or_default().split(|c: char| c == ',' || c.is_whitespace()).filter(|x| crate::subs::is_hex40(x)).map(|x| x.to_string()));
    v.extend(crate::settings::get("mod_follow").unwrap_or_default().split(|c: char| c == ',' || c.is_whitespace()).filter(|x| crate::subs::is_hex40(x)).map(|x| x.to_string()));
    let mut seen = std::collections::HashSet::new();
    v.retain(|c| seen.insert(c.to_ascii_lowercase()));
    v.into_iter().map(|c| c.to_ascii_lowercase()).take(MAX_TOPICS).collect()
}

/// Themen, denen der Node gerade beitritt: verfolgte Kanäle (höchstens MAX_TOPICS - MAX_VIDEOS) und offene Video-Themen.
fn wanted_topics() -> Vec<String> {
    let mut v: Vec<String> = wanted_channels().into_iter().take(MAX_TOPICS - MAX_VIDEOS).collect();
    v.extend(video_keys());
    if crate::market::wanted() {
        v.push(crate::market::TOPIC.to_string());
    }
    // Auf Wunsch (z. B. auf dem VPS) dem Welt-Chat dauerhaft beitreten, damit andere Nodes dort einen Einstiegspunkt finden.
    if std::env::var("LBRY_WELT_ALWAYS").map(|x| x.trim() == "1").unwrap_or(false) {
        let k = format!("l:{}", crate::plive::world_sess());
        if !v.contains(&k) {
            v.push(k);
        }
    }
    v
}

/// Kanäle des aktiven Wallets
pub use crate::wallet_run::own_channel_ids;

fn boot_peers() -> Vec<(EndpointId, Option<std::net::SocketAddr>)> {
    let mut out = Vec::new();
    let mut texts: Vec<String> = crate::settings::get("feed_peers").unwrap_or_default().split(|c: char| c == ',' || c.is_whitespace()).filter(|x| !x.is_empty()).map(|x| x.to_string()).collect();
    if let Some(b) = crate::settings::get("bridge_id") {
        if !b.trim().is_empty() {
            texts.push(b);
        }
    }
    texts.extend(ENTRIES.lock().unwrap_or_else(|e| e.into_inner()).0.iter().cloned());
    for t in texts {
        if let Ok((id, addr)) = crate::bridge_iroh::split_pinned(&t) {
            if let Ok(eid) = id.parse::<EndpointId>() {
                out.push((eid, addr));
            }
        }
    }
    out
}

/// Gossip-Dienst für den Endpunkt dieses Nodes, oder `None`, wenn der Feed aus ist.
pub fn make_gossip(ep: &Endpoint) -> Option<Gossip> {
    enabled().then(|| Gossip::builder().spawn(ep.clone()))
}

/// Feed starten: auf dem schon laufenden Endpunkt (innerhalb der Laufzeit der Rolle aufrufen).
pub fn attach(ep: Endpoint, gossip: Gossip) {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    *OUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx);
    let mem = MemoryLookup::new();
    if let Ok(l) = ep.address_lookup() {
        l.add(mem.clone());
    }
    for (id, addr) in boot_peers() {
        if let Some(a) = addr {
            mem.add_endpoint_info(EndpointAddr::new(id).with_ip_addr(a));
        }
    }
    *MEM.lock().unwrap_or_else(|e| e.into_inner()) = Some(mem);
    if let Ok(h) = tokio::runtime::Handle::try_current() {
        *EP.lock().unwrap_or_else(|e| e.into_inner()) = Some((ep.clone(), h));
    }
    if let Some(sa) = ep.bound_sockets().into_iter().find(|a| a.is_ipv4()) {
        *OWN.lock().unwrap_or_else(|e| e.into_inner()) = Some((ep.id().to_string(), sa.port()));
    }
    {
        let mut s = STATUS.lock().unwrap_or_else(|e| e.into_inner());
        s.running = true;
        s.id = ep.id().to_string();
        s.topics.clear();
    }
    tokio::spawn(async move {
        if let Err(e) = run(gossip, rx).await {
            log::warn!("feed: {e}");
            set_err(&e);
        }
    });
}

/// Rolle wird abgebaut: Feed als beendet melden.
pub fn detach() {
    *OUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *OWN.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *MEM.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *NB.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *EP.lock().unwrap_or_else(|e| e.into_inner()) = None;
    JOINED.lock().unwrap_or_else(|e| e.into_inner()).clear();
    crate::feed_meet::reset();
    crate::feed::flush_views();
    let mut s = STATUS.lock().unwrap_or_else(|e| e.into_inner());
    s.running = false;
    s.topics.clear();
}

type Senders = std::sync::Arc<tokio::sync::Mutex<HashMap<String, GossipSender>>>;
type Handles = std::sync::Arc<tokio::sync::Mutex<HashMap<String, tokio::task::JoinHandle<()>>>>;

/// Einem Thema beitreten (Kanal-ID oder "v:<Claim-ID>") und die Empfangsaufgabe starten.
async fn open_topic(gossip: &Gossip, senders: &Senders, handles: &Handles, key: &str, boot: Vec<EndpointId>) {
    if senders.lock().await.contains_key(key) {
        return;
    }
    let tid = TopicId::from_bytes(crate::feed::topic_bytes(key));
    match gossip.subscribe(tid, boot).await {
        Ok(sub) => {
            let (tx, mut rx) = sub.split();
            senders.lock().await.insert(key.to_string(), tx);
            let chc = key.to_string();
            let snd = senders.clone();
            let h = tokio::spawn(async move {
                while let Some(ev) = rx.next().await {
                    let Ok(ev) = ev else { break };
                    let n = rx.neighbors().count();
                    set_neighbors(&chc, n);
                    match ev {
                        Event::Received(m) => {
                            let line = String::from_utf8_lossy(&m.content).to_string();
                            let r = tokio::task::spawn_blocking(move || {
                                if line.starts_with("{\"live\":1") {
                                    crate::plive::accept_announce(&line)
                                } else if line.starts_with("{\"lc\":1") {
                                    crate::plive::accept_chat(&line)
                                } else if line.starts_with("{\"lp\":1") {
                                    crate::plive::accept_presence(&line)
                                } else if line.starts_with("{\"lr\":1") {
                                    crate::plive::accept_relay(&line)
                                } else if line.starts_with("{\"mk\":1") {
                                    crate::market::accept_line(&line)
                                } else if line.starts_with("{\"rq\":1") || line.starts_with("{\"ra\":1") {
                                    crate::whohas::accept(&line)
                                } else {
                                    crate::feed::accept_line(&line)
                                }
                            })
                            .await;
                            let mut s = STATUS.lock().unwrap_or_else(|e| e.into_inner());
                            match r {
                                Ok(Ok(true)) => s.received += 1,
                                Ok(Ok(false)) => {}
                                Ok(Err(e)) => {
                                    s.rejected += 1;
                                    s.last_error = e.chars().take(200).collect();
                                }
                                Err(_) => {}
                            }
                        }
                        Event::NeighborDown(id) => nb_set(&chc, &id.to_string(), false),
                        Event::NeighborUp(nid) => {
                            let nid = nid.to_string();
                            nb_set(&chc, &nid, true);
                            // Neuen Nachbarn die letzten Beiträge dieses Themas mitgeben
                            let c2 = chc.clone();
                            if c2 == crate::market::TOPIC {
                                // Markt-Thema: die jüngsten Ankündigungen mitgeben (keine Feed-Beiträge)
                                if let Some(tx) = snd.lock().await.get(&chc) {
                                    for l in crate::market::recent_lines(10) {
                                        let _ = tx.broadcast(Bytes::from(l)).await;
                                        tokio::time::sleep(Duration::from_millis(50)).await;
                                    }
                                }
                                continue;
                            }
                            let posts = crate::feed::with_store(|s| match c2.strip_prefix("v:") {
                                Some(vid) => s.video_recent(vid, CATCHUP),
                                None => [s.recent(&c2, CATCHUP), s.concerning(&c2, CATCHUP)].concat(),
                            });
                            if let Some(tx) = snd.lock().await.get(&chc) {
                                for p in posts {
                                    crate::feed::record_delivery(&p.id, &nid);
                                    let _ = tx.broadcast(Bytes::from(crate::feed::to_line(&p))).await;
                                    tokio::time::sleep(Duration::from_millis(50)).await;
                                }
                            }
                        }
                        _ => {}
                    }
                }
            });
            handles.lock().await.insert(key.to_string(), h);
        }
        Err(e) => set_err(&format!("Thema: {e}")),
    }
}

async fn run(gossip: Gossip, mut out_rx: tokio::sync::mpsc::UnboundedReceiver<(String, String)>) -> Result<(), String> {
    log::info!("feed: bereit");
    let senders: Senders = Default::default();
    let handles: Handles = Default::default();
    let mut tick = tokio::time::interval(Duration::from_secs(30));
    loop {
        tokio::select! {
            _ = tick.tick() => {
                refresh_entries();
                crate::feed::flush_views();
                let boot: Vec<EndpointId> = boot_peers().into_iter().map(|(i, _)| i).collect();
                let want = wanted_topics();
                // Verlassen, was abgelaufen ist: Videos, Live-Räume und Kanäle, in die nur eine Antwort ging
                let gone: Vec<String> = senders.lock().await.keys().filter(|k| !want.contains(k)).cloned().collect();
                for k in gone {
                    senders.lock().await.remove(&k);
                    if let Some(h) = handles.lock().await.remove(&k) {
                        h.abort();
                    }
                    nb_clear(&k);
                    STATUS.lock().unwrap_or_else(|e| e.into_inner()).topics.retain(|(c, _)| *c != k);
                }
                // Themen ohne Nachbarn: mit den (inzwischen vielleicht neu gefundenen) Einstiegspunkten erneut versuchen
                if !boot.is_empty() {
                    let lonely: Vec<String> = STATUS.lock().unwrap_or_else(|e| e.into_inner()).topics.iter().filter(|(_, n)| *n == 0).map(|(c, _)| c.clone()).collect();
                    for (c, tx) in senders.lock().await.iter() {
                        if lonely.contains(c) || !STATUS.lock().unwrap_or_else(|e| e.into_inner()).topics.iter().any(|(x, _)| x == c) {
                            let _ = tx.join_peers(boot.clone()).await;
                        }
                    }
                }
                for ch in &want {
                    open_topic(&gossip, &senders, &handles, ch, boot.clone()).await;
                }
                *JOINED.lock().unwrap_or_else(|e| e.into_inner()) = senders.lock().await.keys().cloned().collect();
                meet_round(&senders, boot);
            }
            m = out_rx.recv() => {
                let Some((ch, line)) = m else { break };
                // Thema bei Bedarf sofort öffnen (eigener Beitrag in einem Kanal, der noch nicht verfolgt wird; Video-Diskussion)
                if !senders.lock().await.contains_key(&ch) && senders.lock().await.len() < MAX_TOPICS + MAX_VIDEOS {
                    let boot: Vec<EndpointId> = boot_peers().into_iter().map(|(i, _)| i).collect();
                    open_topic(&gossip, &senders, &handles, &ch, boot).await;
                }
                if line.is_empty() {
                    continue; // nur öffnen
                }
                if let Some(tx) = senders.lock().await.get(&ch) {
                    if let Ok(p) = crate::feed::from_line(&line) {
                        for nid in nb_of(&ch) {
                            crate::feed::record_delivery(&p.id, &nid);
                        }
                    }
                    let _ = tx.broadcast(Bytes::from(line)).await;
                }
            }
        }
    }
    Ok(())
}

/// Leute mit denselben Themen suchen (feed_meet.rs) und sich mit ihnen verbinden. Läuft neben dem Feed her, immer nur eine Runde.
fn meet_round(senders: &Senders, boot: Vec<EndpointId>) {
    static RUNS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let Some((ep, _)) = endpoint_and_handle() else { return };
    if boot.is_empty() || RUNS.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    // Auch wenn die Aufgabe beim Rollenwechsel abgebrochen wird, muss die nächste wieder laufen dürfen
    struct Done;
    impl Drop for Done {
        fn drop(&mut self) {
            RUNS.store(false, std::sync::atomic::Ordering::SeqCst);
        }
    }
    let done = Done;
    let senders = senders.clone();
    tokio::spawn(async move {
        let _done = done;
        let keys: Vec<String> = senders.lock().await.keys().cloned().collect();
        let topics = keys.into_iter().map(|k| (nb_of(&k).len(), k)).map(|(n, k)| (k, n)).collect();
        let found = crate::feed_meet::round(&ep, topics, boot).await;
        let mut by: HashMap<String, Vec<EndpointId>> = HashMap::new();
        for (key, id, addr) in found {
            if let (Some(a), Some(mem)) = (addr, MEM.lock().unwrap_or_else(|e| e.into_inner()).as_ref()) {
                mem.add_endpoint_info(EndpointAddr::new(id).with_ip_addr(a));
            }
            by.entry(key).or_default().push(id);
        }
        for (key, ids) in by {
            log::info!("feed: {} Node(s) zu einem Thema gefunden", ids.len());
            if let Some(tx) = senders.lock().await.get(&key) {
                let _ = tx.join_peers(ids).await;
            }
        }
    });
}

/// Einstiegspunkte über DHT und Brücken-Hello suchen: ohne Nachbarn eine Stunde lang alle 10 Minuten, danach stündlich
/// (mit Nachbarn alle 4 Stunden). Läuft in einem eigenen Thread, damit der Feed nicht wartet.
fn refresh_entries() {
    let has_nb = STATUS.lock().unwrap_or_else(|e| e.into_inner()).topics.iter().any(|(_, n)| *n > 0);
    let due = {
        let g = ENTRIES.lock().unwrap_or_else(|e| e.into_inner());
        match g.1 {
            None => true,
            Some(t) => t.elapsed() > Duration::from_secs(if has_nb { 14_400 } else if LONELY.load(std::sync::atomic::Ordering::Relaxed) < 6 { 600 } else { 3600 }),
        }
    };
    if !due {
        return;
    }
    if has_nb {
        LONELY.store(0, std::sync::atomic::Ordering::Relaxed);
    } else {
        LONELY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    ENTRIES.lock().unwrap_or_else(|e| e.into_inner()).1 = Some(std::time::Instant::now());
    crate::thr::spawn(|| {
        // Zuerst die Feed-Nodes aus dem DHT, dann die Brücken: So hängt der Einstieg an keinem einzelnen Server
        let mut found = crate::feed_meet::find();
        let nodes = found.len();
        found.extend(crate::bridge_iroh::feed_entries());
        let own = own_entry().map(|o| o.0).unwrap_or_default();
        let mut keep: Vec<String> = Vec::new();
        for e in found {
            if let Ok((id, Some(a))) = crate::bridge_iroh::split_pinned(&e) {
                if id == own || keep.iter().any(|k| k.starts_with(&id)) {
                    continue;
                }
                if let (Some(mem), Ok(eid)) = (MEM.lock().unwrap_or_else(|e| e.into_inner()).as_ref(), id.parse::<EndpointId>()) {
                    mem.add_endpoint_info(EndpointAddr::new(eid).with_ip_addr(a));
                }
                keep.push(e);
            }
        }
        log::info!("feed: {} Einstiegspunkt(e) gefunden ({nodes} Feed-Nodes im DHT, Rest Brücken)", keep.len());
        if !keep.is_empty() {
            ENTRIES.lock().unwrap_or_else(|e| e.into_inner()).0 = keep; // sonst die alten behalten
        }
    });
}

fn set_neighbors(ch: &str, n: usize) {
    let mut s = STATUS.lock().unwrap_or_else(|e| e.into_inner());
    match s.topics.iter_mut().find(|(c, _)| c == ch) {
        Some(t) => t.1 = n,
        None => s.topics.push((ch.to_string(), n)),
    }
}
