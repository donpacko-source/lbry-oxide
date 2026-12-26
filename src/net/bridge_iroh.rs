//! iroh-Anbindung der Brücke (immer eingebaut).
//! Zwei Rollen, gewählt über die Umgebungsvariable LBRY_BRIDGE:
//!   LBRY_BRIDGE=serve          Brücke (VPS mit öffentlicher IP): nimmt Seeder an, holt Blobs für alte Clients.
//!   LBRY_BRIDGE=seed:<ID>      Seeder (hinter NAT): verbindet sich mit der Brücke <ID> und beantwortet GET.
//! Das restliche Programm ist synchron (Threads). Hier läuft ein eigenes tokio-Runtime in einem Thread;
//! nach außen gibt es nur `fetch` und `announceable`, beide blockierend.
//! Jede Anfrage ist ein eigener bidirektionaler Stream: Anfrage schreiben, `finish`, Antwort bis zum Ende lesen.

use crate::bridge_core::*;
use iroh::{
    endpoint::{presets, Connection},
    protocol::{AcceptError, ProtocolHandler, Router},
    Endpoint, EndpointAddr, EndpointId, SecretKey,
};
use iroh::address_lookup::{AddressLookup, EndpointInfo, Item};
use log::{info, warn};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const MAX_BLOB: usize = 2 * 1024 * 1024;
const KEY_FILE: &str = "bridge_key.bin";
const BAN_FILE: &str = "bridge_banned.txt";
const INVITE_FILE: &str = "bridge_invited.txt";
const LOG_FILE: &str = "bridge_log.tsv";
const BLOCK_FILE: &str = "bridge_blocked_hashes.txt";
/// Mehr Anfragen pro Minute und Seeder werden abgewiesen, bei dem Dreifachen getrennt.
const REQ_PER_MIN: u32 = 120;
const ID_FILE: &str = "bridge_id.txt";
/// So lange wartet die Brücke auf einen Seeder; der alte Client wartet nur wenige Sekunden.
/// So lange wartet die Brücke auf einen Seeder (ein 2-MiB-Blob über Mobilfunk braucht oft 4 bis 8 s; alte Clients warten länger).
/// Wie lange die Brücke auf einen Seeder wartet, bevor der Client "nicht gefunden" bekommt
/// (Einstellung `bridge_seeder_timeout`, Standard 25 s). Alte Clients geben nach etwa 30 s auf.
fn seeder_timeout() -> Duration {
    Duration::from_secs(crate::settings::get_u64("bridge_seeder_timeout").unwrap_or(25).clamp(5, 40))
}

struct State {
    reg: Mutex<Registry>,
    /// Verbindung je Seeder mit Zähler: eine neuere Verbindung desselben Seeders ersetzt die alte.
    conns: Mutex<HashMap<String, (u64, Connection)>>,
    /// Letzte Aktivität je Seeder; wer lange still ist, gilt als tot.
    seen: Mutex<HashMap<String, Instant>>,
    /// Anfragen im laufenden Minutenfenster je Seeder.
    rate: Mutex<HashMap<String, (Instant, u32)>>,
    gen: std::sync::atomic::AtomicU64,
}
/// So lange darf ein Seeder schweigen (der Seeder sendet alle 30 s ein PING).
const IDLE_MAX: Duration = Duration::from_secs(120);
impl std::fmt::Debug for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("State")
    }
}

// Zustand und Laufzeit der gerade laufenden Rolle (Brücke oder Seeder). Beim Umschalten der Rolle
// werden sie ersetzt oder geleert, ein Neustart des Nodes ist dafür nicht nötig.
static STATE: Mutex<Option<Arc<State>>> = Mutex::new(None);
static RT: Mutex<Option<tokio::runtime::Handle>> = Mutex::new(None);

fn state() -> Option<Arc<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn rt_handle() -> Option<tokio::runtime::Handle> {
    RT.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Dauerhafter Schlüssel, damit die Brücken-ID nach einem Neustart gleich bleibt.
fn load_key() -> SecretKey {
    if let Ok(b) = std::fs::read(KEY_FILE) {
        if let Ok(a) = <[u8; 32]>::try_from(b.as_slice()) {
            return SecretKey::from_bytes(&a);
        }
    }
    let k = SecretKey::generate();
    if let Err(e) = std::fs::write(KEY_FILE, k.to_bytes()) {
        warn!("bridge: Schlüssel nicht gespeichert: {e}");
    }
    k
}

/// Rohe 48-Byte-Hashes statt 96-Zeichen-Texte: ein Drittel des Speichers bei hunderttausenden Blobs.
static HASH_CACHE: Mutex<Option<(Instant, Arc<HashSet<H48>>)>> = Mutex::new(None);

/// Mit kurzem Zwischenspeicher: mehrere Verbindungen fragen sonst alle 30 s dasselbe Verzeichnis ab.
fn local_hashes() -> Arc<HashSet<H48>> {
    let mut g = HASH_CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((t, h)) = g.as_ref() {
        if t.elapsed() < Duration::from_secs(20) {
            return Arc::clone(h);
        }
    }
    let h = Arc::new(scope_filter(local_hashes_scan()));
    *g = Some((Instant::now(), Arc::clone(&h)));
    h
}

/// Für die Diagnose: Anzahl und grob geschätzte Bytes der zwischengespeicherten Hash-Menge.
pub fn mem_stat() -> Option<(usize, usize)> {
    let g = HASH_CACHE.try_lock().ok()?;
    let (_, h) = g.as_ref()?;
    Some((h.len(), h.len() * 56))
}

/// Was der Seeder der Brücke meldet (Einstellung `seed_scope`):
/// `angeboten` (Standard) = alles, was dieser Node auch in der DHT anbieten würde (ohne Streams, die du vom Anbieten ausgenommen hast),
/// `uploads` = nur Streams, die du selbst veröffentlicht hast, `alles` = jeder Blob im Ordner.
fn scope_filter(mut s: HashSet<H48>) -> HashSet<H48> {
    let scope = crate::settings::get("seed_scope").unwrap_or_default();
    match scope.as_str() {
        "alles" => s,
        "uploads" => {
            let mut keep: HashSet<H48> = HashSet::new();
            for sd in crate::wallet_run::published_sd_hashes() {
                if let Some(m) = crate::streams::meta(&sd) {
                    for (h, _) in &m.blobs {
                        keep.insert(*h);
                    }
                }
                if let Some(h) = crate::streams::h48(&sd) {
                    keep.insert(h);
                }
            }
            s.retain(|h| keep.contains(h));
            s
        }
        _ => {
            for sd in crate::subs_run::no_announce() {
                if let Some(m) = crate::streams::meta(&sd) {
                    for (h, _) in &m.blobs {
                        s.remove(h);
                    }
                }
                if let Some(h) = crate::streams::h48(&sd) {
                    s.remove(&h);
                }
            }
            s
        }
    }
}

fn local_hashes_scan() -> HashSet<H48> {
    let mut s = HashSet::new();
    for e in crate::shelf::entries() {
        if let Some(n) = e.file_name().to_str() {
            if let Some(h) = crate::streams::h48(n) {
                s.insert(h);
            }
        }
    }
    s
}

/// Beim Programmstart aufrufen. Ohne LBRY_BRIDGE passiert nichts.
/// Betriebsart: Einstellung (UI) hat Vorrang, sonst Umgebungsvariable LBRY_BRIDGE. Leer = aus.
fn configured_mode() -> String {
    if crate::settings::viewer() {
        return String::new();
    }
    let on = |k: &str| crate::settings::get(k).as_deref() == Some("1");
    let set = |k: &str| crate::settings::get(k).map(|v| !v.is_empty()).unwrap_or(false);
    // Neue Karte „Was bietest du an?“: Verzeichnis oder Onramp machen diese Node zur Brücke,
    // Seeder nur, wenn eine Brücken-ID vorhanden ist. Beides gleichzeitig ist nicht vorgesehen,
    // die Brücke geht vor.
    if set("offer_dir") || set("offer_onramp") || set("offer_seed") {
        if on("offer_dir") || on("offer_onramp") {
            return "serve".to_string();
        }
        if on("offer_seed") {
            // Ohne eingetragene ID sucht der Seeder die Brücken selbst (bridges.txt, DHT, Austausch).
            return format!("seed:{}", crate::settings::get("bridge_id").filter(|i| !i.is_empty()).unwrap_or_else(|| "auto".into()));
        }
        return String::new();
    }
    // Alt: bridge_mode (Migration, bleibt gültig)
    match crate::settings::get("bridge_mode").as_deref() {
        Some("serve") => return "serve".to_string(),
        Some("seed") => {
            if let Some(id) = crate::settings::get("bridge_id") {
                return format!("seed:{id}");
            }
            return String::new();
        }
        Some("off") => return String::new(),
        _ => {}
    }
    std::env::var("LBRY_BRIDGE").map(|m| m.trim().to_string()).unwrap_or_default()
}

static MODE: Mutex<String> = Mutex::new(String::new());
static SEED_OWN: Mutex<String> = Mutex::new(String::new()); // eigene ID des Seeders
static SEED_LINKS: Mutex<Vec<(String, bool)>> = Mutex::new(Vec::new()); // Brücken-ID, verbunden
static BRIDGE_ID: Mutex<String> = Mutex::new(String::new());

/// Zustand für die UI (GET /api/bridge).
pub fn status_json() -> String {
    let mode = MODE.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if mode == "serve" {
        let (n, (v, h)) = match state() {
            Some(s) => {
                let r = s.reg.lock().unwrap_or_else(|e| e.into_inner());
                (r.seeder_count(), r.counts())
            }
            None => (0, (0, 0)),
        };
        format!("{{\"ok\":true,\"available\":true,\"mode\":\"serve\",\"id\":\"{}\",\"seeders\":{},\"videos\":{v},\"hashes\":{},\"found\":{},\"cache\":{}}}", BRIDGE_ID.lock().unwrap_or_else(|e| e.into_inner()), n, h, found_json(), crate::onramp_cache::stats_json())
    } else if mode.starts_with("seed:") {
        let l = SEED_LINKS.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let any = l.iter().any(|x| x.1);
        let first = l.iter().find(|x| x.1).or(l.first()).map(|x| x.0.clone()).unwrap_or_default();
        let links: Vec<String> = l.iter().map(|x| format!("{{\"id\":\"{}\",\"connected\":{}}}", x.0, x.1)).collect();
        format!(
            "{{\"ok\":true,\"available\":true,\"mode\":\"seed\",\"connected\":{},\"id\":\"{}\",\"bridge\":\"{}\",\"links\":[{}],\"found\":{},\"reach\":{},\"stats\":{}}}",
            any,
            SEED_OWN.lock().unwrap_or_else(|e| e.into_inner()),
            first,
            links.join(","),
            found_json(),
            reach_json(),
            seed_stats_json()
        )
    } else {
        "{\"ok\":true,\"available\":true,\"mode\":\"off\"}".to_string()
    }
}

/// Was die laufende Rolle ausmacht: Betriebsart plus Einstellungen, die nur beim Aufbau der Rolle gelesen werden.
/// Ändert sich das, wird die Rolle abgebaut und neu aufgebaut (ohne Neustart des Nodes).
fn role_sig() -> String {
    let mode = configured_mode();
    let feed = crate::feed_net::enabled() && !crate::settings::viewer();
    if mode.starts_with("seed:") {
        format!("{mode}|{}|{feed}", crate::settings::get("offer_direct_ok").as_deref() == Some("1"))
    } else if mode.is_empty() {
        // Keine Brücken-Rolle, aber der Feed ist an: nur der gemeinsame Endpunkt mit Gossip
        if feed { "feed".to_string() } else { mode }
    } else {
        format!("{mode}|{feed}")
    }
}

/// Eine laufende Rolle mit eigener Laufzeit. Wird die Laufzeit beendet, sind alle ihre Aufgaben,
/// Verbindungen und der iroh-Endpunkt weg.
struct Role {
    sig: String,
    rt: tokio::runtime::Runtime,
    task: tokio::task::JoinHandle<()>,
}

fn start_role(sig: &str) -> Option<Role> {
    if crate::anon::on() {
        return None;
    }
    let mode = sig.split('|').next().unwrap_or("").to_string();
    let rt = match tokio::runtime::Builder::new_multi_thread().enable_all().worker_threads(2).thread_name("iroh-rt").build() {
        Ok(r) => r,
        Err(e) => {
            warn!("bridge: Runtime: {e}");
            return None;
        }
    };
    let task = if mode == "feed" {
        rt.spawn(run_feed_only())
    } else if mode == "serve" {
        rt.spawn(run_bridge())
    } else if let Some(id) = mode.strip_prefix("seed:") {
        rt.spawn(run_seeder(id.trim().to_string()))
    } else {
        warn!("bridge: LBRY_BRIDGE=serve oder seed:<ID> erwartet");
        return None;
    };
    *RT.lock().unwrap_or_else(|e| e.into_inner()) = Some(rt.handle().clone());
    *MODE.lock().unwrap_or_else(|e| e.into_inner()) = mode;
    Some(Role { sig: sig.to_string(), rt, task })
}

fn stop_role(r: Role) {
    // Zuerst den Zugriff von außen sperren, dann die Laufzeit beenden.
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *RT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *MODE.lock().unwrap_or_else(|e| e.into_inner()) = String::new();
    SEED_OWN.lock().unwrap_or_else(|e| e.into_inner()).clear();
    SEED_LINKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    BRIDGE_ID.lock().unwrap_or_else(|e| e.into_inner()).clear();
    HELLO_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    crate::feed_net::detach();
    r.task.abort();
    // Laufende Hintergrundarbeiten (blockierende Suche) werden nicht abgewartet, sie enden von selbst.
    r.rt.shutdown_timeout(Duration::from_millis(800));
    info!("bridge: Rolle beendet");
}

/// Beim Programmstart aufrufen. Ein Wächter beobachtet die Einstellung und baut die Rolle (Brücke, Seeder oder aus)
/// bei jeder Änderung um, ohne den Node neu zu starten. Schlägt der Aufbau mehrmals fehl, startet er als Rückfall
/// den Node neu (wie früher bei jedem Wechsel).
pub fn start_from_env() {
    crate::thr::spawn(|| {
        let mut cur: Option<Role> = None;
        let mut fails: u32 = 0;
        let mut switched = false; // nur nach einem Umschalten zur Laufzeit gibt es den Neustart als Rückfall (sonst Schleife möglich)
        let mut retry_at = Instant::now();
        loop {
            let want = role_sig();
            let have = cur.as_ref().map(|r| r.sig.clone()).unwrap_or_default();
            if cur.as_ref().map(|r| r.task.is_finished()).unwrap_or(false) {
                // Die Rolle hat sich beendet (zum Beispiel Port belegt): abbauen und nach kurzer Pause noch einmal versuchen.
                if let Some(r) = cur.take() {
                    stop_role(r);
                }
                fails += 1;
                retry_at = Instant::now() + Duration::from_secs(if fails < 3 { 3 } else { 60 });
                if fails == 3 && switched {
                    warn!("bridge: Umschalten nicht möglich, der Node startet neu");
                    crate::ui::restart_now();
                }
            } else if want != have {
                if let Some(r) = cur.take() {
                    info!("bridge: Rolle wechselt");
                    stop_role(r);
                    switched = true;
                    fails = 0;
                    retry_at = Instant::now();
                }
                if !want.is_empty() && Instant::now() >= retry_at {
                    cur = start_role(&want);
                    if cur.is_none() {
                        fails += 1;
                        retry_at = Instant::now() + Duration::from_secs(30);
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    });
}

// ───────────── Suche nach Brücken ─────────────

const HELLO_PORT: u16 = 5568;
/// Zusätzliche Zeile im Hello einer Brücke, die nur Eingeladene annimmt.
const CLOSED_LINE: &str = "ACCESS invited";

fn hello_port() -> u16 {
    std::env::var("LBRY_BRIDGE_HELLO_PORT").ok().and_then(|v| v.trim().parse().ok()).filter(|p| *p > 1023).unwrap_or(HELLO_PORT)
}

#[derive(Clone, Debug)]
struct Found {
    id: String,
    addr: String,
    ms: u64,
    /// nimmt nur Eingeladene an
    closed: bool,
}
static FOUND: Mutex<Vec<Found>> = Mutex::new(Vec::new());

fn is_id(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn public_v4(ip: &std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v) => !(v.is_private() || v.is_loopback() || v.is_link_local() || v.is_unspecified() || v.is_broadcast() || v.is_documentation()),
        _ => false,
    }
}

fn found_json() -> String {
    let v = FOUND.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let rows: Vec<String> =
        v.iter().map(|f| format!("{{\"id\":\"{}\",\"addr\":{},\"ms\":{},\"closed\":{}}}", f.id, crate::stats::json_str(&f.addr), f.ms, f.closed)).collect();
    format!("[{}]", rows.join(","))
}

/// Hello beim Hello-Port: eine Zeile `LBRYBRIDGE 0 <ID> [adresse,adresse,...]`. Blockierend.
/// Die ID wird nicht geglaubt, sondern erst beim iroh-Verbindungsaufbau bestätigt (der Schlüssel gehört zur ID).
fn hello(addr: &str, allow_private: bool) -> Result<(String, Vec<String>, u64, bool), String> {
    hello_full(addr, allow_private).map(|(id, peers, ms, _, closed)| (id, peers, ms, closed))
}

/// Wie `hello`, dazu die optionale zweite Zeile `FEED <ID> <UDP-Port>` (Einstieg für den Feed, siehe feed_net.rs).
#[allow(clippy::type_complexity)]
fn hello_full(addr: &str, allow_private: bool) -> Result<(String, Vec<String>, u64, Option<(String, u16)>, bool), String> {
    use std::io::Read;
    use std::net::{TcpStream, ToSocketAddrs};
    crate::anon::guard("Brücken-Abfrage")?;
    let t0 = Instant::now();
    let sa = addr.to_socket_addrs().map_err(|e| e.to_string())?.next().ok_or("keine Adresse")?;
    if !allow_private && !public_v4(&sa.ip()) {
        return Err("keine öffentliche Adresse".into());
    }
    let s = TcpStream::connect_timeout(&sa, Duration::from_secs(3)).map_err(|e| e.to_string())?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(3)));
    let mut buf = Vec::new();
    s.take(1024).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&buf).to_string();
    let line = text.lines().next().unwrap_or("");
    let mut it = line.split_whitespace();
    if it.next() != Some("LBRYBRIDGE") || it.next() != Some("0") {
        return Err("kein Hello".into());
    }
    let id = it.next().unwrap_or("").to_string();
    if !is_id(&id) {
        return Err("ungültige ID".into());
    }
    let peers: Vec<String> = it.next().map(|l| l.split(',').filter(|a| !a.is_empty() && a.len() < 64).take(8).map(String::from).collect()).unwrap_or_default();
    let feed = text.lines().nth(1).and_then(|l| {
        let mut f = l.split_whitespace();
        (f.next() == Some("FEED")).then_some(())?;
        let fid = f.next()?.to_string();
        let port: u16 = f.next()?.parse().ok()?;
        (is_id(&fid) && port >= 1024).then_some((fid, port))
    });
    let closed = text.lines().skip(1).any(|l| l.trim() == CLOSED_LINE);
    Ok((id, peers, t0.elapsed().as_millis() as u64, feed, closed))
}

/// Einstiegspunkte für den Feed: Brücken aus bridges.txt und aus dem DHT, die im Hello ihre Feed-ID nennen.
/// Ergebnis: `ID@IP:PORT`. Blockierend (bis zu etwa 70 s), nur aus einem eigenen Thread aufrufen.
pub fn feed_entries() -> Vec<String> {
    let port = hello_port();
    let mut cands: Vec<(String, bool)> = Vec::new();
    if let Ok(t) = std::fs::read_to_string("bridges.txt") {
        for l in t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#') && !is_id(l)) {
            cands.push((if l.contains(':') { l.to_string() } else { format!("{l}:{port}") }, true));
        }
    }
    if crate::dht::wait_ready(Duration::from_secs(20)) {
        for ip in crate::dht::bridge_find().into_iter().take(24) {
            cands.push((format!("{ip}:{port}"), false));
        }
    }
    let mut out: Vec<String> = Vec::new();
    for (a, priv_ok) in cands.into_iter().take(24) {
        if let Ok((_, _, _, Some((fid, fport)), _)) = hello_full(&a, priv_ok) {
            let ip = a.rsplit_once(':').map(|x| x.0).unwrap_or(&a);
            let e = format!("{fid}@{ip}:{fport}");
            if !out.contains(&e) {
                out.push(e);
            }
        }
    }
    out
}

/// Brücken sammeln: bridges.txt (feste Adressen oder IDs), DHT, Peer-Austausch (eine Stufe).
/// Blockierend, darf also nicht direkt im Async-Kontext laufen.
fn discover_blocking(own_id: &str) -> Vec<Found> {
    let port = hello_port();
    let mut first: Vec<(String, bool)> = Vec::new(); // Adresse, aus eigener Datei (darf privat sein)
    let mut manual: Vec<String> = Vec::new();
    if let Ok(t) = std::fs::read_to_string("bridges.txt") {
        for l in t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            if is_id(l) {
                manual.push(l.to_string());
            } else if l.contains(':') {
                first.push((l.to_string(), true));
            } else {
                first.push((format!("{l}:{port}"), true));
            }
        }
    }
    if crate::dht::wait_ready(Duration::from_secs(60)) {
        for ip in crate::dht::bridge_find().into_iter().take(24) {
            first.push((format!("{ip}:{port}"), false));
        }
    }
    let mut tried: HashSet<String> = HashSet::new();
    let mut out: Vec<Found> = Vec::new();
    let mut second: Vec<String> = Vec::new();
    for (a, priv_ok) in first.into_iter().take(24) {
        if !tried.insert(a.clone()) {
            continue;
        }
        match hello(&a, priv_ok) {
            Ok((id, peers, ms, closed)) => {
                if id != own_id && !out.iter().any(|f| f.id == id) {
                    out.push(Found { id, addr: a, ms, closed });
                }
                second.extend(peers);
            }
            Err(e) => info!("bridge: Hello {a}: {e}"),
        }
    }
    for a in second.into_iter().take(16) {
        if !tried.insert(a.clone()) {
            continue;
        }
        if let Ok((id, _, ms, closed)) = hello(&a, false) {
            if id != own_id && !out.iter().any(|f| f.id == id) {
                out.push(Found { id, addr: a, ms, closed });
            }
        }
    }
    for id in manual {
        if id != own_id && !out.iter().any(|f| f.id == id) {
            out.push(Found { id, addr: String::new(), ms: 0, closed: false });
        }
    }
    out.sort_by_key(|f| if f.ms == 0 { u64::MAX } else { f.ms });
    *FOUND.lock().unwrap_or_else(|e| e.into_inner()) = out.clone();
    out
}

/// Ist die Adresse aus dem Internet überhaupt erreichbar (nicht privat, nicht CGNAT, nicht lokal)?
fn global_ip(ip: &std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v) => {
            let o = v.octets();
            public_v4(ip) && !(o[0] == 100 && (o[1] & 0xc0) == 64)
        }
        std::net::IpAddr::V6(v) => {
            let s = v.segments();
            !(v.is_loopback() || v.is_unspecified() || (s[0] & 0xffc0) == 0xfe80 || (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xe000) != 0x2000)
        }
    }
}

static PROBE_LAST: Mutex<Vec<(std::net::IpAddr, Instant)>> = Mutex::new(Vec::new());

/// Antwort auf `PROBE <port>`: Die Brücke verbindet sich zurück zur Absender-Adresse (die Adresse kommt aus der
/// TCP-Verbindung selbst, nicht aus der Nachricht, damit niemand fremde Rechner testen lassen kann).
/// Eine Zeile: `PROBE OK <ip>` oder `PROBE NO <grund> <ip>`.
fn probe_reply(c: &std::net::TcpStream, arg: &str) -> String {
    let Ok(port) = arg.parse::<u16>() else { return "PROBE NO port\n".into() };
    if port < 1024 {
        return "PROBE NO port\n".into();
    }
    let Ok(peer) = c.peer_addr() else { return "PROBE NO adresse\n".into() };
    let mut ip = peer.ip();
    if let std::net::IpAddr::V6(v) = ip {
        if let Some(v4) = v.to_ipv4_mapped() {
            ip = std::net::IpAddr::V4(v4);
        }
    }
    if !global_ip(&ip) {
        return format!("PROBE NO privat {ip}\n");
    }
    {
        let mut l = PROBE_LAST.lock().unwrap_or_else(|e| e.into_inner());
        l.retain(|(_, t)| t.elapsed() < Duration::from_secs(20));
        if l.iter().any(|(a, _)| *a == ip) {
            return format!("PROBE NO langsam {ip}\n");
        }
        if l.len() < 1000 {
            l.push((ip, Instant::now()));
        }
    }
    match std::net::TcpStream::connect_timeout(&std::net::SocketAddr::new(ip, port), Duration::from_secs(4)) {
        Ok(_) => format!("PROBE OK {ip}\n"),
        Err(_) => format!("PROBE NO zu {ip}\n"),
    }
}

/// Hello-Server der Brücke: nennt die eigene ID und bis zu 8 andere bekannte Brücken.
static HELLO_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn start_hello(id: String) {
    if crate::anon::on() {
        return;
    }
    let port = hello_port();
    let gen = HELLO_GEN.load(std::sync::atomic::Ordering::Relaxed);
    crate::thr::spawn(move || {
        let l = match std::net::TcpListener::bind(("0.0.0.0", port)) {
            Ok(l) => l,
            Err(e) => {
                warn!("bridge: Hello-Port {port}: {e}");
                return;
            }
        };
        let _ = l.set_nonblocking(true);
        info!("bridge: Hello-Port {port} offen");
        crate::portmap::add_extra(port, "TCP");
        let active = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        loop {
            if HELLO_GEN.load(std::sync::atomic::Ordering::Relaxed) != gen {
                info!("bridge: Hello-Port {port} geschlossen");
                return;
            }
            let c = match l.accept() {
                Ok((c, _)) => c,
                Err(_) => {
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                }
            };
            let _ = c.set_nonblocking(false);
            if active.load(std::sync::atomic::Ordering::Relaxed) >= 32 {
                continue;
            }
            active.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let id = id.clone();
            let active = active.clone();
            crate::thr::spawn(move || {
                use std::io::{Read, Write};
                let mut c = c;
                let _ = c.set_write_timeout(Some(Duration::from_secs(3)));
                // Rückruf-Probe: ein Client, der gleich `PROBE <port>` sendet, bekommt statt des Hello das Ergebnis.
                // Alte Clients senden nichts, sie warten hier höchstens 300 ms.
                let _ = c.set_read_timeout(Some(Duration::from_millis(300)));
                let mut first = [0u8; 64];
                if let Ok(n) = c.read(&mut first) {
                    if n > 0 {
                        let line = String::from_utf8_lossy(&first[..n]).to_string();
                        if let Some(rest) = line.trim().strip_prefix("PROBE ") {
                            let reply = probe_reply(&c, rest.trim());
                            let _ = c.write_all(reply.as_bytes());
                        }
                        active.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
                        return;
                    }
                }
                let peers: Vec<String> =
                    FOUND.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|f| !f.addr.is_empty() && f.id != id).take(8).map(|f| f.addr.clone()).collect();
                let line = if peers.is_empty() { format!("LBRYBRIDGE 0 {id}\n") } else { format!("LBRYBRIDGE 0 {id} {}\n", peers.join(",")) };
                let line = match crate::feed_net::own_entry() {
                    Some((fid, fport)) => format!("{line}FEED {fid} {fport}\n"),
                    None => line,
                };
                // Nur für Eingeladene: Fremde Seeder sparen sich so den Versuch. Ältere Nodes überlesen die Zeile.
                let line = if invited_only() { format!("{line}{CLOSED_LINE}\n") } else { line };
                let _ = c.write_all(line.as_bytes());
                active.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
            });
        }
    });
}

// ───────────── Rückruf-Probe (Seeder-Seite) ─────────────

static BLOB_PORT: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);

/// Von main gesetzt: der TCP-Port, auf dem diese Node Blobs annimmt.
pub fn set_blob_port(p: u16) {
    BLOB_PORT.store(p, std::sync::atomic::Ordering::Relaxed);
}

fn blob_port() -> u16 {
    std::env::var("LBRY_TCP_PORT").ok().and_then(|v| v.trim().parse().ok()).unwrap_or_else(|| BLOB_PORT.load(std::sync::atomic::Ordering::Relaxed))
}

/// Ergebnis der letzten Probe: (eigene öffentliche Adresse laut Brücke, erreichbar, Grund, Zeitpunkt).
static REACH: Mutex<Option<(String, bool, String, Instant)>> = Mutex::new(None);

/// Ergebnis merken und für die Wahl des Weges melden (way.rs).
fn note_reach(ip: String, ok: bool, why: String) {
    crate::way::probe(ok);
    *REACH.lock().unwrap_or_else(|e| e.into_inner()) = Some((ip, ok, why, Instant::now()));
}

/// Eigene öffentliche Adresse laut Brücke, leer = unbekannt.
pub fn own_ip() -> String {
    REACH.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|r| r.0.clone()).unwrap_or_default()
}

/// Ist dieser Node nachweislich von außen erreichbar?
pub fn reach_ok() -> bool {
    crate::way::reach() == Some(true)
}

pub fn role() -> crate::way::Role {
    let m = configured_mode();
    if m == "serve" {
        crate::way::Role::Serve
    } else if m.starts_with("seed:") {
        crate::way::Role::Seed
    } else {
        crate::way::Role::Plain
    }
}

/// Seeder: Steht gerade mindestens eine Verbindung zu einer Brücke?
pub fn linked() -> bool {
    SEED_LINKS.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|l| l.1)
}

/// Adressen der Brücken, mit denen dieser Node gerade verbunden ist, soweit bekannt.
pub fn link_ips() -> Vec<std::net::Ipv4Addr> {
    let links = SEED_LINKS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let found = FOUND.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut v: Vec<String> = Vec::new();
    for (id, _) in links.into_iter().filter(|l| l.1) {
        v.extend(hint_get(&id).map(|a| a.to_string()));
        v.extend(found.iter().find(|f| f.id == id).map(|f| f.addr.clone()));
        v.push(ip_get(&id));
    }
    v.iter().filter_map(|a| v4_of(a)).collect()
}

/// `1.2.3.4:5` oder `[::ffff:1.2.3.4]:5`
fn v4_of(addr: &str) -> Option<std::net::Ipv4Addr> {
    match addr.parse::<std::net::SocketAddr>().ok()?.ip() {
        std::net::IpAddr::V4(a) => Some(a),
        std::net::IpAddr::V6(a) => a.to_ipv4_mapped(),
    }
}

/// Merkt sich, unter welcher Adresse die Brücke steht, sobald eine direkte Verbindung besteht (für `link_ips`).
async fn note_ip(conn: &Connection, id: &str) {
    loop {
        ip_set(id, ip_of(conn));
        tokio::time::sleep(Duration::from_secs(20)).await;
    }
}

/// Seeder, der über eine Brücke abgibt: seine Videos kündigt nur die Brücke an, mit ihrer Adresse (Entscheidung in way.rs).
pub fn behind_bridge() -> bool {
    crate::way::now().bridge
}

/// Läuft dieser Node gerade als Brücke?
pub fn serving() -> bool {
    *MODE.lock().unwrap_or_else(|e| e.into_inner()) == "serve"
}

fn reach_json() -> String {
    match REACH.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        Some((ip, ok, why, t)) => format!(
            "{{\"ip\":{},\"ok\":{},\"why\":{},\"age\":{},\"port\":{}}}",
            crate::stats::json_str(ip),
            ok,
            crate::stats::json_str(why),
            t.elapsed().as_secs(),
            blob_port()
        ),
        None => "null".to_string(),
    }
}

/// Bittet die Brücke unter `addr` (Hello-Adresse), sich von außen mit unserem Blob-Port zu verbinden.
/// Gibt (öffentliche Adresse, erreichbar, Grund) zurück. Blockierend.
fn probe_blocking(addr: &str, port: u16) -> Result<(String, bool, String), String> {
    use std::io::{Read, Write};
    use std::net::{TcpStream, ToSocketAddrs};
    crate::anon::guard("Erreichbarkeitsprüfung")?;
    let sa = addr.to_socket_addrs().map_err(|e| e.to_string())?.next().ok_or("keine Adresse")?;
    let mut s = TcpStream::connect_timeout(&sa, Duration::from_secs(4)).map_err(|e| e.to_string())?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(3)));
    s.write_all(format!("PROBE {port}\n").as_bytes()).map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    s.take(256).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&buf).to_string();
    let line = text.lines().next().unwrap_or("");
    let mut it = line.split_whitespace();
    if it.next() != Some("PROBE") {
        return Err("Brücke kennt die Probe nicht (alte Version)".into());
    }
    match it.next() {
        Some("OK") => Ok((it.next().unwrap_or("").to_string(), true, String::new())),
        Some("NO") => {
            let why = it.next().unwrap_or("").to_string();
            let ip = it.next().unwrap_or("").to_string();
            // Nur „zu“ und „privat“ sagen etwas über den Anschluss. „langsam“ heißt: zu kurz nach der letzten Probe gefragt.
            if why != "zu" && why != "privat" {
                return Err(format!("keine Aussage: {why}"));
            }
            Ok((ip, false, why))
        }
        _ => Err("unlesbare Antwort".into()),
    }
}

/// Für die Selbstprüfung (selfcheck.rs): Brücken suchen, auch ohne Seeder-Rolle. Blockierend.
/// Gibt die Zahl der gefundenen Brücken zurück.
pub fn check_discover() -> usize {
    let own = BRIDGE_ID.lock().unwrap_or_else(|e| e.into_inner()).clone();
    discover_blocking(&own).len()
}

/// Für die Selbstprüfung: Rückruf-Probe jetzt, bei der ersten Brücke, die antwortet. Blockierend.
/// `Some((erreichbar, Grund))`, oder `None`, wenn keine Brücke die Probe beantworten konnte.
pub fn check_probe() -> Option<(bool, String)> {
    if crate::anon::on() {
        return None;
    }
    let port = blob_port();
    if port == 0 {
        return None;
    }
    let found = FOUND.lock().unwrap_or_else(|e| e.into_inner()).clone();
    probe_all(&found, port)
}

/// Fragt die Brücken der Reihe nach. „Erreichbar“ gilt sofort. „Zu“ gilt erst, wenn es eine zweite bestätigt oder es keine zweite
/// gibt: Der Fehler kann auch bei der ersten Brücke liegen.
fn probe_all(found: &[Found], port: u16) -> Option<(bool, String)> {
    if crate::limits::phone() {
        return None; // nimmt ohnehin keine Verbindungen an
    }
    let mut no: Option<(String, String)> = None;
    for f in found.iter().filter(|f| !f.addr.is_empty()) {
        match probe_blocking(&f.addr, port) {
            Ok((ip, ok, why)) => {
                info!("Rückruf-Probe über {}: {} ({}) {}", f.addr, if ok { "erreichbar" } else { "NICHT erreichbar" }, ip, why);
                if ok {
                    note_reach(ip, true, why.clone());
                    return Some((true, why));
                }
                let second = no.is_some();
                no = Some((ip, why));
                if second {
                    break;
                }
            }
            Err(e) => info!("Rückruf-Probe über {} nicht möglich: {e}", f.addr),
        }
    }
    no.map(|(ip, why)| {
        note_reach(ip, false, why.clone());
        (false, why)
    })
}

/// Alle 10 Minuten (und beim ersten Mal sofort) bei der schnellsten bekannten Brücke nachfragen.
fn probe_if_due(found: &[Found]) {
    {
        let r = REACH.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, _, _, t)) = r.as_ref() {
            if t.elapsed() < Duration::from_secs(600) {
                return;
            }
        }
    }
    let port = blob_port();
    if port == 0 {
        return;
    }
    probe_all(found, port);
}

// ───────────── Brücke ─────────────

/// Eigenes ALPN nur für das Verzeichnis: wer fragt, wird nicht als Seeder eingetragen (kein Platz, keine Last).
/// Erlaubt nur WHO und PING, und nur, wenn diese Node Verzeichnis ist (`offer_dir`).
const DIR_ALPN: &[u8] = b"lbry-node/dir/0";

/// Ist diese Brücke ein Verzeichnis? Ohne neue Einstellungen (alte Konfiguration) wie bisher immer.
fn dir_enabled() -> bool {
    let has = ["offer_seed", "offer_dir", "offer_onramp"]
        .iter()
        .any(|k| crate::settings::get(k).map(|v| !v.is_empty()).unwrap_or(false));
    !has || crate::settings::get("offer_dir").as_deref() == Some("1")
}

#[derive(Debug, Clone)]
struct DirProto(Arc<State>);

impl ProtocolHandler for DirProto {
    async fn accept(&self, conn: Connection) -> Result<(), AcceptError> {
        let st = self.0.clone();
        let mut n = 0u32;
        while let Ok((mut send, mut recv)) = conn.accept_bi().await {
            n += 1;
            if n > 60 {
                conn.close(4u32.into(), b"zu viele Anfragen");
                break;
            }
            let st = st.clone();
            tokio::spawn(async move {
                let resp = match recv.read_to_end(MAX_LINE).await {
                    Ok(b) => match String::from_utf8(b).map_err(|_| "kein UTF-8".to_string()).and_then(|t| parse_req(&t)) {
                        Ok(Req::Who(h)) if dir_enabled() => {
                            let mut v = holders_known(&st, &h).0;
                            v.truncate(8);
                            Resp::Peers(v)
                        }
                        Ok(Req::Who(_)) => Resp::No("kein Verzeichnis".into()),
                        Ok(Req::Ping) => Resp::Ok,
                        Ok(_) => Resp::No("nur WHO".into()),
                        Err(e) => Resp::No(e),
                    },
                    Err(_) => return,
                };
                let _ = send.write_all(encode_resp(&resp).as_bytes()).await;
                let _ = send.finish();
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
struct BridgeProto(Arc<State>);

impl ProtocolHandler for BridgeProto {
    async fn accept(&self, conn: Connection) -> Result<(), AcceptError> {
        let id = conn.remote_id().to_string();
        let st = self.0.clone();
        if invited_only() && !is_invited(&id) {
            info!("bridge: {} abgewiesen: nicht eingeladen", short(&id));
            conn.close(6u32.into(), "nur eingeladene Seeder".as_bytes());
            return Ok(());
        }
        let ok = st.reg.lock().unwrap_or_else(|e| e.into_inner()).connect(&id);
        if let Err(e) = ok {
            info!("bridge: {} abgewiesen: {}", short(&id), e);
            conn.close(1u32.into(), e.as_bytes());
            return Ok(());
        }
        let my = st.gen.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        if let Some((_, old)) = st.conns.lock().unwrap_or_else(|e| e.into_inner()).insert(id.clone(), (my, conn.clone())) {
            old.close(3u32.into(), b"ersetzt");
        }
        st.seen.lock().unwrap_or_else(|e| e.into_inner()).insert(id.clone(), Instant::now());
        info!("bridge: Seeder {} verbunden", short(&id));
        let t0 = now_secs();
        let b0 = day_get(&id);
        ip_set(&id, ip_of(&conn));
        log_line(&id, t0, t0, &ip_get(&id), 0, "verbunden");
        while let Ok((mut send, mut recv)) = conn.accept_bi().await {
            let st = st.clone();
            let id = id.clone();
            st.seen.lock().unwrap_or_else(|e| e.into_inner()).insert(id.clone(), Instant::now());
            tokio::spawn(async move {
                let n = {
                    let mut m = st.rate.lock().unwrap_or_else(|e| e.into_inner());
                    let e = m.entry(id.clone()).or_insert((Instant::now(), 0));
                    if e.0.elapsed() > Duration::from_secs(60) {
                        *e = (Instant::now(), 0);
                    }
                    e.1 += 1;
                    e.1
                };
                if n > REQ_PER_MIN * 3 {
                    warn!("bridge: Seeder {} sendet zu viele Anfragen, getrennt", short(&id));
                    if let Some((_, c)) = st.conns.lock().unwrap_or_else(|e| e.into_inner()).get(&id) {
                        c.close(4u32.into(), b"zu viele Anfragen");
                    }
                    return;
                }
                let resp = if n > REQ_PER_MIN {
                    Resp::No("zu viele Anfragen".into())
                } else { match recv.read_to_end(MAX_LINE).await {
                    Ok(b) => match String::from_utf8(b).map_err(|_| "kein UTF-8".to_string()).and_then(|t| parse_req(&t)) {
                        Ok(Req::Have(h)) => match st.reg.lock().unwrap_or_else(|e| e.into_inner()).have(&id, &unblocked(h)) {
                            Ok(n) => {
                                info!("bridge: {} meldet {} neue Hashes", short(&id), n);
                                if n > 0 {
                                    crate::dht::wake(); // gleich im DHT ankündigen, nicht erst im nächsten Takt
                                }
                                Resp::Ok
                            }
                            Err(e) => Resp::No(e),
                        },
                        Ok(Req::Gone(h)) => {
                            st.reg.lock().unwrap_or_else(|e| e.into_inner()).gone(&id, &h);
                            Resp::Ok
                        }
                        Ok(Req::Ann(h)) => match st.reg.lock().unwrap_or_else(|e| e.into_inner()).ann(&id, &unblocked(h)) {
                            Ok(_) => Resp::Ok,
                            Err(e) => Resp::No(e),
                        },
                        Ok(Req::Who(h)) => Resp::Peers(holders_known(&st, &h).0),
                        Ok(Req::Hello(w)) if w == FEATURE_VID => match st.reg.lock().unwrap_or_else(|e| e.into_inner()).hello(&id) {
                            Ok(()) => Resp::Ok,
                            Err(e) => Resp::No(e),
                        },
                        Ok(Req::Hello(_)) => Resp::No("kenne ich nicht".into()),
                        Ok(Req::Vid(v)) => {
                            let v: Vec<(String, String)> = v.into_iter().filter(|(sd, _)| !is_blocked(sd)).collect();
                            let r = st.reg.lock().unwrap_or_else(|e| e.into_inner()).vid(&id, &v);
                            match r {
                                Ok((n, full)) => {
                                    info!("bridge: {} meldet {} neue Videos", short(&id), n);
                                    if n > 0 {
                                        crate::dht::wake();
                                    }
                                    if full { Resp::No(FULL.into()) } else { Resp::Ok }
                                }
                                Err(e) => Resp::No(e),
                            }
                        }
                        Ok(Req::Has(_)) => Resp::No("nur Seeder liefern".into()),
                        Ok(Req::Get(_)) => Resp::No("nur Seeder liefern".into()),
                        Ok(Req::Ping) => Resp::Ok,
                        Err(e) => Resp::No(e),
                    },
                    Err(_) => return,
                } };
                let _ = send.write_all(encode_resp(&resp).as_bytes()).await;
                let _ = send.finish();
            });
        }
        log_line(&id, t0, now_secs(), &ip_get(&id), day_get(&id).saturating_sub(b0), "getrennt");
        // Nur aufräumen, wenn nicht schon eine neuere Verbindung desselben Seeders übernommen hat.
        let mut conns = st.conns.lock().unwrap_or_else(|e| e.into_inner());
        if conns.get(&id).map(|(g, _)| *g) == Some(my) {
            conns.remove(&id);
            drop(conns);
            st.reg.lock().unwrap_or_else(|e| e.into_inner()).disconnect(&id);
            st.seen.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
            ip_forget(&id);
            info!("bridge: Seeder {} getrennt", short(&id));
        }
        Ok(())
    }
}

/// Feste UDP-Portnummer für iroh (Einstellung `iroh_udp_port`, Standard 7843, 0 = zufällig wie bisher).
/// Nur mit festem Port kann der Router (UPnP/NAT-PMP) ihn freigeben.
fn iroh_udp_port() -> u16 {
    crate::settings::get("iroh_udp_port").and_then(|v| v.trim().parse::<u16>().ok()).unwrap_or(7843)
}

// ───────────── iroh-Adressen über das LBRY-DHT ─────────────
// Ergänzt die Adresssuche von iroh: Ist eine ID nicht über n0 zu finden, fragt die Node das DHT (siehe dht::iroh_find).
// Veröffentlicht wird die eigene Adresse (IP kommt vom DHT, Port ist der iroh-UDP-Port). Einstellung `iroh_dht` (Standard an).

fn iroh_dht_on() -> bool {
    crate::settings::get("iroh_dht").map(|v| v.trim() != "0").unwrap_or(true) && !crate::anon::on()
}

/// Zwischenspeicher der DHT-Suchen: Treffer 10 Minuten, Fehlschläge 5 Minuten; höchstens 2000 IDs.
/// So löst auch eine Flut von Verbindungsversuchen zu unbekannten IDs nur wenige DHT-Anfragen aus.
static DHT_CACHE: Mutex<Option<HashMap<[u8; 32], (Instant, Vec<(std::net::Ipv4Addr, u16)>)>>> = Mutex::new(None);

fn dht_find_cached(id: [u8; 32]) -> Vec<(std::net::Ipv4Addr, u16)> {
    {
        let g = DHT_CACHE.lock().unwrap();
        if let Some((t, v)) = g.as_ref().and_then(|m| m.get(&id)) {
            let ttl = if v.is_empty() { Duration::from_secs(300) } else { Duration::from_secs(600) };
            if t.elapsed() < ttl {
                return v.clone();
            }
        }
    }
    let v = crate::dht::iroh_find(&id);
    let mut g = DHT_CACHE.lock().unwrap();
    let m = g.get_or_insert_with(HashMap::new);
    if m.len() >= 2000 {
        m.retain(|_, (t, _)| t.elapsed() < Duration::from_secs(300));
        if m.len() >= 2000 {
            m.clear();
        }
    }
    m.insert(id, (Instant::now(), v.clone()));
    v
}

#[derive(Debug, Clone)]
struct DhtLookup;

impl AddressLookup for DhtLookup {
    fn resolve(&self, endpoint_id: EndpointId) -> Option<n0_future::boxed::BoxStream<Result<Item, iroh::address_lookup::Error>>> {
        if !iroh_dht_on() {
            return None;
        }
        use n0_future::StreamExt;
        let id = *endpoint_id.as_bytes();
        let fut = async move {
            let found = tokio::task::spawn_blocking(move || {
                if !crate::dht::wait_ready(Duration::from_secs(3)) {
                    return Vec::new();
                }
                dht_find_cached(id)
            })
            .await
            .unwrap_or_default();
            if found.is_empty() {
                return None;
            }
            let addrs: Vec<std::net::SocketAddr> = found.into_iter().map(|(ip, p)| std::net::SocketAddr::from((ip, p))).collect();
            info!("iroh-DHT: {} Adresse(n) für {} gefunden", addrs.len(), &endpoint_id.to_string()[..8]);
            Some(Ok(Item::new(EndpointInfo::new(endpoint_id).with_ip_addrs(addrs), "lbry-dht", None)))
        };
        Some(n0_future::stream::once_future(fut).filter_map(|x| x).boxed())
    }
}

/// Kündigt die eigene iroh-Adresse im DHT an: ein Eintrag je Node (nicht je Blob), alle 6 Stunden; er bleibt dort 24 Stunden.
fn spawn_dht_announcer(ep: &Endpoint) {
    if crate::limits::phone() {
        return;
    }
    let id = *ep.id().as_bytes();
    let port = ep.bound_sockets().iter().find(|a| a.is_ipv4()).map(|a| a.port()).unwrap_or(0);
    if port == 0 {
        return;
    }
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(45)).await;
        loop {
            if iroh_dht_on() {
                let r = tokio::task::spawn_blocking(move || {
                    if !crate::dht::wait_ready(Duration::from_secs(5)) {
                        return Err("DHT nicht bereit".to_string());
                    }
                    crate::dht::iroh_announce(&id, port)
                })
                .await;
                match r {
                    Ok(Ok(n)) => info!("iroh-DHT: Adresse (UDP {port}) bei {n} Nodes angekündigt"),
                    Ok(Err(e)) => info!("iroh-DHT: Ankündigung ohne Erfolg: {e}"),
                    Err(_) => {}
                }
            }
            let (t, moves) = (Instant::now(), crate::dht::moves());
            while t.elapsed() < Duration::from_secs(6 * 3600) && crate::dht::moves() == moves {
                tokio::time::sleep(Duration::from_secs(60)).await;
            }
        }
    });
}

/// Sendeverfahren der iroh-Verbindungen: BBR statt CUBIC, auf beiden Seiten einer Brücke und auf dem Handy.
///
/// CUBIC sendet, bis Pakete verloren gehen: Es füllt erst alle Puffer im Router und im Mobilfunk und hält danach jeden Verlust
/// für einen Stau. Gemessen über nachgestellte Leitungen (30 bis 80 ms Laufzeit):
///  * 300 Mbit/s mit 0,1 % Verlust: 18 gegen 249 Mbit/s
///  * 8 Mbit/s hoch mit großem Puffer: Wartezeit für alles andere auf der Leitung im Mittel 1437 gegen 7 ms
///  * ohne Verlust ist BBR etwa 7 % langsamer und braucht beim Senden mehr Rechenzeit (rund 20 gegen 14 ms je Blob)
/// `LBRY_QUIC_CC=cubic` nimmt wieder das alte Verfahren.
fn transport() -> iroh::endpoint::QuicTransportConfig {
    let b = iroh::endpoint::QuicTransportConfig::builder();
    if std::env::var("LBRY_QUIC_CC").as_deref() == Ok("cubic") {
        return b.build();
    }
    b.congestion_controller_factory(std::sync::Arc::new(noq_proto::congestion::Bbr3Config::default())).build()
}

fn builder() -> iroh::endpoint::Builder {
    Endpoint::builder(presets::N0).transport_config(transport())
}

/// Endpunkt binden: zuerst mit festem UDP-Port (IPv4 und IPv6), klappt das nicht, wie bisher mit zufälligem Port.
/// Danach wird der Port beim Router zur Freigabe angemeldet.
async fn bind_endpoint(role: &str) -> Result<Endpoint, String> {
    crate::anon::guard("iroh")?;
    let port = iroh_udp_port();
    let mut tried = String::new();
    if port != 0 {
        let fixed = (|| -> Result<_, String> {
            let b = builder().secret_key(load_key()).address_lookup(DhtLookup);
            let b = b.bind_addr(std::net::SocketAddr::from((std::net::Ipv4Addr::UNSPECIFIED, port))).map_err(|e| e.to_string())?;
            b.bind_addr(std::net::SocketAddr::from((std::net::Ipv6Addr::UNSPECIFIED, port))).map_err(|e| e.to_string())
        })();
        match fixed {
            Ok(b) => match b.bind().await {
                Ok(ep) => {
                    info!("{role}: iroh-UDP-Port {port} fest");
                    crate::portmap::add_extra(port, "UDP");
                    spawn_dht_announcer(&ep);
                    return Ok(ep);
                }
                Err(e) => tried = format!("fester Port {port}: {e}"),
            },
            Err(e) => tried = format!("fester Port {port}: {e}"),
        }
        // Rechner ohne IPv6: den festen Port wenigstens nur mit IPv4 versuchen, damit Freigabe und Adresse stabil bleiben.
        // Der abgebrochene Versuch gibt den Port manchmal erst kurz danach frei, deshalb mehrmals.
        for wait in [0u64, 200, 500, 1000, 2000] {
            tokio::time::sleep(Duration::from_millis(wait)).await;
            let v4 = builder()
                .secret_key(load_key())
                .address_lookup(DhtLookup)
                .bind_addr(std::net::SocketAddr::from((std::net::Ipv4Addr::UNSPECIFIED, port)))
                .map_err(|e| e.to_string());
            if let Ok(b) = v4 {
                if let Ok(ep) = b.bind().await {
                    info!("{role}: iroh-UDP-Port {port} fest (nur IPv4; {tried})");
                    crate::portmap::add_extra(port, "UDP");
                    spawn_dht_announcer(&ep);
                    return Ok(ep);
                }
            }
        }
        warn!("{role}: {tried}; nehme zufälligen Port");
    }
    let ep = builder().secret_key(load_key()).address_lookup(DhtLookup).bind().await.map_err(|e| e.to_string())?;
    spawn_dht_announcer(&ep);
    Ok(ep)
}

// ───────────── Zugang, Protokoll und Sperrliste ─────────────

static SEEN_IP: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn is_id64(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Feste Brücke: `ID` oder `ID@IP:PORT`. Mit Adresse klappt die Verbindung auch dann, wenn die n0-Server
/// (Auflösung der ID per DNS, Relay) nicht erreichbar sind. Gibt (ID, Adresse) zurück.
pub fn split_pinned(s: &str) -> Result<(String, Option<std::net::SocketAddr>), String> {
    let (id, addr) = match s.trim().split_once('@') {
        Some((i, a)) => (i.trim(), Some(a.trim())),
        None => (s.trim(), None),
    };
    let id = id.to_ascii_lowercase();
    if !is_id64(&id) {
        return Err("Brücken-ID: 64 Zeichen (Ziffern und Buchstaben a bis f), so wie die Brücke sie anzeigt. Optional mit @IP:Port dahinter.".into());
    }
    let addr = match addr {
        None => None,
        Some(a) => Some(a.parse::<std::net::SocketAddr>().map_err(|_| "Adresse hinter dem @ muss IP:Port sein, zum Beispiel 203.0.113.5:7843".to_string())?),
    };
    Ok((id, addr))
}

static ADDR_HINTS: Mutex<Option<HashMap<String, std::net::SocketAddr>>> = Mutex::new(None);

fn hint_set(id: &str, a: std::net::SocketAddr) {
    ADDR_HINTS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(id.to_string(), a);
}

fn hint_get(id: &str) -> Option<std::net::SocketAddr> {
    ADDR_HINTS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(id).copied())
}

/// Nur eingeladene Seeder (Einstellung `bridge_access` = invited).
fn invited_only() -> bool {
    crate::settings::get("bridge_access").as_deref() == Some("invited")
}

fn is_invited(id: &str) -> bool {
    std::fs::read_to_string(INVITE_FILE).map(|t| t.lines().any(|l| l.trim() == id)).unwrap_or(false)
}

/// Wie lange das Protokoll bleibt, in Tagen (Standard 365, höchstens 1095).
fn log_days() -> u64 {
    crate::settings::get_u64("bridge_log_days").unwrap_or(365).clamp(1, 1095)
}

fn clean_ip(t: &str) -> String {
    t.chars().filter(|c| c.is_ascii_hexdigit() || matches!(c, '.' | ':' | '[' | ']')).collect()
}

/// IP-Adresse des Seeders, soweit eine direkte Verbindung besteht (über Relay ist keine bekannt).
fn ip_of(conn: &Connection) -> String {
    let list = conn.paths();
    let mut any = String::new();
    for p in list.iter() {
        if p.is_ip() {
            let t = clean_ip(&format!("{:?}", p.remote_addr()));
            if p.is_selected() {
                return t;
            }
            if any.is_empty() {
                any = t;
            }
        }
    }
    any
}

fn ip_set(id: &str, ip: String) {
    if ip.is_empty() {
        return;
    }
    let mut g = SEEN_IP.lock().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(HashMap::new).insert(id.to_string(), ip);
}

fn ip_get(id: &str) -> String {
    SEEN_IP.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(id).cloned()).unwrap_or_default()
}

fn ip_forget(id: &str) {
    if let Some(m) = SEEN_IP.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        m.remove(id);
    }
}

/// Eine Zeile ins Protokoll: Beginn, Ende (Unix-Sekunden), Seeder-ID, IP, Bytes der Sitzung, Art.
fn log_line(id: &str, t0: u64, t1: u64, ip: &str, bytes: u64, kind: &str) {
    use std::io::Write;
    let line = format!("{}\t{}\t{}\t{}\t{}\t{}\n", t0, t1, id, if ip.is_empty() { "-" } else { ip }, bytes, kind);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(LOG_FILE) {
        let _ = f.write_all(line.as_bytes());
    }
}

/// Zeilen löschen, die älter als die eingestellte Aufbewahrung sind.
fn log_trim() {
    let cut = now_secs().saturating_sub(log_days() * 86400);
    let Ok(t) = std::fs::read_to_string(LOG_FILE) else { return };
    let keep: String = t
        .lines()
        .filter(|l| l.split('\t').nth(1).and_then(|x| x.parse::<u64>().ok()).map(|ts| ts >= cut).unwrap_or(false))
        .map(|l| format!("{l}\n"))
        .collect();
    if keep.len() != t.len() {
        let tmp = format!("{LOG_FILE}.tmp");
        if std::fs::write(&tmp, &keep).is_ok() {
            let _ = std::fs::rename(&tmp, LOG_FILE);
        }
    }
}

fn blocked_set() -> HashSet<String> {
    std::fs::read_to_string(BLOCK_FILE).map(|t| t.lines().map(|l| l.trim().to_ascii_lowercase()).filter(|l| !l.is_empty()).collect()).unwrap_or_default()
}

fn is_blocked(h: &str) -> bool {
    let b = blocked_set();
    !b.is_empty() && b.contains(&h.to_ascii_lowercase())
}

fn unblocked(h: Vec<String>) -> Vec<String> {
    let b = blocked_set();
    if b.is_empty() {
        return h;
    }
    h.into_iter().filter(|x| !b.contains(&x.to_ascii_lowercase())).collect()
}

/// Eingeladene Seeder und Zugangsart für die UI (GET /api/bridge/invited).
pub fn invited_json() -> String {
    let t = std::fs::read_to_string(INVITE_FILE).unwrap_or_default();
    let ids: Vec<String> = t.lines().map(str::trim).filter(|l| !l.is_empty()).map(crate::stats::json_str).collect();
    format!(
        "{{\"ok\":true,\"access\":{},\"log_days\":{},\"invited\":[{}]}}",
        crate::stats::json_str(if invited_only() { "invited" } else { "open" }),
        log_days(),
        ids.join(",")
    )
}

/// Seeder einladen oder die Einladung zurücknehmen (POST /api/bridge/invite).
pub fn set_invited(id: &str, on: bool) -> Result<(), String> {
    let id = id.trim().to_ascii_lowercase();
    if !is_id64(&id) {
        return Err("Seeder-ID: 64 Zeichen (Ziffern und Buchstaben a bis f)".into());
    }
    let t = std::fs::read_to_string(INVITE_FILE).unwrap_or_default();
    let mut ids: Vec<String> = t.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && *l != id).collect();
    if on {
        ids.push(id);
    }
    ids.sort();
    ids.dedup();
    let tmp = format!("{INVITE_FILE}.tmp");
    let body: String = ids.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, INVITE_FILE).map_err(|e| e.to_string())?;
    apply_now();
    Ok(())
}

/// Sperrliste für Inhalte (GET /api/bridge/blocked).
pub fn blocked_json() -> String {
    let mut v: Vec<String> = blocked_set().into_iter().collect();
    v.sort();
    let rows: Vec<String> = v.iter().map(|h| crate::stats::json_str(h)).collect();
    format!("{{\"ok\":true,\"blocked\":[{}]}}", rows.join(","))
}

/// Hash sperren oder freigeben (POST /api/bridge/block). Gesperrte Hashes werden nicht angenommen, nicht angekündigt
/// und nicht über die Brücke geholt.
pub fn set_blocked(hash: &str, on: bool) -> Result<(), String> {
    let h = hash.trim().to_ascii_lowercase();
    if !is_hash(&h) {
        return Err("Hash: 96 Zeichen (Ziffern und Buchstaben a bis f)".into());
    }
    let mut s = blocked_set();
    if on {
        s.insert(h.clone());
    } else {
        s.remove(&h);
    }
    let mut v: Vec<String> = s.into_iter().collect();
    v.sort();
    let tmp = format!("{BLOCK_FILE}.tmp");
    let body: String = v.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, BLOCK_FILE).map_err(|e| e.to_string())?;
    if on {
        if let Some(st) = state() {
            let mut r = st.reg.lock().unwrap_or_else(|e| e.into_inner());
            let ids: Vec<String> = r.list().iter().map(|x| x.id.clone()).collect();
            for id in ids {
                r.gone(&id, std::slice::from_ref(&h));
            }
        }
    }
    Ok(())
}

/// Letzte Zeilen des Sitzungsprotokolls (GET /api/bridge/log), neueste zuerst.
pub fn log_json(limit: usize) -> String {
    let t = std::fs::read_to_string(LOG_FILE).unwrap_or_default();
    let rows: Vec<String> = t
        .lines()
        .rev()
        .take(limit.clamp(1, 1000))
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() < 6 {
                return None;
            }
            Some(format!(
                "{{\"from\":{},\"to\":{},\"id\":{},\"ip\":{},\"bytes\":{},\"kind\":{}}}",
                f[0].parse::<u64>().unwrap_or(0),
                f[1].parse::<u64>().unwrap_or(0),
                crate::stats::json_str(f[2]),
                crate::stats::json_str(f[3]),
                f[4].parse::<u64>().unwrap_or(0),
                crate::stats::json_str(f[5])
            ))
        })
        .collect();
    format!("{{\"ok\":true,\"days\":{},\"rows\":[{}]}}", log_days(), rows.join(","))
}

fn short(id: &str) -> String {
    id.chars().take(10).collect()
}

async fn run_bridge() {
    let ep = match bind_endpoint("bridge").await {
        Ok(e) => e,
        Err(e) => {
            warn!("bridge: Endpoint: {e}");
            return;
        }
    };
    let st = Arc::new(State {
        reg: Mutex::new(Registry::new(limits_from_settings())),
        conns: Mutex::new(HashMap::new()),
        seen: Mutex::new(HashMap::new()),
        rate: Mutex::new(HashMap::new()),
        gen: std::sync::atomic::AtomicU64::new(0),
    });
    if let Ok(t) = std::fs::read_to_string(BAN_FILE) {
        let mut r = st.reg.lock().unwrap_or_else(|e| e.into_inner());
        for id in t.lines().map(str::trim).filter(|l| !l.is_empty()) {
            r.ban(id);
        }
    }
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(st.clone());
    apply_now();
    // Wächter: Seeder, die lange nichts von sich hören ließen, werden getrennt (Handy eingeschlafen, Netz weg).
    {
        let st = st.clone();
        tokio::spawn(async move {
            let mut ticks: u64 = 0;
            loop {
                tokio::time::sleep(Duration::from_secs(30)).await;
                apply_now();
                {
                    let cs: Vec<(String, Connection)> =
                        st.conns.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|(k, (_, c))| (k.clone(), c.clone())).collect();
                    for (k, c) in cs {
                        ip_set(&k, ip_of(&c));
                    }
                }
                ticks += 1;
                if ticks % 720 == 1 {
                    log_trim();
                }
                let stale: Vec<String> =
                    st.seen.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|(_, t)| t.elapsed() > IDLE_MAX).map(|(k, _)| k.clone()).collect();
                for id in stale {
                    if let Some((_, c)) = st.conns.lock().unwrap_or_else(|e| e.into_inner()).get(&id) {
                        warn!("bridge: Seeder {} still seit {} s, getrennt", short(&id), IDLE_MAX.as_secs());
                        c.close(2u32.into(), b"still");
                    }
                }
            }
        });
    }
    let gossip = crate::feed_net::make_gossip(&ep);
    let mut rb = Router::builder(ep.clone()).accept(ALPN, BridgeProto(st.clone())).accept(DIR_ALPN, DirProto(st));
    if let Some(g) = &gossip {
        rb = rb.accept(iroh_gossip::ALPN, g.clone()).accept(crate::feed_img::ALPN, crate::feed_img::ImgProto).accept(crate::feed_meet::ALPN, crate::feed_meet::MeetProto).accept(crate::plive::ALPN, crate::plive::LiveProto).accept(crate::plive::SPEED_ALPN, crate::plive::SpeedProto);
    }
    let router = rb.spawn();
    if let Some(g) = gossip {
        crate::feed_net::attach(ep, g);
    }
    // Höchstens 20 s auf das n0-Relay warten. Ist es nicht erreichbar (Ausfall, Sperre), geht die Brücke trotzdem in Betrieb:
    // Seeder mit ID@IP:Port finden sie auch ohne n0, und die Ankündigung im DHT hängt nicht an n0.
    if tokio::time::timeout(Duration::from_secs(20), router.endpoint().online()).await.is_err() {
        warn!("bridge: kein n0-Relay erreichbar, mache ohne Relay weiter");
    }
    let id = router.endpoint().id().to_string();
    let _ = std::fs::write(ID_FILE, &id);
    *BRIDGE_ID.lock().unwrap_or_else(|e| e.into_inner()) = id.clone();
    info!("bridge: bereit. Brücken-ID (auch in {ID_FILE}): {id}");
    start_hello(id.clone());
    // Im DHT ankündigen (nur mit öffentlicher IP) und andere Brücken kennenlernen, damit der Hello sie weitergeben kann.
    {
        let id = id.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(60)).await;
            loop {
                let own = id.clone();
                let _ = tokio::task::spawn_blocking(move || {
                    if crate::dht::own_public_ip().is_some() {
                        match crate::dht::bridge_announce() {
                            Ok(n) => info!("bridge: im DHT angekündigt, {n} Nodes haben gespeichert"),
                            Err(e) => info!("bridge: Ankündigung im DHT fehlgeschlagen: {e}"),
                        }
                    } else {
                        info!("bridge: keine öffentliche IP erkannt, keine Ankündigung im DHT");
                    }
                    let f = discover_blocking(&own);
                    info!("bridge: {} andere Brücken bekannt", f.len());
                })
                .await;
                tokio::time::sleep(Duration::from_secs(20 * 60)).await;
            }
        });
    }
    std::future::pending::<()>().await;
}

/// Blockierend: holt einen Blob über einen verbundenen Seeder, prüft SHA-384, legt ihn in `blobs/` ab.
/// None, wenn kein Seeder ihn hat, die Zeit abläuft oder die Brücke nicht läuft.
// ───────────── Limits und Regeln je Seeder ─────────────

const POLICY_FILE: &str = "bridge_seeders.tsv";

/// Höchstens ein Zehntel des Arbeitsspeichers für das Verzeichnis aller Seeder (rund 100 Byte je Eintrag).
fn total_cap() -> usize {
    let kb = std::fs::read_to_string("/proc/meminfo").ok().and_then(|t| t.lines().find(|l| l.starts_with("MemTotal:")).and_then(|l| l.split_whitespace().nth(1)?.parse::<usize>().ok()));
    kb.map(|k| (k * 1024 / 10 / 100).clamp(200_000, 20_000_000)).unwrap_or(2_000_000)
}

fn limits_from_settings() -> Limits {
    let d = Limits::default();
    Limits {
        max_seeders: crate::settings::get_u64("bridge_max_seeders").map(|n| n as usize).unwrap_or(d.max_seeders),
        // 20 000 war die frühere Voreinstellung (etwa 40 GB) und steht bei vielen noch gespeichert
        max_hashes_per_seeder: crate::settings::get_u64("bridge_cap_hashes").filter(|n| *n != 20_000).map(|n| n as usize).unwrap_or(d.max_hashes_per_seeder),
        max_total: total_cap(),
        max_strikes: d.max_strikes,
    }
}

/// Zeilen: ID, Name, Obergrenze Blobs (leer = Voreinstellung), Bandbreite kbit/s (leer = Voreinstellung), gesperrt (0/1), eigenes Gerät (0/1, fehlt in älteren Dateien).
fn load_policies() -> HashMap<String, Policy> {
    let mut m = HashMap::new();
    let Ok(t) = std::fs::read_to_string(POLICY_FILE) else { return m };
    for l in t.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() < 5 || f[0].len() != 64 || !f[0].bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            continue;
        }
        m.insert(
            f[0].to_string(),
            Policy {
                name: f[1].chars().filter(|c| !c.is_control()).take(40).collect(),
                cap_hashes: f[2].parse().ok(),
                bw_kbit: f[3].parse().ok(),
                blocked: f[4] == "1",
                home: f.get(5) == Some(&"1"),
            },
        );
    }
    m
}

fn save_policies(m: &HashMap<String, Policy>) -> Result<(), String> {
    let mut ids: Vec<&String> = m.keys().collect();
    ids.sort();
    let mut t = String::new();
    for id in ids {
        let p = &m[id];
        t.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            id,
            p.name.replace(['\t', '\n', '\r'], " "),
            p.cap_hashes.map(|n| n.to_string()).unwrap_or_default(),
            p.bw_kbit.map(|n| n.to_string()).unwrap_or_default(),
            p.blocked as u8,
            p.home as u8
        ));
    }
    let tmp = format!("{POLICY_FILE}.tmp");
    std::fs::write(&tmp, t).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, POLICY_FILE).map_err(|e| e.to_string())
}

/// Einstellungen und Regeln in die laufende Brücke übernehmen (ohne Neustart).
fn apply_now() {
    let Some(st) = state() else { return };
    let pol = load_policies();
    let kicked: Vec<String> = pol.iter().filter(|(_, p)| p.blocked).map(|(id, _)| id.clone()).collect();
    {
        let mut r = st.reg.lock().unwrap_or_else(|e| e.into_inner());
        r.set_limits(limits_from_settings());
        r.set_policies(pol);
    }
    for id in kicked {
        if let Some((_, c)) = st.conns.lock().unwrap_or_else(|e| e.into_inner()).get(&id) {
            c.close(5u32.into(), b"gesperrt");
        }
    }
    if invited_only() {
        let all: Vec<(String, Connection)> = st.conns.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|(k, (_, c))| (k.clone(), c.clone())).collect();
        for (id, c) in all {
            if !is_invited(&id) {
                c.close(6u32.into(), "nur eingeladene Seeder".as_bytes());
            }
        }
    }
}

/// Seederliste für die UI (GET /api/bridge/seeders).
pub fn seeders_json() -> String {
    let Some(st) = state() else { return "{\"ok\":true,\"seeders\":[]}".to_string() };
    let list = st.reg.lock().unwrap_or_else(|e| e.into_inner()).list();
    let rows: Vec<String> = list
        .iter()
        .map(|s| {
            format!(
                "{{\"id\":{},\"name\":{},\"connected\":{},\"hashes\":{},\"videos\":{},\"strikes\":{},\"cap\":{},\"bw\":{},\"blocked\":{},\"home\":{},\"bytes_today\":{},\"peak\":{},\"eff\":{}}}",
                crate::stats::json_str(&s.id),
                crate::stats::json_str(&s.policy.name),
                s.connected,
                s.hashes,
                s.videos.map(|n| n.to_string()).unwrap_or("null".into()),
                s.strikes,
                s.policy.cap_hashes.map(|n| n.to_string()).unwrap_or("null".into()),
                s.policy.bw_kbit.map(|n| n.to_string()).unwrap_or("null".into()),
                s.policy.blocked,
                s.policy.home,
                day_get(&s.id),
                seeder_peak_kbit(&s.id),
                seeder_bw_kbit(&s.id)
            )
        })
        .collect();
    format!("{{\"ok\":true,\"seeders\":[{}]}}", rows.join(","))
}

/// Regel für einen Seeder setzen (POST /api/bridge/seeder). Leere Werte = Voreinstellung; ohne `home` bleibt die Markierung, wie sie ist.
pub fn set_seeder(id: &str, name: &str, cap: &str, bw: &str, blocked: bool, home: Option<bool>) -> Result<(), String> {
    if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return Err("Seeder-ID: 64 Zeichen (Ziffern und Buchstaben a bis f)".into());
    }
    let cap_hashes = if cap.trim().is_empty() { None } else { Some(cap.trim().parse::<usize>().map_err(|_| "Obergrenze: ganze Zahl".to_string())?) };
    let bw_kbit = if bw.trim().is_empty() { None } else { Some(bw.trim().parse::<u32>().map_err(|_| "Bandbreite: ganze Zahl in kbit/s".to_string())?) };
    let mut m = load_policies();
    let home = home.unwrap_or_else(|| m.get(id).map(|p| p.home).unwrap_or(false));
    let empty = name.trim().is_empty() && cap_hashes.is_none() && bw_kbit.is_none() && !blocked && !home;
    if empty {
        m.remove(id);
    } else {
        m.insert(id.to_string(), Policy { name: name.trim().chars().take(40).collect(), cap_hashes, bw_kbit, blocked, home });
    }
    save_policies(&m)?;
    apply_now();
    Ok(())
}

// Bandbreite: je Seeder die frühestmögliche nächste Abholung, dazu gesamt für den Onramp.
static BW_NEXT: Mutex<Option<HashMap<String, Instant>>> = Mutex::new(None);
static BW_ALL_NEXT: Mutex<Option<Instant>> = Mutex::new(None);
static BW_DAY: Mutex<Option<(u64, HashMap<String, u64>)>> = Mutex::new(None);
fn day_no() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86400).unwrap_or(0)
}
fn day_add(id: &str, n: u64) {
    let mut g = BW_DAY.lock().unwrap_or_else(|e| e.into_inner());
    let d = day_no();
    if g.as_ref().map(|x| x.0 != d).unwrap_or(true) {
        *g = Some((d, HashMap::new()));
    }
    *g.as_mut().unwrap().1.entry(id.to_string()).or_insert(0) += n;
}
fn day_get(id: &str) -> u64 {
    let g = BW_DAY.lock().unwrap_or_else(|e| e.into_inner());
    match g.as_ref() {
        Some((d, m)) if *d == day_no() => m.get(id).copied().unwrap_or(0),
        _ => 0,
    }
}

/// Wartezeit, bis `kbit` wieder Platz hat (0 = jetzt). `kbit` = 0: unbegrenzt.
fn wait_for(next: Option<Instant>) -> Duration {
    next.map(|t| t.saturating_duration_since(Instant::now())).unwrap_or(Duration::ZERO)
}
fn bump(next: &mut Option<Instant>, bytes: u64, kbit: u64) {
    if kbit == 0 {
        return;
    }
    let secs = (bytes * 8) as f64 / (kbit as f64 * 1000.0);
    let base = next.filter(|t| *t > Instant::now()).unwrap_or_else(Instant::now);
    *next = Some(base + Duration::from_secs_f64(secs));
}
/// Zuletzt gemessene Liefergeschwindigkeiten (kbit/s) je Seeder, nur größere Blobs (kleine messen nur die Latenz).
static SPEEDS: Mutex<Option<HashMap<String, Vec<u64>>>> = Mutex::new(None);

fn speed_sample(id: &str, bytes: usize, took: Duration) {
    if bytes < 256 * 1024 || took.as_millis() == 0 {
        return;
    }
    let kbit = (bytes as f64 * 8.0 / 1000.0 / took.as_secs_f64()) as u64;
    let mut g = SPEEDS.lock().unwrap_or_else(|e| e.into_inner());
    let v = g.get_or_insert_with(HashMap::new).entry(id.to_string()).or_default();
    v.push(kbit);
    if v.len() > 20 {
        v.remove(0);
    }
}

/// Beste Liefergeschwindigkeit der letzten Messungen (0 = noch keine).
fn seeder_peak_kbit(id: &str) -> u64 {
    SPEEDS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(id)).and_then(|v| v.iter().max().copied()).unwrap_or(0)
}

/// Grenze für einen Seeder in kbit/s: eigene Regel, sonst Anteil der gemessenen Geschwindigkeit, sonst feste Voreinstellung.
fn seeder_bw_kbit(id: &str) -> u64 {
    let pol = state().map(|s| s.reg.lock().unwrap_or_else(|e| e.into_inner()).policy(id)).unwrap_or_default();
    if let Some(n) = pol.bw_kbit {
        return n as u64;
    }
    let pct = crate::settings::get_u64("bridge_seed_bw_pct").unwrap_or(0);
    let peak = seeder_peak_kbit(id);
    if pct > 0 && peak > 0 {
        return (peak * pct / 100).max(64);
    }
    crate::settings::get_u64("bridge_seed_bw_kbit").unwrap_or(0)
}

/// Gesamtgrenze des Onramps in kbit/s: Anteil der gemessenen Upload-Leitung, sonst fester Wert.
fn onramp_bw_kbit() -> u64 {
    let pct = crate::settings::get_u64("bridge_bw_pct").unwrap_or(0);
    let line = crate::settings::get_u64("line_up_kbit").unwrap_or(0);
    if pct > 0 && line > 0 {
        return (line * pct / 100).max(64);
    }
    crate::settings::get_u64("bridge_bw_kbit").unwrap_or(0)
}

/// Darf diese Brücke an alte Clients ausliefern? Mit der Karte „Was bietest du an?“ nur bei gesetztem Onramp,
/// ohne neue Einstellungen (alte Konfiguration) wie bisher immer.
fn onramp_enabled() -> bool {
    let has = ["offer_seed", "offer_dir", "offer_onramp"]
        .iter()
        .any(|k| crate::settings::get(k).map(|v| !v.is_empty()).unwrap_or(false));
    !has || crate::settings::get("offer_onramp").as_deref() == Some("1")
}
static ONRAMP_DAY: Mutex<(u64, u64)> = Mutex::new((0, 0));
/// Tageslimit der Auslieferung (MB, 0 = unbegrenzt). Prüft vor dem Holen, zählt nach dem Liefern.
fn onramp_has_room() -> bool {
    let lim = crate::settings::get_u64("onramp_mb_day").unwrap_or(20480) * 1_048_576;
    let day = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86400).unwrap_or(0);
    let mut g = ONRAMP_DAY.lock().unwrap_or_else(|e| e.into_inner());
    if g.0 != day {
        *g = (day, 0);
    }
    lim == 0 || g.1 < lim
}
fn onramp_count(n: u64) {
    ONRAMP_DAY.lock().unwrap_or_else(|e| e.into_inner()).1 += n;
}

/// Nachlauf: eine zu langsame Übertragung darf noch bis zu NACHLAUF_MAX weiterlaufen.
/// Kommt der Blob mit richtigem Hash an, wird er gespeichert (mit Ablauf im Onramp-Zwischenspeicher),
/// damit der nächste Versuch des Clients ihn sofort bekommt.
const NACHLAUF_MAX: Duration = Duration::from_secs(90);
fn nachlauf(mut task: tokio::task::JoinHandle<Result<Vec<u8>, String>>, hash: String, id: String) {
    tokio::spawn(async move {
        match tokio::time::timeout(NACHLAUF_MAX, &mut task).await {
            Ok(Ok(Ok(data))) if crate::blob::hash_hex(&data) == hash => {
                let limit_gb = crate::config::NodeConfig::limit_gb();
                let had = crate::network::Network::have(&hash);
                match crate::network::Network::save_blob(limit_gb, &hash, &data) {
                    Ok(()) => {
                        if !had {
                            crate::onramp_cache::register(&hash, data.len() as u64);
                        }
                        info!("bridge: {} im Nachlauf über {} geholt und gespeichert ({} B)", short(&hash), short(&id), data.len());
                    }
                    Err(e) => info!("bridge: {} im Nachlauf geholt, aber nicht gespeichert: {}", short(&hash), e),
                }
            }
            Ok(_) => info!("bridge: Nachlauf für {} ohne brauchbaren Blob beendet", short(&hash)),
            Err(_) => {
                task.abort();
                info!("bridge: Nachlauf für {} nach {} s abgebrochen", short(&hash), NACHLAUF_MAX.as_secs());
            }
        }
    });
}

// ───────────── Vorabladen ─────────────
//
// Ein alter Client holt die Blobs eines Videos einzeln nacheinander. Kommt jeder Blob erst nach dem
// Anfragen vom Handy des Seeders, ist die Wartezeit Blob für Blob die ganze Übertragung (Messung 24.11.:
// einzeln 5 bis 7 Mbit/s, vier gleichzeitig 22 Mbit/s auf demselben Handy). Deshalb merkt sich die Brücke aus dem
// SD-Blob die Reihenfolge der Blobs und lädt beim Ausliefern eines Blobs die nächsten vom Seeder vor.
// Die Blobs landen im Onramp-Zwischenspeicher (mit Ablauf), der Client bekommt sie dann sofort von der Platte.

/// Wie viele Blobs im Voraus (Einstellung `onramp_prefetch`, 0 = aus).
fn prefetch_n() -> usize {
    crate::settings::get_u64("onramp_prefetch").unwrap_or(4).min(16) as usize
}
/// Höchstens so viele Vorab-Übertragungen gleichzeitig (alle Streams zusammen; je Stream höchstens `onramp_prefetch`).
const PREFETCH_MAX: usize = 32;
static PLANS: Mutex<Option<Plans>> = Mutex::new(None);
static INFLIGHT: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// Kurzer Arbeitsspeicher-Puffer, wenn die Brücke nichts behalten soll (`onramp_keep=0`): vorgeladene und
/// gerade gelieferte Blobs bleiben PREBUF_TTL lang im Arbeitsspeicher (nichts landet auf der Platte).
const PREBUF_TTL: Duration = Duration::from_secs(300);
/// So lange darf eine Vorab-Übertragung höchstens laufen (hängt das Handy, geht das Warten beim Client weiter).
const PREFETCH_TIMEOUT: Duration = Duration::from_secs(60);
/// Größe des Puffers in Byte (Einstellung `onramp_prefetch_mb`, Standard 256 MB: reicht für rund 30 gleichzeitige Streams).
fn prebuf_max() -> usize {
    (crate::settings::get_u64("onramp_prefetch_mb").unwrap_or(256).min(4096) as usize) * 1024 * 1024
}
static PREBUF: Mutex<Option<HashMap<String, (Instant, Vec<u8>)>>> = Mutex::new(None);
fn prebuf_put(hash: &str, data: Vec<u8>) {
    let mut g = PREBUF.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    m.retain(|_, (t, _)| t.elapsed() < PREBUF_TTL);
    let mut total: usize = m.values().map(|(_, d)| d.len()).sum();
    let max = prebuf_max();
    while total + data.len() > max {
        let oldest = match m.iter().min_by_key(|(_, (t, _))| *t).map(|(k, _)| k.clone()) {
            Some(k) => k,
            None => break,
        };
        if let Some((_, d)) = m.remove(&oldest) {
            total -= d.len();
        }
    }
    m.insert(hash.to_string(), (Instant::now(), data));
}
/// Liest einen Blob aus dem Puffer, ohne ihn zu entnehmen: Wiederholungen und Neuversuche des Clients
/// bekommen ihn bis zum Verfall (PREBUF_TTL) noch einmal, ohne dass der Seeder ihn erneut senden muss.
fn prebuf_get(hash: &str) -> Option<Vec<u8>> {
    let g = PREBUF.lock().unwrap_or_else(|e| e.into_inner());
    let (t, d) = g.as_ref()?.get(hash)?;
    if t.elapsed() < PREBUF_TTL {
        Some(d.clone())
    } else {
        None
    }
}
fn prebuf_has(hash: &str) -> bool {
    PREBUF.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|m| m.contains_key(hash)).unwrap_or(false)
}

/// Laufende Übertragungen je Seeder. Solange eine läuft, ist der Uplink des Handys voll und ein Ping kommt
/// nicht durch: dann gilt der Seeder nicht als tot und wird nicht getrennt (das würde die Übertragung abwürgen).
static ACTIVE: Mutex<Option<HashMap<String, usize>>> = Mutex::new(None);
struct ActiveGuard(String);
impl ActiveGuard {
    fn new(id: &str) -> ActiveGuard {
        *ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).entry(id.to_string()).or_insert(0) += 1;
        ActiveGuard(id.to_string())
    }
}
impl Drop for ActiveGuard {
    fn drop(&mut self) {
        if let Some(m) = ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            if let Some(n) = m.get_mut(&self.0) {
                *n = n.saturating_sub(1);
                if *n == 0 {
                    m.remove(&self.0);
                }
            }
        }
    }
}
fn active_count(id: &str) -> usize {
    ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(id).copied()).unwrap_or(0)
}

/// Trägt den Hash beim Anlegen ein und nimmt ihn beim Ende (auch bei Abbruch) wieder heraus.
struct InflightGuard(String);
impl Drop for InflightGuard {
    fn drop(&mut self) {
        if let Some(set) = INFLIGHT.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            set.remove(&self.0);
        }
    }
}
/// Trägt einen Blob ein, den der Client gerade holt (ohne Obergrenze), damit parallele Anfragen und das Vorabladen
/// ihn nicht ein zweites Mal vom Seeder holen. None: jemand holt ihn schon.
fn inflight_claim(hash: &str) -> Option<InflightGuard> {
    let mut g = INFLIGHT.lock().unwrap_or_else(|e| e.into_inner());
    let set = g.get_or_insert_with(HashSet::new);
    if set.contains(hash) {
        return None;
    }
    set.insert(hash.to_string());
    Some(InflightGuard(hash.to_string()))
}
fn inflight_take(hash: &str) -> Option<InflightGuard> {
    let mut g = INFLIGHT.lock().unwrap_or_else(|e| e.into_inner());
    let set = g.get_or_insert_with(HashSet::new);
    if set.len() >= PREFETCH_MAX || set.contains(hash) {
        return None;
    }
    set.insert(hash.to_string());
    Some(InflightGuard(hash.to_string()))
}

/// Wird für jeden ausgelieferten Blob aufgerufen (lokal oder über die Brücke).
/// SD-Blob: Reihenfolge merken. Daten-Blob: die nächsten vorladen.
pub fn observe(hash: &str, data: &[u8]) {
    if state().is_none() || !onramp_enabled() {
        return;
    }
    let n = prefetch_n();
    if data.first() == Some(&b'{') && data.len() <= 1024 * 1024 {
        if let Ok(sd) = crate::blobex::decode_sd(data) {
            let mut es: Vec<_> = sd.blobs.iter().filter(|b| !b.blob_hash.is_empty()).collect();
            es.sort_by_key(|b| b.blob_num);
            let list: Vec<String> = es.iter().map(|b| b.blob_hash.clone()).collect();
            if PLANS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Plans::new).add(hash, &list) {
                info!("bridge: Stream {} mit {} Blobs gemerkt (Vorabladen {} Blobs)", short(hash), es.len(), n);
            }
        }
        return;
    }
    let next = match PLANS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        Some(p) => p.next(hash, n),
        None => return,
    };
    if next.is_empty() {
        return;
    }
    let (st, h) = match (state(), rt_handle()) {
        (Some(s), Some(h)) => (s.clone(), h.clone()),
        _ => return,
    };
    for nh in next {
        if crate::network::Network::have(&nh) || prebuf_has(&nh) || holders_known(&st, &nh).0.is_empty() {
            continue;
        }
        let guard = match inflight_take(&nh) {
            Some(g) => g,
            None => continue,
        };
        let st2 = st.clone();
        h.spawn(async move {
            prefetch_one(st2, guard).await;
        });
    }
}

/// Holt einen Blob vorab von einem Seeder und speichert ihn. Halten sich Bandbreitenlimits oder Tageslimits
/// nicht ein, wird nicht vorgeladen (der Client holt den Blob dann wie bisher). Kein Fehlpunkt für den Seeder.
async fn prefetch_one(st: Arc<State>, guard: InflightGuard) {
    let hash = guard.0.clone();
    if !onramp_has_room() || !wait_for(*BW_ALL_NEXT.lock().unwrap_or_else(|e| e.into_inner())).is_zero() {
        return;
    }
    let mut seeders = holders_known(&st, &hash).0;
    {
        use rand::seq::SliceRandom;
        seeders.shuffle(&mut rand::rng());
    }
    for id in seeders.into_iter().take(2) {
        if !wait_for(BW_NEXT.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&id).copied())).is_zero() {
            continue;
        }
        let conn = match st.conns.lock().unwrap_or_else(|e| e.into_inner()).get(&id).map(|(_, c)| c.clone()) {
            Some(c) => c,
            None => continue,
        };
        let t = Instant::now();
        let _a = ActiveGuard::new(&id);
        match tokio::time::timeout(PREFETCH_TIMEOUT, get_from(&conn, &hash)).await {
            Ok(Ok(data)) if crate::blob::hash_hex(&data) == hash => {
                if crate::onramp_cache::keep() {
                    let limit_gb = crate::config::NodeConfig::limit_gb();
                    let had = crate::network::Network::have(&hash);
                    match crate::network::Network::save_blob(limit_gb, &hash, &data) {
                        Ok(()) => {
                            if !had {
                                crate::onramp_cache::register(&hash, data.len() as u64);
                            }
                        }
                        Err(e) => {
                            info!("bridge: {} vorab geholt, aber nicht gespeichert: {}", short(&hash), e);
                            return;
                        }
                    }
                } else {
                    prebuf_put(&hash, data.clone());
                }
                st.reg.lock().unwrap_or_else(|e| e.into_inner()).clear_strikes(&id);
                speed_sample(&id, data.len(), t.elapsed());
                onramp_count(data.len() as u64);
                day_add(&id, data.len() as u64);
                {
                    let n = data.len() as u64;
                    let kb = seeder_bw_kbit(&id);
                    let mut g = BW_NEXT.lock().unwrap_or_else(|e| e.into_inner());
                    let m = g.get_or_insert_with(HashMap::new);
                    let mut nx = m.get(&id).copied();
                    bump(&mut nx, n, kb);
                    if let Some(t) = nx {
                        m.insert(id.clone(), t);
                    }
                    let mut a = BW_ALL_NEXT.lock().unwrap_or_else(|e| e.into_inner());
                    bump(&mut a, n, onramp_bw_kbit());
                }
                info!("bridge: {} vorab über {} geholt ({} B, {} ms)", short(&hash), short(&id), data.len(), t.elapsed().as_millis());
                return;
            }
            _ => {
                info!("bridge: {} vorab von {} nicht geholt", short(&hash), short(&id));
            }
        }
    }
}

// ───────────── Wer hat welchen Blob? ─────────────
//
// Neue Seeder melden nur SD- und Head-Blob ihrer vollständigen Videos. Zu einem Daten-Blob findet die Brücke den Seeder über das Video:
// sie kennt die Blob-Liste aus dem SD-Blob, den der Client immer zuerst holt. Kennt sie das Video nicht (Neustart mitten im Film,
// SD-Blob von anderswo), fragt sie ihre Seeder kurz mit HAS.

/// Seeder, von denen die Brücke ohne Rückfrage weiß; `true`, wenn über das Video abgeleitet.
fn holders_known(st: &State, hash: &str) -> (Vec<String>, bool) {
    if is_blocked(hash) {
        return (Vec::new(), false);
    }
    let v = st.reg.lock().unwrap_or_else(|e| e.into_inner()).who(hash);
    if !v.is_empty() {
        return (v, false);
    }
    let sd = PLANS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|p| p.sd_of(hash));
    match sd {
        Some(sd) if !is_blocked(&sd) => (st.reg.lock().unwrap_or_else(|e| e.into_inner()).who(&sd), true),
        Some(_) => (Vec::new(), true),
        None => (asked_get(hash).unwrap_or_default(), true),
    }
}

/// Antworten auf HAS: Zeit und Seeder (leer = keiner). Fund gilt 10 Minuten, Fehlanzeige eine.
static ASKED: Mutex<Option<HashMap<H48, (Instant, Vec<String>)>>> = Mutex::new(None);
/// Fragerunden im laufenden Zeitfenster: fremde Clients dürfen die Seeder nicht mit erfundenen Hashes beschäftigen.
static ASK_RATE: Mutex<Option<(Instant, u32)>> = Mutex::new(None);
const ASK_PER_10S: u32 = 200;

fn asked_ttl(v: &[String]) -> Duration {
    Duration::from_secs(if v.is_empty() { 60 } else { 600 })
}
fn asked_get(hash: &str) -> Option<Vec<String>> {
    let g = ASKED.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref()?.get(&h48(hash)?).filter(|(t, v)| t.elapsed() < asked_ttl(v)).map(|(_, v)| v.clone())
}
fn asked_forget(hash: &str) {
    if let (Some(m), Some(h)) = (ASKED.lock().unwrap_or_else(|e| e.into_inner()).as_mut(), h48(hash)) {
        m.remove(&h);
    }
}
fn asked_put(hash: &str, v: Vec<String>) {
    let Some(h) = h48(hash) else { return };
    let mut g = ASKED.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    if m.len() >= 20_000 {
        m.retain(|_, (t, v)| t.elapsed() < asked_ttl(v));
        if m.len() >= 20_000 {
            m.clear();
        }
    }
    m.insert(h, (Instant::now(), v));
}
fn ask_allowed() -> bool {
    let mut g = ASK_RATE.lock().unwrap_or_else(|e| e.into_inner());
    let r = g.get_or_insert((Instant::now(), 0));
    if r.0.elapsed() > Duration::from_secs(10) {
        *r = (Instant::now(), 0);
    }
    r.1 += 1;
    r.1 <= ASK_PER_10S
}

async fn holders(st: &Arc<State>, hash: &str) -> (Vec<String>, bool) {
    let known = holders_known(st, hash);
    if !known.0.is_empty() || is_blocked(hash) || asked_get(hash).is_some() || PLANS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|p| p.sd_of(hash).is_some()).unwrap_or(false) {
        return known;
    }
    let mut ids = st.reg.lock().unwrap_or_else(|e| e.into_inner()).compact_ids();
    if ids.is_empty() || !ask_allowed() {
        return known;
    }
    {
        use rand::seq::SliceRandom;
        ids.shuffle(&mut rand::rng());
    }
    let mut set = tokio::task::JoinSet::new();
    for id in ids.into_iter().take(32) {
        let Some(c) = st.conns.lock().unwrap_or_else(|e| e.into_inner()).get(&id).map(|(_, c)| c.clone()) else { continue };
        let h = hash.to_string();
        set.spawn(async move { matches!(tokio::time::timeout(Duration::from_millis(2500), send_line(&c, &Req::Has(h))).await, Ok(Ok(Resp::Ok))).then_some(id) });
    }
    let mut found = Vec::new();
    while let Some(r) = set.join_next().await {
        if let Ok(Some(id)) = r {
            found.push(id);
            break; // einer genügt, die übrigen Fragen verfallen
        }
    }
    info!("bridge: {} gehört zu keinem bekannten Video, Nachfrage: {}", short(hash), if found.is_empty() { "niemand" } else { "gefunden" });
    asked_put(hash, found.clone());
    (found, true)
}

/// Der erste Blob eines Videos wurde geholt, die Blob-Liste fehlt aber noch: SD-Blob im Hintergrund nachladen.
fn learn_from_head(st: &Arc<State>, hash: &str, conn: Connection) {
    let Some(sd) = st.reg.lock().unwrap_or_else(|e| e.into_inner()).sd_of_head(hash) else { return };
    if PLANS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|p| p.knows(&sd)).unwrap_or(false) {
        return;
    }
    tokio::spawn(async move {
        if let Ok(Ok(d)) = tokio::time::timeout(Duration::from_secs(20), get_from(&conn, &sd)).await {
            if crate::blob::hash_hex(&d) == sd {
                observe(&sd, &d);
            }
        }
    });
}

pub fn fetch(hash: &str) -> Option<Vec<u8>> {
    if !onramp_enabled() {
        return None;
    }
    if is_blocked(hash) {
        info!("bridge: {} steht auf der Sperrliste", short(hash));
        return None;
    }
    if !onramp_has_room() {
        info!("bridge: Tageslimit der Auslieferung erreicht");
        return None;
    }
    info!("bridge: fetch aufgerufen für {}", short(hash));
    let st = state()?.clone();
    let h = rt_handle()?;
    if !is_hash(hash) {
        return None;
    }
    let hash = hash.to_string();
    h.block_on(async move {
        // Schon im Puffer (vorgeladen oder kürzlich geliefert)? Dann sofort.
        if let Some(d) = prebuf_get(&hash) {
            info!("bridge: {} aus dem Puffer", short(&hash));
            return Some(d);
        }
        // Holt schon jemand diesen Blob (Vorabladen oder eine andere Anfrage), darauf warten statt ihn ein zweites Mal
        // zu übertragen. Wer ihn holt, speichert ihn (Platte oder Puffer); danach noch einmal nachsehen.
        let t0 = Instant::now();
        let mut waited = false;
        let _claim = loop {
            if let Some(g) = inflight_claim(&hash) {
                if waited {
                    if let Some(d) = prebuf_get(&hash).or_else(|| crate::network::Network::local_blob(&hash)) {
                        info!("bridge: {} aus dem Vorabladen ({} ms gewartet)", short(&hash), t0.elapsed().as_millis());
                        return Some(d);
                    }
                }
                break Some(g);
            }
            waited = true;
            if let Some(d) = prebuf_get(&hash) {
                info!("bridge: {} aus dem Vorabladen ({} ms gewartet)", short(&hash), t0.elapsed().as_millis());
                return Some(d);
            }
            if t0.elapsed() >= PREFETCH_TIMEOUT {
                break None;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        };
        let (mut seeders, derived) = holders(&st, &hash).await;
        // Reihenfolge mischen: sonst bekommt immer derselbe Seeder (alphabetisch der erste) die ganze Last.
        {
            use rand::seq::SliceRandom;
            seeders.shuffle(&mut rand::rng());
        }
        info!("bridge: Anfrage {} , {} Seeder kennen ihn", short(&hash), seeders.len());
        // Gesamtbandbreite des Onramps: ist die Warteschlange länger als der alte Client wartet, gleich absagen.
        let all_wait = wait_for(*BW_ALL_NEXT.lock().unwrap_or_else(|e| e.into_inner()));
        if all_wait > Duration::from_secs(3) {
            info!("bridge: Bandbreite des Onramps ausgelastet");
            return None;
        }
        if !all_wait.is_zero() {
            tokio::time::sleep(all_wait).await;
        }
        for id in seeders {
            // Bandbreite dieses Seeders: kurz warten ist in Ordnung, sonst nächsten Seeder nehmen.
            let sw = wait_for(BW_NEXT.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&id).copied()));
            if sw > Duration::from_secs(2) {
                continue;
            }
            if !sw.is_zero() {
                tokio::time::sleep(sw).await;
            }
            let conn = match st.conns.lock().unwrap_or_else(|e| e.into_inner()).get(&id).map(|(_, c)| c.clone()) {
                Some(c) => c,
                None => { warn!("bridge: keine Verbindung zu {}", short(&id)); continue }
            };
            let t_get = Instant::now();
            // Die Übertragung läuft als eigene Aufgabe: ist sie nach seeder_timeout() noch nicht fertig,
            // läuft sie im Nachlauf weiter und der Blob wird gespeichert. Der Neuversuch des alten
            // Clients bekommt ihn dann sofort.
            let mut task = {
                let (c2, h2, id2) = (conn.clone(), hash.clone(), id.clone());
                tokio::spawn(async move {
                    let _a = ActiveGuard::new(&id2);
                    get_from(&c2, &h2).await
                })
            };
            let to = tokio::time::timeout(seeder_timeout(), &mut task).await;
            let got: Result<Result<Vec<u8>, String>, tokio::time::error::Elapsed> = match to {
                Ok(Ok(r)) => Ok(r),
                Ok(Err(_)) => Ok(Err("Übertragung abgebrochen".to_string())),
                Err(e) => {
                    nachlauf(task, hash.clone(), id.clone());
                    Err(e)
                }
            };
            match got {
                Ok(Ok(data)) if crate::blob::hash_hex(&data) == hash => {
                    // Zwischenspeichern nur im Rahmen des Speicher-Limits und der Plattenreserve (wie jeder andere Blob).
                    // Ist es voll, wird der Blob trotzdem ausgeliefert, nur nicht behalten.
                    // Behalten nur, wenn eingestellt (`onramp_keep`), und nur mit Ablauf und Kontingent (onramp_cache.rs).
                    if crate::onramp_cache::keep() {
                        let limit_gb = crate::config::NodeConfig::limit_gb();
                        let had = crate::network::Network::have(&hash);
                        match crate::network::Network::save_blob(limit_gb, &hash, &data) {
                            Ok(()) => {
                                if !had {
                                    crate::onramp_cache::register(&hash, data.len() as u64);
                                }
                            }
                            Err(e) => info!("bridge: {} nicht zwischengespeichert: {}", short(&hash), e),
                        }
                    }
                    if !crate::onramp_cache::keep() {
                        prebuf_put(&hash, data.clone());
                    }
                    st.reg.lock().unwrap_or_else(|e| e.into_inner()).clear_strikes(&id);
                    speed_sample(&id, data.len(), t_get.elapsed());
                    onramp_count(data.len() as u64);
                    day_add(&id, data.len() as u64);
                    {
                        let n = data.len() as u64;
                        let kb = seeder_bw_kbit(&id);
                        let mut g = BW_NEXT.lock().unwrap_or_else(|e| e.into_inner());
                        let m = g.get_or_insert_with(HashMap::new);
                        let mut nx = m.get(&id).copied();
                        bump(&mut nx, n, kb);
                        if let Some(t) = nx {
                            m.insert(id.clone(), t);
                        }
                        let mut a = BW_ALL_NEXT.lock().unwrap_or_else(|e| e.into_inner());
                        bump(&mut a, n, onramp_bw_kbit());
                    }
                    info!("bridge: {} über {} geholt ({} B)", short(&hash), short(&id), data.len());
                    learn_from_head(&st, &hash, conn);
                    return Some(data);
                }
                Ok(Err(e)) if e.starts_with("Seeder: Limit") => {
                    info!("bridge: Seeder {} hat sein Tageslimit erreicht", short(&id));
                    continue;
                }
                Err(_) => {
                    // Zu langsam: die Übertragung läuft im Nachlauf weiter. Kein Ping (der Uplink ist
                    // belegt, ein Ping würde fälschlich als tot gelten), kein Fehlpunkt.
                    warn!("bridge: Seeder {} war für {} zu langsam, Übertragung läuft im Nachlauf weiter", short(&id), short(&hash));
                    continue;
                }
                // Aus dem Video abgeleitet, nicht einzeln gemeldet: fehlt der Blob inzwischen, ist das kein Betrug.
                Ok(Err(e)) if derived && e.starts_with("Seeder: ") => {
                    info!("bridge: Seeder {} hat {} nicht mehr", short(&id), short(&hash));
                    asked_forget(&hash);
                    continue;
                }
                other => {
                    // Erst prüfen, ob der Seeder überhaupt noch lebt. Tote Verbindung: trennen, kein Fehlpunkt.
                    let alive = matches!(tokio::time::timeout(Duration::from_secs(8), send_line(&conn, &Req::Ping)).await, Ok(Ok(Resp::Ok)));
                    if !alive && active_count(&id) > 0 {
                        info!("bridge: Seeder {} antwortet nicht auf den Ping, aber eine Übertragung läuft: nicht getrennt", short(&id));
                        continue;
                    }
                    if !alive {
                        warn!("bridge: Seeder {} antwortet nicht, Verbindung getrennt", short(&id));
                        conn.close(2u32.into(), b"tot");
                        continue;
                    }
                    // Nur Lügen zählen (falscher Hash, Fehlerantwort). Zu langsam ist kein Betrug.
                    let lie = matches!(&other, Ok(Ok(_))) || matches!(&other, Ok(Err(e)) if e.starts_with("Seeder: "));
                    if !lie {
                        warn!("bridge: Seeder {} war für {} zu langsam (kein Fehlpunkt)", short(&id), short(&hash));
                        continue;
                    }
                    let banned = st.reg.lock().unwrap_or_else(|e| e.into_inner()).strike(&id);
                    if banned {
                        use std::io::Write;
                        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(BAN_FILE) {
                            let _ = writeln!(f, "{id}");
                        }
                    }
                    warn!(
                        "bridge: Seeder {} lieferte {} nicht ({}){}",
                        short(&id),
                        short(&hash),
                        match other {
                            Ok(Ok(_)) => "falscher Hash".to_string(),
                            Ok(Err(e)) => e,
                            Err(_) => "Zeit abgelaufen".to_string(),
                        },
                        if banned { ", gesperrt" } else { "" }
                    );
                }
            }
        }
        None
    })
}

async fn get_from(conn: &Connection, hash: &str) -> Result<Vec<u8>, String> {
    let (mut send, mut recv) = conn.open_bi().await.map_err(|e| e.to_string())?;
    send.write_all(encode_req(&Req::Get(hash.to_string())).as_bytes()).await.map_err(|e| e.to_string())?;
    send.finish().map_err(|e| e.to_string())?;
    let all = recv.read_to_end(MAX_BLOB + 128).await.map_err(|e| e.to_string())?;
    let nl = all.iter().position(|&b| b == b'\n').ok_or("keine Kopfzeile")?;
    let head = String::from_utf8_lossy(&all[..nl]).to_string();
    match parse_resp(&head)? {
        Resp::Blob(n) if n as usize == all.len() - nl - 1 && n as usize <= MAX_BLOB => Ok(all[nl + 1..].to_vec()),
        Resp::Blob(_) => Err("Länge passt nicht".into()),
        Resp::No(w) => Err(format!("Seeder: {w}")),
        _ => Err("unerwartete Antwort".into()),
    }
}

/// Hashes, die die Brücke zusätzlich in der DHT ankündigen darf (nur verbundene Seeder).
pub fn announceable() -> (Vec<H48>, Vec<H48>) {
    if !crate::settings::node_on() {
        return Default::default();
    }
    let Some(s) = state() else { return Default::default() };
    let (mut a, mut b) = s.reg.lock().unwrap_or_else(|e| e.into_inner()).announceable();
    let bl: HashSet<H48> = blocked_set().iter().filter_map(|h| h48(h)).collect();
    if !bl.is_empty() {
        a.retain(|h| !bl.contains(h));
        b.retain(|h| !bl.contains(h));
    }
    (a, b)
}

/// Gibt es einen verbundenen Seeder für diesen Hash? (für "available")
pub fn has(hash: &str) -> bool {
    if !crate::settings::node_on() {
        return false;
    }
    log::debug!("bridge: has {}", short(hash));
    let (Some(s), Some(rt)) = (state(), rt_handle()) else { return false };
    if !holders_known(&s, hash).0.is_empty() {
        return true;
    }
    if !onramp_enabled() || !is_hash(hash) {
        return false;
    }
    let h = hash.to_string();
    rt.block_on(async move { !holders(&s, &h).await.0.is_empty() })
}

// ───────────── Seeder ─────────────

// ───────────── Direktverbindung (Client) ─────────────

/// Eigener kleiner Client (Laufzeit mit einem Arbeiter-Thread und ein Endpunkt mit Zufallsschlüssel), erst beim ersten Gebrauch.
/// Der Schlüssel ist nicht der der Brücke oder des Seeders: der Client bleibt anonym und belegt keine ID.
static DIRECT: OnceLock<Option<(tokio::runtime::Runtime, Endpoint)>> = OnceLock::new();
static DIRECT_FAIL: Mutex<Option<HashMap<String, Instant>>> = Mutex::new(None);
static DIRECT_DISC: Mutex<Option<Instant>> = Mutex::new(None);

fn direct_client() -> Option<&'static (tokio::runtime::Runtime, Endpoint)> {
    DIRECT
        .get_or_init(|| {
            let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).thread_name("iroh-rt1").enable_all().build().ok()?;
            let ep = rt.block_on(async { builder().secret_key(SecretKey::generate()).bind().await }).ok()?;
            info!("direkt: Client bereit");
            Some((rt, ep))
        })
        .as_ref()
}

/// Brücken zum Fragen: gefundene (schnellste zuerst). Gibt es keine, läuft im Hintergrund eine Suche (höchstens alle 10 Minuten).
fn direct_bridges() -> Vec<String> {
    let v: Vec<String> = FOUND.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|f| f.id.clone()).take(3).collect();
    if !v.is_empty() {
        return v;
    }
    let mut g = DIRECT_DISC.lock().unwrap_or_else(|e| e.into_inner());
    if g.map(|t| t.elapsed() > Duration::from_secs(600)).unwrap_or(true) {
        *g = Some(Instant::now());
        crate::thr::spawn(|| {
            let n = discover_blocking("").len();
            info!("direkt: Suche nach Brücken fertig, {n} gefunden");
        });
    }
    Vec::new()
}

async fn direct_seeder(ep: &Endpoint, id: &str, hash: &str) -> Option<Vec<u8>> {
    let t: EndpointId = id.parse().ok()?;
    let c = tokio::time::timeout(Duration::from_secs(10), ep.connect(t, DIRECT_ALPN)).await.ok()?.ok()?;
    let got = tokio::time::timeout(Duration::from_secs(15), get_from(&c, hash)).await;
    c.close(0u32.into(), b"fertig");
    match got {
        Ok(Ok(d)) if crate::blob::hash_hex(&d) == hash => {
            info!("direkt: {} von Seeder {} (auf Anfrage gemeldet) geholt ({} B)", short(hash), short(id), d.len());
            Some(d)
        }
        _ => None,
    }
}

async fn direct_try(ep: &Endpoint, bridge: &str, hash: &str) -> Option<Vec<u8>> {
    use rand::seq::SliceRandom;
    let target: EndpointId = bridge.parse().ok()?;
    let conn = tokio::time::timeout(Duration::from_secs(8), ep.connect(target, DIR_ALPN)).await.ok()?.ok()?;
    let resp = tokio::time::timeout(Duration::from_secs(5), send_line(&conn, &Req::Who(hash.to_string()))).await.ok()?.ok()?;
    conn.close(0u32.into(), b"fertig");
    let mut ids = match resp {
        Resp::Peers(v) => v,
        _ => return None,
    };
    ids.shuffle(&mut rand::rng());
    for id in ids.into_iter().take(3) {
        let t: EndpointId = match id.parse() {
            Ok(t) => t,
            Err(_) => continue,
        };
        let c = match tokio::time::timeout(Duration::from_secs(10), ep.connect(t, DIRECT_ALPN)).await {
            Ok(Ok(c)) => c,
            _ => {
                info!("direkt: Seeder {} nicht erreichbar", short(&id));
                continue;
            }
        };
        let got = tokio::time::timeout(Duration::from_secs(15), get_from(&c, hash)).await;
        c.close(0u32.into(), b"fertig");
        match got {
            Ok(Ok(d)) if crate::blob::hash_hex(&d) == hash => {
                info!("direkt: {} direkt von {} geholt ({} B)", short(hash), short(&id), d.len());
                return Some(d);
            }
            Ok(Err(e)) => info!("direkt: Seeder {} lieferte {} nicht: {e}", short(&id), short(hash)),
            _ => info!("direkt: Seeder {} lieferte {} nicht (Zeit oder Hash)", short(&id), short(hash)),
        }
    }
    None
}

/// Blob direkt von einem Seeder holen: Brücke nach dem Seeder fragen (nur Verzeichnis), dann ohne die Brücke verbinden.
/// Blockierend; `None` bei Fehlschlag, dann nimmt der Aufrufer den Weg über die Brücke oder die Peers.
/// Aus, solange `direct_client` nicht auf 1 steht (die Adresse des Clients wird dem Seeder sichtbar).
pub fn direct_get(hash: &str) -> Option<Vec<u8>> {
    if crate::settings::get("direct_client").as_deref() != Some("1") || !is_hash(hash) {
        return None;
    }
    {
        let mut g = DIRECT_FAIL.lock().unwrap_or_else(|e| e.into_inner());
        let m = g.get_or_insert_with(HashMap::new);
        if m.len() > 2000 {
            m.retain(|_, t| t.elapsed() < Duration::from_secs(300));
        }
        if m.get(hash).map(|t| t.elapsed() < Duration::from_secs(300)).unwrap_or(false) {
            return None;
        }
    }
    let bridges = direct_bridges();
    if bridges.is_empty() {
        return None;
    }
    let (rt, ep) = direct_client()?;
    let hash_s = hash.to_string();
    let got = rt.block_on(async {
        // Zuerst Seeder, die auf „Wer hat das noch?“ geantwortet haben
        for id in crate::whohas::seeders() {
            if let Some(d) = direct_seeder(ep, &id, &hash_s).await {
                return Some(d);
            }
        }
        for b in bridges {
            if let Some(d) = direct_try(ep, &b, &hash_s).await {
                return Some(d);
            }
        }
        None
    });
    if got.is_none() {
        DIRECT_FAIL.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(hash_s, Instant::now());
    }
    got
}


/// Testmodus `direct_first` (nur zusammen mit `direct_client`): Blöcke zuerst direkt bei den Seedern holen, die auf
/// „Wer hat das noch?“ geantwortet haben, über eine einzige Verbindung je Seeder. Was fehlt, holen danach die üblichen Wege.
/// Die Brücke wird dafür nicht gebraucht. Blockierend; gibt die Zahl der direkt geholten Blöcke zurück.
/// In der Quellenliste am Player erscheinen diese Blöcke als „iroh:<ID>“.
pub fn direct_first_pass(sd: &str, hashes: &[String], limit_gb: u64) -> usize {
    use crate::network::Network;
    let on = |k: &str| crate::settings::get(k).as_deref() == Some("1");
    if !on("direct_first") || !on("direct_client") || crate::anon::on() {
        return 0;
    }
    let todo: Vec<String> = hashes.iter().filter(|h| is_hash(h) && !Network::have(h)).cloned().collect();
    if todo.is_empty() {
        return 0;
    }
    let ids = crate::whohas::seeders();
    if ids.is_empty() {
        info!("direkt: keine Seeder gemeldet (erst „Wer hat das noch?“ antippen), es gelten die üblichen Wege");
        return 0;
    }
    let Some((rt, ep)) = direct_client() else { return 0 };
    let sd_s = sd.to_string();
    rt.block_on(async {
        let mut got = 0usize;
        let mut todo = todo;
        for id in ids.into_iter().take(3) {
            if todo.is_empty() {
                break;
            }
            let t: EndpointId = match id.parse() {
                Ok(t) => t,
                Err(_) => continue,
            };
            let peer = format!("iroh:{}", &id[..id.len().min(16)]);
            let c = match tokio::time::timeout(Duration::from_secs(10), ep.connect(t, DIRECT_ALPN)).await {
                Ok(Ok(c)) => c,
                _ => {
                    info!("direkt: Seeder {} nicht erreichbar", short(&id));
                    continue;
                }
            };
            let mut rest: Vec<String> = Vec::new();
            let mut failed = false;
            for h in todo.drain(..) {
                if failed {
                    rest.push(h);
                    continue;
                }
                if Network::have(&h) {
                    continue;
                }
                crate::blobtrack::begin(&h, &sd_s, -1, &peer);
                let t0 = Instant::now();
                let r = tokio::time::timeout(Duration::from_secs(15), get_from(&c, &h)).await;
                let ms = t0.elapsed().as_millis() as u64;
                match r {
                    Ok(Ok(d)) if crate::blob::hash_hex(&d) == h => match Network::save_blob(limit_gb, &h, &d) {
                        Ok(()) => {
                            crate::blobtrack::end(&h, &sd_s, -1, &peer, None, d.len() as u64, ms);
                            got += 1;
                        }
                        Err(e) => {
                            crate::blobtrack::end(&h, &sd_s, -1, &peer, Some(&e), 0, ms);
                            failed = true;
                            rest.push(h);
                        }
                    },
                    Ok(Ok(_)) => {
                        crate::blobtrack::end(&h, &sd_s, -1, &peer, Some("Hash falsch"), 0, ms);
                        failed = true;
                        rest.push(h);
                    }
                    Ok(Err(e)) => {
                        crate::blobtrack::end(&h, &sd_s, -1, &peer, Some(&e), 0, ms);
                        if !e.starts_with("Seeder:") {
                            failed = true; // Verbindung kaputt; „hat er nicht“ dagegen betrifft nur diesen Block
                        }
                        rest.push(h);
                    }
                    Err(_) => {
                        crate::blobtrack::end(&h, &sd_s, -1, &peer, Some("Zeit"), 0, ms);
                        failed = true;
                        rest.push(h);
                    }
                }
            }
            c.close(0u32.into(), b"fertig");
            info!("direkt: Seeder {}: {} Blöcke geholt, {} offen", short(&id), got, rest.len());
            todo = rest;
        }
        got
    })
}

async fn send_line(conn: &Connection, req: &Req) -> Result<Resp, String> {
    let (mut send, mut recv) = conn.open_bi().await.map_err(|e| e.to_string())?;
    send.write_all(encode_req(req).as_bytes()).await.map_err(|e| e.to_string())?;
    send.finish().map_err(|e| e.to_string())?;
    let b = recv.read_to_end(MAX_LINE).await.map_err(|e| e.to_string())?;
    parse_resp(&String::from_utf8_lossy(&b))
}

async fn announce(conn: &Connection, add: &[String], del: &[String]) -> Result<(), String> {
    // Zuerst sagen, welche davon SD/Head sind (nur diese kündigt die Brücke im alten DHT an).
    // Eine ältere Brücke kennt ANN nicht und antwortet mit NO: das ist kein Fehler, sie kündigt dann alles an.
    let set: HashSet<String> = add.iter().cloned().collect();
    let mut ann: Vec<String> = crate::dht::sd_head_subset(&set).into_iter().collect();
    ann.sort();
    for c in ann.chunks(MAX_HASHES_PER_MSG) {
        send_line(conn, &Req::Ann(c.to_vec())).await?;
    }
    for c in add.chunks(MAX_HASHES_PER_MSG) {
        if let Resp::No(w) = send_line(conn, &Req::Have(c.to_vec())).await? {
            return Err(w);
        }
    }
    for c in del.chunks(MAX_HASHES_PER_MSG) {
        send_line(conn, &Req::Gone(c.to_vec())).await?;
    }
    Ok(())
}

/// Tageslimit des Seeders (Datenvolumen, z. B. Mobilfunk): LBRY_SEED_MB_DAY, Standard 2048 MB, 0 = unbegrenzt.
fn seed_limit_bytes() -> u64 {
    crate::settings::get_u64("seed_mb_day")
        .or_else(|| std::env::var("LBRY_SEED_MB_DAY").ok().and_then(|v| v.trim().parse::<u64>().ok()))
        .unwrap_or(2048)
        * 1_048_576
}
static SEED_DAY: Mutex<(u64, u64)> = Mutex::new((0, 0)); // (Tag seit Epoche, Bytes heute)
static SEED_LAST_GET: Mutex<Option<Instant>> = Mutex::new(None);
static SEED_HIST: Mutex<Option<(std::collections::BTreeMap<u64, u64>, Instant)>> = Mutex::new(None);
const HIST_FILE: &str = "seed_days.txt";

fn hist_load() -> std::collections::BTreeMap<u64, u64> {
    let mut m = std::collections::BTreeMap::new();
    if let Ok(t) = std::fs::read_to_string(HIST_FILE) {
        for l in t.lines() {
            let mut it = l.split_whitespace();
            if let (Some(Ok(d)), Some(Ok(b))) = (it.next().map(|x| x.parse::<u64>()), it.next().map(|x| x.parse::<u64>())) {
                m.insert(d, b);
            }
        }
    }
    m
}

/// Zählt gelieferte Bytes je Tag (für die 7-Tage-Anzeige) und schreibt sie höchstens alle 30 s in `seed_days.txt`.
fn hist_add(day: u64, n: u64) {
    let mut g = SEED_HIST.lock().unwrap_or_else(|e| e.into_inner());
    let (m, last) = g.get_or_insert_with(|| (hist_load(), Instant::now()));
    *m.entry(day).or_insert(0) += n;
    m.retain(|d, _| d + 14 > day);
    if last.elapsed() > Duration::from_secs(30) {
        let t: String = m.iter().map(|(d, b)| format!("{d} {b}\n")).collect();
        let _ = std::fs::write(HIST_FILE, t);
        *last = Instant::now();
    }
}

/// Zahlen für die Oberfläche (Seeder): heute geliefert, Limit, letzter Abruf, Angebot, letzte 7 Tage (ältester zuerst).
fn seed_stats_json() -> String {
    let day = day_no();
    let today = day_used();
    let last = SEED_LAST_GET.lock().unwrap_or_else(|e| e.into_inner()).map(|t| t.elapsed().as_secs() as i64).unwrap_or(-1);
    let week: Vec<String> = {
        let mut g = SEED_HIST.lock().unwrap_or_else(|e| e.into_inner());
        let (m, _) = g.get_or_insert_with(|| (hist_load(), Instant::now()));
        let v: Vec<String> = (0..7u64).rev().map(|i| m.get(&day.saturating_sub(i)).copied().unwrap_or(0).to_string()).collect();
        v
    };
    format!(
        "{{\"today\":{},\"limit\":{},\"last_get\":{},\"offered\":{},\"videos\":{},\"checking\":{},\"week\":[{}]}}",
        today,
        if crate::way::now().direct { own_day_limit() } else { seed_limit_bytes() },
        last,
        crate::seedset::counts().1,
        crate::seedset::counts().0,
        crate::seedset::filling(),
        week.join(",")
    )
}

/// Selbst eingestelltes Tageslimit eines Seeders. Es gilt auf beiden Wegen; die Vorgabe (2048 MB) nur über die Brücke.
fn own_day_limit() -> u64 {
    static C: Mutex<Option<(Instant, u64)>> = Mutex::new(None);
    let mut c = C.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, v)) = c.filter(|(t, _)| t.elapsed() < Duration::from_secs(5)) {
        return v;
    }
    let v = if is_seeder() { crate::settings::get_u64("seed_mb_day").unwrap_or(0).saturating_mul(1_048_576) } else { 0 };
    *c = Some((Instant::now(), v));
    v
}

fn is_seeder() -> bool {
    MODE.lock().unwrap_or_else(|e| e.into_inner()).starts_with("seed:")
}

fn day_used() -> u64 {
    let g = SEED_DAY.lock().unwrap_or_else(|e| e.into_inner());
    if g.0 == day_no() { g.1 } else { 0 }
}

/// Darf direkt (ohne Brücke) heute noch geliefert werden?
pub fn direct_allowed() -> bool {
    let lim = own_day_limit();
    lim == 0 || day_used() < lim
}

/// Direkt gelieferte Menge eines Seeders in dieselbe Tagessumme zählen.
pub fn direct_sent(n: u64) {
    if !is_seeder() {
        return;
    }
    let day = day_no();
    {
        let mut g = SEED_DAY.lock().unwrap_or_else(|e| e.into_inner());
        if g.0 != day {
            *g = (day, 0);
        }
        g.1 += n;
    }
    *SEED_LAST_GET.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    hist_add(day, n);
}

/// true = darf noch liefern; zählt `n` Bytes hinzu.
fn seed_allow(n: u64) -> bool {
    let lim = seed_limit_bytes();
    let day = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86400).unwrap_or(0);
    let mut g = SEED_DAY.lock().unwrap_or_else(|e| e.into_inner());
    if g.0 != day {
        *g = (day, 0);
    }
    if lim != 0 && g.1 + n > lim {
        return false;
    }
    g.1 += n;
    drop(g);
    hist_add(day, n);
    true
}

/// Antwort eines Seeders auf GET: Blob aus dem eigenen Speicher, im Rahmen des Tageslimits.
fn seeder_get_reply(h: &str) -> Vec<u8> {
    info!("seeder: GET {} (lokal: {})", short(h), crate::network::Network::have(h));
    match crate::network::Network::local_blob(h) {
        Some(d) if !seed_allow(d.len() as u64) => {
            warn!("seeder: Tageslimit erreicht, GET abgelehnt");
            encode_resp(&Resp::No("Limit erreicht".into())).into_bytes()
        }
        Some(d) => {
            *SEED_LAST_GET.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
            let mut v = encode_resp(&Resp::Blob(d.len() as u64)).into_bytes();
            v.extend_from_slice(&d);
            v
        }
        None => encode_resp(&Resp::No("habe ich nicht".into())).into_bytes(),
    }
}

/// Eigene Seeder-ID, wenn dieser Node Direktverbindungen ausdrücklich anbietet (Seeder-Rolle und „Direktverbindung erlaubt“).
pub fn direct_offer() -> Option<String> {
    let id = SEED_OWN.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if id.is_empty() || crate::settings::get("offer_direct_ok").as_deref() != Some("1") {
        None
    } else {
        Some(id)
    }
}

/// Eigenes ALPN für Direktverbindungen zwischen Nodes unseres Typs (nur GET und PING, keine Registrierung).
const DIRECT_ALPN: &[u8] = b"lbry-node/direct/0";

#[derive(Debug, Clone)]
struct DirectProto;

impl ProtocolHandler for DirectProto {
    async fn accept(&self, conn: Connection) -> Result<(), AcceptError> {
        let mut n = 0u32;
        while let Ok((mut send, mut recv)) = conn.accept_bi().await {
            n += 1;
            if n > 600 {
                conn.close(4u32.into(), b"zu viele Anfragen");
                break;
            }
            tokio::spawn(async move {
                let reply: Vec<u8> = match recv.read_to_end(MAX_LINE).await {
                    Ok(b) => match parse_req(&String::from_utf8_lossy(&b)) {
                        Ok(Req::Get(h)) => seeder_get_reply(&h),
                        Ok(Req::Ping) => encode_resp(&Resp::Ok).into_bytes(),
                        _ => encode_resp(&Resp::No("nur GET".into())).into_bytes(),
                    },
                    Err(_) => return,
                };
                let _ = send.write_all(&reply).await;
                let _ = send.finish();
            });
        }
        Ok(())
    }
}

/// Seeder: hält bis zu drei Verbindungen zu verschiedenen Brücken. `first` ist eine eingetragene ID oder "auto".
/// Nur der Feed (keine Brücken-Rolle): ein Endpunkt mit demselben Schlüssel und Port, nur mit Gossip.
async fn run_feed_only() {
    let ep = match bind_endpoint("feed").await {
        Ok(e) => e,
        Err(e) => {
            warn!("feed: Endpoint: {e}");
            return;
        }
    };
    let Some(g) = crate::feed_net::make_gossip(&ep) else { return };
    let _router = Router::builder(ep.clone()).accept(iroh_gossip::ALPN, g.clone()).accept(crate::feed_img::ALPN, crate::feed_img::ImgProto).accept(crate::feed_meet::ALPN, crate::feed_meet::MeetProto).accept(crate::plive::ALPN, crate::plive::LiveProto).accept(crate::plive::SPEED_ALPN, crate::plive::SpeedProto).spawn();
    crate::feed_net::attach(ep, g);
    std::future::pending::<()>().await;
}

async fn run_seeder(first: String) {
    // Eingetragene Brücke kann `ID@IP:PORT` sein: ID bleibt überall die Kennung, die Adresse wird nur zum Verbinden gemerkt.
    let first = match split_pinned(&first) {
        Ok((id, addr)) => {
            if let Some(a) = addr {
                info!("seeder: feste Brücke {} mit Adresse {a} (geht auch ohne n0)", short(&id));
                hint_set(&id, a);
            }
            id
        }
        Err(_) => first,
    };
    let ep = match bind_endpoint("seeder").await {
        Ok(e) => e,
        Err(e) => {
            warn!("seeder: Endpoint: {e}");
            return;
        }
    };
    let own = ep.id().to_string();
    info!("seeder: eigene ID {own}");
    crate::seedset::start(|| MODE.lock().unwrap_or_else(|e| e.into_inner()).starts_with("seed:"));
    *SEED_OWN.lock().unwrap_or_else(|e| e.into_inner()) = own.clone();
    // Direktverbindung nur, wenn der Betreiber sie erlaubt hat (Karte „Was bietest du an?“).
    let direct_ok = crate::settings::get("offer_direct_ok").as_deref() == Some("1");
    let gossip = crate::feed_net::make_gossip(&ep);
    let _direct = if direct_ok || gossip.is_some() {
        let mut rb = Router::builder(ep.clone());
        if direct_ok {
            info!("seeder: Direktverbindung erlaubt");
            rb = rb.accept(DIRECT_ALPN, DirectProto);
        }
        if let Some(g) = &gossip {
            rb = rb.accept(iroh_gossip::ALPN, g.clone()).accept(crate::feed_img::ALPN, crate::feed_img::ImgProto).accept(crate::feed_meet::ALPN, crate::feed_meet::MeetProto).accept(crate::plive::ALPN, crate::plive::LiveProto).accept(crate::plive::SPEED_ALPN, crate::plive::SpeedProto);
        }
        Some(rb.spawn())
    } else {
        None
    };
    if let Some(g) = gossip {
        crate::feed_net::attach(ep.clone(), g);
    }
    const MAX_LINKS: usize = 3;
    let mut links: Vec<(String, tokio::task::JoinHandle<()>)> = Vec::new();
    loop {
        if !crate::way::now().bridge {
            // Von außen erreichbar: Der Node gibt direkt ab, eine Brücke würde nur unnötig Daten tragen. Die Verbindungen melden sich
            // selbst ab (run_link).
            if !links.is_empty() {
                info!("seeder: von außen erreichbar, gebe direkt ab, Brücken werden getrennt");
                links.clear();
                SEED_LINKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
                crate::dht::wake();
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
            continue;
        }
        links.retain(|(_, h)| !h.is_finished());
        SEED_LINKS.lock().unwrap_or_else(|e| e.into_inner()).retain(|(id, _)| links.iter().any(|(l, _)| l == id));
        // Eine fest eingetragene Brücke kommt zuerst dran, ohne die (bei schlechtem Netz langsame) Suche abzuwarten.
        if first != "auto" && links.len() < MAX_LINKS && !links.iter().any(|(l, _)| *l == first) {
            info!("seeder: Brücke {} wird verbunden (fest eingetragen)", short(&first));
            SEED_LINKS.lock().unwrap_or_else(|e| e.into_inner()).push((first.clone(), false));
            links.push((first.clone(), tokio::spawn(run_link(ep.clone(), first.clone()))));
        }
        if links.len() < MAX_LINKS {
            let o = own.clone();
            let found = tokio::task::spawn_blocking(move || discover_blocking(&o)).await.unwrap_or_default();
            let f2 = found.clone();
            let _ = tokio::task::spawn_blocking(move || probe_if_due(&f2)).await;
            if !crate::way::now().bridge {
                continue; // die Probe eben hat gezeigt, dass es ohne Brücke geht
            }
            let mut cands: Vec<String> = Vec::new();
            if first != "auto" {
                cands.push(first.clone());
            }
            cands.extend(found.into_iter().filter(|f| !f.closed).map(|f| f.id));
            let mut seen: HashSet<String> = HashSet::new();
            for id in cands {
                if links.len() >= MAX_LINKS {
                    break;
                }
                if !seen.insert(id.clone()) || links.iter().any(|(l, _)| *l == id) {
                    continue;
                }
                info!("seeder: Brücke {} wird verbunden", short(&id));
                SEED_LINKS.lock().unwrap_or_else(|e| e.into_inner()).push((id.clone(), false));
                let ep2 = ep.clone();
                let id2 = id.clone();
                links.push((id, tokio::spawn(run_link(ep2, id2))));
            }
            if links.is_empty() {
                info!("seeder: noch keine Brücke gefunden, neuer Versuch in 60 s");
            }
        }
        // Wartezeit in Ein-Sekunden-Schritten, damit „Jetzt suchen“ (rescan) sofort greift.
        let wait = if links.len() < MAX_LINKS { 60 } else { 300 };
        for _ in 0..wait {
            if RESCAN.swap(false, std::sync::atomic::Ordering::Relaxed) || !crate::way::now().bridge {
                break;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }
}

/// Wird von der Oberfläche gesetzt („Brücke finden“ → „Jetzt suchen“): die Seeder-Schleife sucht sofort neu.
static RESCAN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn rescan() {
    RESCAN.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn set_link(id: &str, up: bool) {
    let mut l = SEED_LINKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(x) = l.iter_mut().find(|x| x.0 == id) {
        x.1 = up;
    }
}

/// Anfragen der Brücke beantworten, bis die Verbindung endet.
async fn serve_bridge(conn: &Connection) {
    while let Ok((mut send, mut recv)) = conn.accept_bi().await {
        tokio::spawn(async move {
            let reply: Vec<u8> = match recv.read_to_end(MAX_LINE).await {
                Ok(b) => match parse_req(&String::from_utf8_lossy(&b)) {
                    Ok(Req::Get(h)) => seeder_get_reply(&h),
                    Ok(Req::Has(h)) => encode_resp(&if seeder_offers(&h) { Resp::Ok } else { Resp::No("habe ich nicht".into()) }).into_bytes(),
                    Ok(Req::Ping) => encode_resp(&Resp::Ok).into_bytes(),
                    _ => encode_resp(&Resp::No("nur GET".into())).into_bytes(),
                },
                Err(_) => return,
            };
            let _ = send.write_all(&reply).await;
            let _ = send.finish();
        });
    }
}

/// Antwort auf HAS. Bei eingeschränktem Angebot wird nicht verraten, was sonst noch im Ordner liegt.
fn seeder_offers(h: &str) -> bool {
    crate::settings::get("seed_scope").as_deref() != Some("uploads") && crate::network::Network::have(h)
}

async fn ask(conn: &Connection, r: &Req) -> Result<Resp, String> {
    match tokio::time::timeout(Duration::from_secs(20), send_line(conn, r)).await {
        Ok(x) => x,
        Err(_) => Err("Brücke antwortet nicht".into()),
    }
}

/// Der Brücke melden, was angeboten wird, und es aktuell halten. Kehrt zurück, wenn die Verbindung nicht mehr taugt.
async fn report(conn: &Connection) {
    let new = matches!(ask(conn, &Req::Hello(FEATURE_VID.into())).await, Ok(Resp::Ok));
    info!("seeder: Meldung {}", if new { "je Video (SD und Head)" } else { "je Blob (ältere Brücke)" });
    let r = if new { report_vids(conn).await } else { report_blobs(conn).await };
    if let Err(e) = r {
        warn!("seeder: Meldung fehlgeschlagen: {e}");
    }
}

/// Meldungen je Minute, mit Abstand zur Grenze der Brücke (120).
const MSG_GAP: Duration = Duration::from_millis(600);

async fn report_vids(conn: &Connection) -> Result<(), String> {
    let mut known: HashSet<H48> = HashSet::new();
    let mut full: Option<Instant> = None;
    let mut maybe: HashSet<H48> = HashSet::new(); // letzte Meldung passte nur zum Teil
    loop {
        let seen = crate::seedset::generation();
        let now = crate::seedset::current();
        let del: Vec<String> = known.iter().chain(maybe.iter()).filter(|h| !now.contains_key(*h)).map(hex).collect();
        // Ist die Brücke voll, nur alle zehn Minuten wieder versuchen
        let add: Vec<H48> = if full.map(|t| t.elapsed() < Duration::from_secs(600)).unwrap_or(false) { Vec::new() } else { now.keys().filter(|h| !known.contains(*h)).copied().collect() };
        let (n_add, n_del) = (add.len(), del.len());
        for c in del.chunks(MAX_HASHES_PER_MSG) {
            ask(conn, &Req::Gone(c.to_vec())).await?;
            tokio::time::sleep(MSG_GAP).await;
        }
        known.retain(|h| now.contains_key(h));
        maybe.retain(|h| now.contains_key(h));
        for c in add.chunks(MAX_HASHES_PER_MSG / 2) {
            let msg = Req::Vid(c.iter().filter_map(|h| now.get(h).map(|v| (hex(h), hex(&v.head)))).collect());
            loop {
                match ask(conn, &msg).await? {
                    Resp::No(w) if w == FULL => {
                        full = Some(Instant::now());
                        maybe.extend(c.iter().copied());
                        break;
                    }
                    Resp::No(w) if w.contains("zu viele") => tokio::time::sleep(Duration::from_secs(20)).await,
                    Resp::No(w) => return Err(w),
                    _ => {
                        full = None;
                        known.extend(c.iter().copied());
                        break;
                    }
                }
            }
            if full.is_some() {
                warn!("seeder: die Brücke nimmt keine weiteren Videos an ({} gemeldet, {} angeboten)", known.len(), now.len());
                break;
            }
            tokio::time::sleep(MSG_GAP).await;
        }
        if n_add + n_del > 0 {
            info!("seeder: +{n_add} -{n_del} Videos, {} gemeldet", known.len());
        } else if !matches!(ask(conn, &Req::Ping).await?, Resp::Ok) {
            return Err("kein PING".into());
        }
        // Bis zum nächsten Lebenszeichen warten, Neues aber gleich melden
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(30) && crate::seedset::generation() == seen {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }
}

/// Ältere Brücke: jeden Blob einzeln melden, wie früher.
async fn report_blobs(conn: &Connection) -> Result<(), String> {
    let mut known: Arc<HashSet<H48>> = Arc::new(HashSet::new());
    loop {
        let now = tokio::task::spawn_blocking(local_hashes).await.map_err(|e| e.to_string())?;
        let add: Vec<String> = now.difference(&known).map(hex).collect();
        let del: Vec<String> = known.difference(&now).map(hex).collect();
        if !add.is_empty() || !del.is_empty() {
            tokio::time::timeout(Duration::from_secs(20), announce(conn, &add, &del)).await.map_err(|_| "Brücke antwortet nicht".to_string())??;
            info!("seeder: +{} -{} gemeldet", add.len(), del.len());
            known = now;
        } else if !matches!(ask(conn, &Req::Ping).await?, Resp::Ok) {
            return Err("kein PING".into());
        }
        tokio::time::sleep(Duration::from_secs(30)).await;
    }
}

/// Eine Verbindung zu einer Brücke. Endet nach fünf Fehlversuchen in Folge, dann sucht `run_seeder` Ersatz.
/// Endet, sobald keine Brücke mehr gebraucht wird (way.rs).
async fn until_direct() {
    while crate::way::now().bridge {
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn run_link(ep: Endpoint, bridge: String) {
    let target: EndpointId = match bridge.parse() {
        Ok(t) => t,
        Err(e) => {
            warn!("seeder: Brücken-ID ungültig: {e}");
            return;
        }
    };
    let mut fails = 0u32;
    loop {
        if !crate::way::now().bridge {
            return;
        }
        let dest = match hint_get(&bridge) {
            Some(a) => EndpointAddr::new(target).with_ip_addr(a),
            None => EndpointAddr::new(target),
        };
        match ep.connect(dest, ALPN).await {
            Ok(conn) => {
                info!("seeder: mit der Brücke {} verbunden", short(&bridge));
                set_link(&bridge, true);
                let up_since = Instant::now();
                // Melden und Liefern laufen nebeneinander: eine lange Meldung darf keinen Abruf aufhalten.
                tokio::select! {
                    _ = report(&conn) => {}
                    _ = serve_bridge(&conn) => {}
                    _ = until_direct() => {}
                    _ = note_ip(&conn, &bridge) => {}
                }
                conn.close(0u32.into(), b"ende");
                if !crate::way::now().bridge {
                    info!("seeder: Brücke {} abgemeldet", short(&bridge));
                    return;
                }
                set_link(&bridge, false);
                if up_since.elapsed() > Duration::from_secs(60) {
                    fails = 0;
                } else {
                    fails += 1;
                }
                warn!("seeder: Verbindung zu {} beendet, neuer Versuch in 15 s", short(&bridge));
            }
            Err(e) => {
                fails += 1;
                warn!("seeder: Verbindung zur Brücke {} fehlgeschlagen: {e}", short(&bridge));
            }
        }
        if fails >= 5 {
            warn!("seeder: Brücke {} gibt auf, suche Ersatz", short(&bridge));
            return;
        }
        tokio::time::sleep(Duration::from_secs(15)).await;
    }
}

// ───────────── Direkttest zwischen zwei Geräten ─────────────
// `lbry-oxide --iroh-listen` (Empfänger, zeigt seine ID) und `lbry-oxide --iroh-dial <ID>` (Gegenstelle).
// Beide benutzen einen eigenen Schlüssel (iroh_test_key.bin), damit die ID der laufenden Node unberührt bleibt.
// Der Test schickt 5 MiB hin, bekommt sie zurück und zeigt, ob der Weg direkt oder über das Relay lief.

const TEST_ALPN: &[u8] = b"lbry-node/test/0";
const TEST_KEY_FILE: &str = "iroh_test_key.bin";
const TEST_BYTES: usize = 8 * 1024 * 1024;

fn load_test_key() -> SecretKey {
    if let Ok(b) = std::fs::read(TEST_KEY_FILE) {
        if let Ok(a) = <[u8; 32]>::try_from(b.as_slice()) {
            return SecretKey::from_bytes(&a);
        }
    }
    let k = SecretKey::generate();
    let _ = std::fs::write(TEST_KEY_FILE, k.to_bytes());
    k
}

/// Alle offenen Wege einer Verbindung als Text. `*` kennzeichnet den Weg, über den gerade gesendet wird.
fn path_summary(conn: &Connection) -> String {
    let list = conn.paths();
    let mut out: Vec<String> = Vec::new();
    for p in list.iter() {
        let kind = if p.is_relay() {
            "Relay"
        } else if p.is_ip() {
            "direkt"
        } else {
            "?"
        };
        out.push(format!("{}{} ({} ms) {:?}", if p.is_selected() { "*" } else { "" }, kind, p.rtt().as_millis(), p.remote_addr()));
    }
    if out.is_empty() {
        "kein Weg".to_string()
    } else {
        out.join(" | ")
    }
}

/// "direkt", "Relay" oder "unbekannt": der Weg, der gerade zum Senden gewählt ist.
fn selected_kind(conn: &Connection) -> &'static str {
    let list = conn.paths();
    for p in list.iter() {
        if p.is_selected() {
            return if p.is_relay() {
                "Relay"
            } else if p.is_ip() {
                "direkt"
            } else {
                "?"
            };
        }
    }
    "unbekannt"
}

#[derive(Debug, Clone)]
struct TestProto;

impl ProtocolHandler for TestProto {
    async fn accept(&self, conn: Connection) -> Result<(), AcceptError> {
        let peer = conn.remote_id().to_string();
        println!("Verbindung von {}…", peer.chars().take(10).collect::<String>());
        // Jeder Stream ist eine Anfrage: entweder eine Last hoch (wird mit "K" quittiert)
        // oder "DL <Bytes>" (der Empfänger schickt so viele Nullbytes zurück).
        while let Ok((mut send, mut recv)) = conn.accept_bi().await {
            let t = Instant::now();
            match recv.read_to_end(TEST_BYTES + 1024).await {
                Ok(data) => {
                    let n = data.len();
                    if n < 32 && data.starts_with(b"DL ") {
                        let want: usize = String::from_utf8_lossy(&data[3..]).trim().parse().unwrap_or(0);
                        let want = want.min(TEST_BYTES);
                        let out = vec![0u8; want];
                        let _ = send.write_all(&out).await;
                        let _ = send.finish();
                        println!("  {} KiB gesendet (Anfrage nach {:.1} s) | Wege: {}", want / 1024, t.elapsed().as_secs_f32(), path_summary(&conn));
                    } else {
                        let _ = send.write_all(b"K").await;
                        let _ = send.finish();
                        println!("  {} KiB erhalten in {:.1} s | Wege: {}", n / 1024, t.elapsed().as_secs_f32(), path_summary(&conn));
                    }
                }
                Err(e) => {
                    println!("  Lesefehler: {e}");
                    break;
                }
            }
        }
        println!("  Verbindung beendet");
        Ok(())
    }
}

fn test_runtime() -> Option<tokio::runtime::Runtime> {
    match tokio::runtime::Builder::new_multi_thread().enable_all().worker_threads(2).thread_name("iroh-rt2").build() {
        Ok(r) => Some(r),
        Err(e) => {
            println!("Runtime: {e}");
            None
        }
    }
}

/// Empfänger: wartet auf `--iroh-dial`. Beenden mit Strg+C.
pub fn test_listen() {
    let Some(rt) = test_runtime() else { return };
    rt.block_on(async {
        let ep = match builder().secret_key(load_test_key()).bind().await {
            Ok(e) => e,
            Err(e) => {
                println!("Endpoint: {e}");
                return;
            }
        };
        let router = Router::builder(ep).accept(TEST_ALPN, TestProto).spawn();
        router.endpoint().online().await;
        let id = router.endpoint().id().to_string();
        println!("EMPFÄNGER BEREIT.\nID: {id}\nAuf dem anderen Gerät:  lbry-oxide --iroh-dial {id}\nBeenden mit Strg+C.");
        std::future::pending::<()>().await;
    });
}

/// Gegenstelle: verbindet sich mit `id`, schickt dreimal `mib` MiB hin und zurück und zeigt den Weg.
/// Hoch (zum Empfänger) und runter (zurück) werden getrennt gemessen: Der Empfänger beginnt erst zu antworten,
/// wenn er alles gelesen hat, also ist die Zeit bis zum ersten Antwort-Byte die Hochzeit.
pub fn test_dial(id: &str, mib: usize) {
    let Some(rt) = test_runtime() else { return };
    let id = id.trim().to_string();
    let mib = mib.clamp(1, 8);
    rt.block_on(async {
        let target: EndpointId = match id.parse() {
            Ok(t) => t,
            Err(e) => {
                println!("Ungültige ID: {e}");
                return;
            }
        };
        let ep = match builder().secret_key(load_test_key()).bind().await {
            Ok(e) => e,
            Err(e) => {
                println!("Endpoint: {e}");
                return;
            }
        };
        println!("Verbinde mit {}… (bis zu 30 s)", id.chars().take(10).collect::<String>());
        let t0 = Instant::now();
        let conn = match tokio::time::timeout(Duration::from_secs(30), ep.connect(target, TEST_ALPN)).await {
            Ok(Ok(c)) => c,
            Ok(Err(e)) => {
                println!("ERGEBNIS: Verbindung fehlgeschlagen: {e}");
                ep.close().await;
                return;
            }
            Err(_) => {
                println!("ERGEBNIS: Zeitüberschreitung nach 30 s, Gegenstelle nicht gefunden");
                ep.close().await;
                return;
            }
        };
        println!("Verbunden nach {:.1} s. Wege: {}", t0.elapsed().as_secs_f32(), path_summary(&conn));
        tokio::time::sleep(Duration::from_secs(3)).await;
        println!("Ruhe-Umlaufzeit (nach 3 s ohne Last): {}", path_summary(&conn));
        let size = mib * 1024 * 1024;
        let payload = vec![0u8; size];
        let mut kinds: Vec<&'static str> = Vec::new();
        for round in 1..=3 {
            if round > 1 {
                tokio::time::sleep(Duration::from_secs(4)).await;
            }
            // Hoch: Last schicken, auf die Quittung "K" warten. Runter: "DL <Bytes>" schicken, Daten lesen.
            let t = Instant::now();
            let up = async {
                let (mut s, mut r) = conn.open_bi().await.map_err(|e| e.to_string())?;
                s.write_all(&payload).await.map_err(|e| e.to_string())?;
                s.finish().map_err(|e| e.to_string())?;
                let ack = r.read_to_end(64).await.map_err(|e| e.to_string())?;
                Ok::<usize, String>(ack.len())
            };
            let up_s = match tokio::time::timeout(Duration::from_secs(90), up).await {
                Ok(Ok(_)) => t.elapsed().as_secs_f32().max(0.001),
                Ok(Err(e)) => {
                    println!("Runde {round}: Fehler beim Hochladen: {e}");
                    break;
                }
                Err(_) => {
                    println!("Runde {round}: Zeitüberschreitung beim Hochladen (90 s)");
                    break;
                }
            };
            let up_path = path_summary(&conn);
            let t2 = Instant::now();
            let down = async {
                let (mut s, mut r) = conn.open_bi().await.map_err(|e| e.to_string())?;
                s.write_all(format!("DL {size}").as_bytes()).await.map_err(|e| e.to_string())?;
                s.finish().map_err(|e| e.to_string())?;
                let b = r.read_to_end(TEST_BYTES + 1024).await.map_err(|e| e.to_string())?;
                Ok::<usize, String>(b.len())
            };
            match tokio::time::timeout(Duration::from_secs(90), down).await {
                Ok(Ok(got)) => {
                    let down_s = t2.elapsed().as_secs_f32().max(0.001);
                    let up_m = (size as f32 * 8.0) / 1_000_000.0 / up_s;
                    let down_m = (got as f32 * 8.0) / 1_000_000.0 / down_s;
                    let kind = selected_kind(&conn);
                    kinds.push(kind);
                    println!(
                        "Runde {round}: hoch {:.1} s = {:.1} Mbit/s | runter {:.1} s = {:.1} Mbit/s | Weg: {} | nach hoch: {} | nach runter: {}",
                        up_s,
                        up_m,
                        down_s,
                        down_m,
                        kind,
                        up_path,
                        path_summary(&conn)
                    );
                }
                Ok(Err(e)) => {
                    println!("Runde {round}: Fehler beim Herunterladen: {e}");
                    break;
                }
                Err(_) => {
                    println!("Runde {round}: Zeitüberschreitung beim Herunterladen (90 s)");
                    break;
                }
            }
        }
        let end = kinds.last().copied().unwrap_or("unbekannt");
        let first = kinds.first().copied().unwrap_or("unbekannt");
        println!("ERGEBNIS: Weg am Ende: {end} (nach der ersten Runde: {first}). 'direkt' = die beiden Geräte sprechen ohne Relay miteinander. 'hoch' = Richtung zur Gegenstelle, 'runter' = zurück.");
        conn.close(0u32.into(), b"fertig");
        ep.close().await;
    });
}

#[cfg(test)]
mod pinned_tests {
    use super::*;

    const ID: &str = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";

    #[test]
    fn direct_first_aus_holt_nichts() {
        // Standard: direct_first und direct_client sind aus, es wird nichts versucht und nichts geändert
        let h = vec!["a".repeat(96)];
        assert_eq!(direct_first_pass(&"b".repeat(96), &h, 1), 0);
    }

    #[test]
    fn feste_bruecke_mit_und_ohne_adresse() {
        assert_eq!(split_pinned(ID).unwrap(), (ID.to_string(), None));
        let (i, a) = split_pinned(&format!("  {}@203.0.113.7:7843 ", ID.to_uppercase())).unwrap();
        assert_eq!(i, ID);
        assert_eq!(a, Some("203.0.113.7:7843".parse().unwrap()));
        let (_, a6) = split_pinned(&format!("{ID}@[2001:db8::1]:7843")).unwrap();
        assert_eq!(a6, Some("[2001:db8::1]:7843".parse().unwrap()));
    }

    #[test]
    fn feste_bruecke_fehler() {
        assert!(split_pinned("kurz").is_err());
        assert!(split_pinned(&format!("{ID}@")).is_err());
        assert!(split_pinned(&format!("{ID}@203.0.113.7")).is_err());
        assert!(split_pinned(&format!("{ID}@irgendwas:7843")).is_err());
        assert!(split_pinned(&format!("@1.2.3.4:5")).is_err());
    }

    #[test]
    fn adresse_wird_gemerkt() {
        let a: std::net::SocketAddr = "10.1.2.3:7843".parse().unwrap();
        assert_eq!(hint_get("x_test_id"), None);
        hint_set("x_test_id", a);
        assert_eq!(hint_get("x_test_id"), Some(a));
    }
}
