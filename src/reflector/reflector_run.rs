//! Reflector im Node: Listener, Quota, Limits pro IP, Buchführung.
//!
//! Das Protokoll selbst steht in `reflector.rs`. Hier hängt es am Speicher des
//! Nodes. Gespiegelte Blobs liegen wie alle anderen in `blobs/`; welche davon
//! über den Reflector kamen, steht in `reflected.txt` (Hash, Größe, Zeit).
//! Die Quota (`reflector_gb` in node_config.json, 0 = aus) begrenzt nur diese
//! fremden Blobs. Das Gesamtlimit des Speichers gilt zusätzlich.

use log::{debug, info, warn};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::net::TcpListener;
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use crate::network::Network;
use crate::reflector::{self, Backend};

const INDEX_FILE: &str = "reflected.txt";
const GIB: u64 = 1024 * 1024 * 1024;
/// Gleichzeitige Verbindungen pro IP und insgesamt.
const MAX_CONN_PER_IP: usize = 4;
const MAX_CONN_TOTAL: usize = 64;

struct State {
    loaded: bool,
    /// hash -> Größe der über den Reflector erhaltenen Blobs
    index: HashMap<String, u64>,
    total: u64,
    last_at: u64,
    accepted: u64,
    rejected: u64,
    listening: Option<u16>,
    conns: usize,
    /// ip -> (Tag, Bytes heute, offene Verbindungen)
    ips: HashMap<String, (u64, u64, usize)>,
    /// (Zeitpunkt, Quota in Bytes, Gesamtlimit in Bytes)
    cfg_cache: Option<(Instant, u64, u64)>,
    /// (Zeitpunkt, belegte Bytes im Speicher)
    used_cache: Option<(Instant, u64)>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let st = g.get_or_insert_with(|| State {
        loaded: false,
        index: HashMap::new(),
        total: 0,
        last_at: 0,
        accepted: 0,
        rejected: 0,
        listening: None,
        conns: 0,
        ips: HashMap::new(),
        cfg_cache: None,
        used_cache: None,
    });
    if !st.loaded {
        st.loaded = true;
        load_index(st);
    }
    f(st)
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn load_index(st: &mut State) {
    let Ok(text) = fs::read_to_string(INDEX_FILE) else { return };
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let (Some(h), Some(sz)) = (it.next(), it.next()) else { continue };
        let Ok(sz) = sz.parse::<u64>() else { continue };
        if !reflector::is_hash(h) || !crate::shelf::exists(h) {
            continue;
        }
        if st.index.insert(h.to_string(), sz).is_none() {
            st.total += sz;
        }
        if let Some(ts) = it.next().and_then(|t| t.parse::<u64>().ok()) {
            st.last_at = st.last_at.max(ts);
        }
    }
}

/// Hashes der Blobs, die über den Reflector auf diesen Node kamen (aus reflected.txt).
pub fn reflected_set() -> std::collections::HashSet<String> {
    with(|st| st.index.keys().cloned().collect())
}

/// Gelöschte Blobs aus der Reflector-Buchführung nehmen (Speicher und reflected.txt).
pub fn unreflect(hashes: &[String]) {
    let drop: std::collections::HashSet<&String> = hashes.iter().collect();
    let lines = with(|st| {
        for h in hashes {
            if let Some(sz) = st.index.remove(h) {
                st.total = st.total.saturating_sub(sz);
            }
        }
        st.used_cache = None;
        st.index.iter().map(|(h, sz)| format!("{h} {sz} {}\n", st.last_at)).collect::<String>()
    });
    let _ = drop;
    let _ = fs::write(INDEX_FILE, lines);
}

/// Quota und Gesamtlimit aus der Config, höchstens alle 2 Sekunden neu gelesen.
fn limits(st: &mut State) -> (u64, u64) {
    if let Some((t, q, l)) = st.cfg_cache {
        if t.elapsed() < Duration::from_secs(2) {
            return (q, l);
        }
    }
    let (q, l) = match crate::config::NodeConfig::load("node_config.json") {
        Ok(c) => (c.reflector_gb.saturating_mul(GIB), c.storage_limit_gb.saturating_mul(GIB)),
        Err(_) => (0, 0),
    };
    st.cfg_cache = Some((Instant::now(), q, l));
    (q, l)
}

fn used_now(st: &mut State) -> u64 {
    if let Some((t, u)) = st.used_cache {
        if t.elapsed() < Duration::from_secs(10) {
            return u;
        }
    }
    let u = Network::used_bytes();
    st.used_cache = Some((Instant::now(), u));
    u
}

fn ip_daily_limit() -> u64 {
    std::env::var("LBRY_REFLECT_IP_DAILY_MB")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(1024)
        * 1024
        * 1024
}

struct NodeBackend;

impl Backend for NodeBackend {
    fn enabled(&self) -> bool {
        with(|st| limits(st).0 > 0)
    }

    fn have(&self, hash: &str) -> bool {
        Network::have(hash)
    }

    fn capacity(&self) -> Option<(u64, u64)> {
        Some(with(|st| (limits(st).0 / GIB, st.total / GIB)))
    }

    fn may_accept(&self, ip: &str, size: u64) -> bool {
        let day = now() / 86400;
        let daily = ip_daily_limit();
        with(|st| {
            let (quota, limit) = limits(st);
            if quota == 0 || st.total.saturating_add(size) > quota {
                return false;
            }
            if limit > 0 && used_now(st).saturating_add(size) > limit {
                return false;
            }
            match st.ips.get(ip) {
                Some((d, bytes, _)) if *d == day && daily > 0 && bytes.saturating_add(size) > daily => false,
                _ => true,
            }
        })
    }

    fn store(&self, ip: &str, hash: &str, data: &[u8], is_sd: bool) -> Result<(), String> {
        if is_sd {
            let sd = crate::blobex::decode_sd(data)?;
            if sd.blobs.is_empty() {
                return Err("SD-Blob ohne Blobs".to_string());
            }
        }
        let size = data.len() as u64;
        let (quota, limit_gb) = with(|st| {
            let (q, l) = limits(st);
            (q, l / GIB)
        });
        if quota == 0 {
            return Err("Reflector aus".to_string());
        }
        let already = with(|st| st.total);
        if already.saturating_add(size) > quota {
            return Err("Quota erreicht".to_string());
        }
        Network::save_blob(limit_gb, hash, data)?;
        if is_sd {
            crate::dht::wake();
        }
        let day = now() / 86400;
        let ts = now();
        with(|st| {
            if st.index.insert(hash.to_string(), size).is_none() {
                st.total += size;
            }
            st.last_at = ts;
            st.accepted += 1;
            let e = st.ips.entry(ip.to_string()).or_insert((day, 0, 0));
            if e.0 != day {
                e.0 = day;
                e.1 = 0;
            }
            e.1 += size;
            st.used_cache = None;
        });
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(INDEX_FILE) {
            let _ = writeln!(f, "{hash} {size} {ts}");
        }
        Ok(())
    }

    fn needed(&self, sd_hash: &str) -> Vec<String> {
        let Some(sd) = crate::streams::read_sd(sd_hash) else { return Vec::new() };
        sd.blobs
            .iter()
            .filter(|e| e.length > 0 && !e.blob_hash.trim().is_empty())
            .map(|e| e.blob_hash.trim().to_ascii_lowercase())
            .filter(|h| reflector::is_hash(h) && !Network::have(h))
            .take(2000)
            .collect()
    }

    fn done(&self, ip: &str, accepted: u32, rejected: u32, bytes: u64, why: &str) {
        with(|st| st.rejected += rejected as u64);
        if accepted + rejected > 0 {
            info!(
                "Reflector {}: {} angenommen, {} abgelehnt, {} B, Ende: {}",
                ip, accepted, rejected, bytes, why
            );
        } else {
            debug!("Reflector {}: nichts übertragen, Ende: {}", ip, why);
        }
    }
}

/// Listener starten. Port aus LBRY_REFLECTOR_PORT (Standard 5566, 0 = kein Listener).
pub fn start() {
    if crate::anon::on() {
        info!("Reflector: aus (Anonym-Modus)");
        return;
    }
    if crate::settings::viewer() || crate::limits::phone() {
        info!("Reflector: aus (Zuschauer-Modus oder Handy)");
        return;
    }
    let port: u16 = std::env::var("LBRY_REFLECTOR_PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(5566);
    if port == 0 {
        info!("Reflector: Listener aus (LBRY_REFLECTOR_PORT=0)");
        return;
    }
    let listener = match TcpListener::bind(("0.0.0.0", port)) {
        Ok(l) => l,
        Err(e) => {
            warn!("Reflector: Port {} nicht verfügbar: {}", port, e);
            return;
        }
    };
    with(|st| st.listening = Some(port));
    crate::portmap::add_extra(port, "TCP");
    let quota_gb = with(|st| limits(st).0 / GIB);
    info!(
        "Reflector lauscht auf Port {} (Quota {} GB, {} gespiegelte Blobs bekannt)",
        port,
        quota_gb,
        with(|st| st.index.len())
    );
    crate::thr::spawn(move || {
        for conn in listener.incoming() {
            let Ok(stream) = conn else {
                thread::sleep(Duration::from_millis(200));
                continue;
            };
            if !crate::settings::node_on() {
                continue;
            }
            let ip = match stream.peer_addr() {
                Ok(a) => a.ip().to_string(),
                Err(_) => continue,
            };
            // Ist der Reflector aus, kostet uns eine Verbindung fast nichts: gleich zu.
            if !NodeBackend.enabled() {
                continue;
            }
            let day = now() / 86400;
            let admitted = with(|st| {
                if st.conns >= MAX_CONN_TOTAL {
                    return false;
                }
                if st.ips.len() > 4000 {
                    st.ips.retain(|_, v| v.0 == day || v.2 > 0);
                }
                let e = st.ips.entry(ip.clone()).or_insert((day, 0, 0));
                if e.2 >= MAX_CONN_PER_IP {
                    return false;
                }
                e.2 += 1;
                st.conns += 1;
                true
            });
            if !admitted {
                debug!("Reflector: zu viele Verbindungen von {}", ip);
                continue;
            }
            crate::thr::spawn(move || {
                reflector::serve(stream, &ip, &NodeBackend);
                with(|st| {
                    st.conns = st.conns.saturating_sub(1);
                    if let Some(e) = st.ips.get_mut(&ip) {
                        e.2 = e.2.saturating_sub(1);
                    }
                });
            });
        }
    });
}

/// JSON-Teil für /api/status.
pub fn json() -> String {
    with(|st| {
        let (quota, _) = limits(st);
        let ago = if st.last_at == 0 { -1 } else { now().saturating_sub(st.last_at) as i64 };
        format!(
            "{{\"listening\":{},\"port\":{},\"quota_bytes\":{},\"used_bytes\":{},\"blobs\":{},\"accepted\":{},\"rejected\":{},\"conns\":{},\"last_ago\":{}}}",
            st.listening.is_some(),
            st.listening.unwrap_or(0),
            quota,
            st.total,
            st.index.len(),
            st.accepted,
            st.rejected,
            st.conns,
            ago
        )
    })
}
