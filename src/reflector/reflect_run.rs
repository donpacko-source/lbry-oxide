//! Eigene Streams an einen Reflector schicken: Adresse, Hintergrund-Auftrag und Fortschritt für die Oberfläche.
//! Das Protokoll selbst steckt in `reflect_client.rs`.

use crate::reflect_client::{self, BlobRef};
use crate::stats::json_str;
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// Standard laut altem LBRY-Client; die Adresse prüft jeder Node selbst (Datei `reflector_upstream.txt`
/// im Arbeitsordner oder Umgebungsvariable LBRY_REFLECTOR_UPSTREAM überschreiben sie).
pub const DEFAULT_UPSTREAM: &str = "reflector.lbry.com:5566";
const FILE: &str = "reflector_upstream.txt";

#[derive(Clone)]
struct Job {
    sd_hash: String,
    state: &'static str, // "läuft" | "fertig" | "Fehler"
    done: usize,
    total: usize,
    sent: usize,
    skipped: usize,
    bytes: u64,
    sd_sent: bool,
    error: String,
    upstream: String,
    at: u64,
}

static JOBS: OnceLock<Mutex<Vec<Job>>> = OnceLock::new();
static CANCEL: AtomicBool = AtomicBool::new(false);

fn jobs() -> std::sync::MutexGuard<'static, Vec<Job>> {
    JOBS.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|e| e.into_inner())
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Host:Port prüfen (Port Pflicht, Zeichen eng begrenzt). Kein Schema, kein Pfad.
pub fn valid_address(a: &str) -> bool {
    crate::settings::valid_hostport(a)
}

pub fn upstream() -> String {
    if let Some(s) = crate::settings::get("reflector_upstream") {
        return s;
    }
    let from_file = std::fs::read_to_string(FILE).ok().and_then(|t| t.lines().next().map(|l| l.trim().to_string()));
    let from_env = std::env::var("LBRY_REFLECTOR_UPSTREAM").ok().map(|s| s.trim().to_string());
    for c in [from_file, from_env].into_iter().flatten() {
        if valid_address(&c) {
            return c;
        }
    }
    DEFAULT_UPSTREAM.to_string()
}

/// Alle Daten-Blobs eines lokal vollständigen Streams. `Err`, wenn etwas fehlt.
fn collect(sd_hash: &str) -> Result<(Vec<u8>, Vec<BlobRef>), String> {
    if !reflect_client::is_hash(sd_hash) {
        return Err("Hash ungültig".into());
    }
    let sd_data = crate::shelf::read(sd_hash).map_err(|_| "SD-Blob liegt nicht auf diesem Node".to_string())?;
    if crate::blob::hash_hex(&sd_data) != sd_hash {
        return Err("SD-Blob ist beschädigt (Hash passt nicht)".into());
    }
    let sd = crate::streams::read_sd(sd_hash).ok_or("SD-Blob nicht lesbar")?;
    let mut list = Vec::new();
    for e in &sd.blobs {
        let h = e.blob_hash.trim();
        if e.length == 0 || h.is_empty() {
            continue; // Abschluss-Blob
        }
        let size = std::fs::metadata(crate::shelf::path(h)).map_err(|_| format!("Blob {}… fehlt lokal, Stream ist nicht vollständig", &h[..12.min(h.len())]))?.len();
        list.push((h.to_string(), size));
    }
    if list.is_empty() {
        return Err("Stream hat keine Blobs".into());
    }
    Ok((sd_data, list))
}

fn update(sd_hash: &str, f: impl FnOnce(&mut Job)) {
    let mut g = jobs();
    if let Some(j) = g.iter_mut().rev().find(|j| j.sd_hash == sd_hash) {
        f(j);
    }
}

fn connect(addr: &str) -> Result<TcpStream, String> {
    if crate::anon::on() {
        return crate::anon::connect_str(addr, Duration::from_secs(20));
    }
    let addrs: Vec<_> = addr.to_socket_addrs().map_err(|e| format!("Adresse nicht auflösbar: {e}"))?.collect();
    let mut last = "keine Adresse".to_string();
    for a in addrs {
        match TcpStream::connect_timeout(&a, Duration::from_secs(10)) {
            Ok(s) => {
                crate::deliver::fast_send(&s);
                return Ok(s);
            }
            Err(e) => last = e.to_string(),
        }
    }
    Err(format!("Verbindung zum Reflector fehlgeschlagen: {last}"))
}

/// Startet den Auftrag im Hintergrund. `false`, wenn für diesen Stream schon einer läuft.
pub fn start(sd_hash: &str) -> Result<bool, String> {
    let (sd_data, blobs) = collect(sd_hash)?;
    // erreichbare Reflectors aus der Liste (schnellster zuerst), zuletzt die eingestellte Adresse
    let mut cands = crate::reflectors::candidates();
    let up0 = upstream();
    if !cands.contains(&up0) {
        cands.push(up0);
    }
    let up = cands[0].clone();
    {
        let mut g = jobs();
        if g.iter().any(|j| j.state == "läuft") {
            return Ok(false); // einer nach dem anderen, schont Reflector und Leitung
        }
        g.retain(|j| j.sd_hash != sd_hash);
        if g.len() > 30 {
            g.remove(0);
        }
        g.push(Job { sd_hash: sd_hash.into(), state: "läuft", done: 0, total: blobs.len(), sent: 0, skipped: 0, bytes: 0, sd_sent: false, error: String::new(), upstream: up.clone(), at: now() });
    }
    CANCEL.store(false, Ordering::SeqCst);
    let sd = sd_hash.to_string();
    crate::thr::spawn(move || {
        let res = (|| -> Result<reflect_client::Report, String> {
            let mut s = None;
            let mut last_err = String::new();
            for c in &cands {
                match connect(c) {
                    Ok(x) => {
                        update(&sd, |j| j.upstream = c.clone());
                        s = Some(x);
                        break;
                    }
                    Err(e) => last_err = e,
                }
            }
            let mut s = s.ok_or(last_err)?;
            let ready = |s: &TcpStream| {
                let _ = s.set_nodelay(true);
                let _ = s.set_read_timeout(Some(Duration::from_secs(60)));
                let _ = s.set_write_timeout(Some(Duration::from_secs(120)));
            };
            ready(&s);
            let to = s.peer_addr();
            let another = || {
                let a = to.as_ref().map_err(|e| e.to_string())?;
                connect(&a.to_string()).inspect(ready)
            };
            let hooks = reflect_client::Hooks {
                read_blob: &|h| crate::shelf::read(h).ok(),
                progress: &|d, t| update(&sd, |j| {
                    j.done = j.done.max(d);
                    j.total = t;
                }),
                cancel: &|| CANCEL.load(Ordering::SeqCst),
            };
            // Anonym bleibt es bei einer Verbindung
            reflect_client::push(&mut s, (!crate::anon::on()).then_some(&another), &sd, &sd_data, &blobs, &hooks)
        })();
        update(&sd, |j| match res {
            Ok(r) => {
                j.state = "fertig";
                j.sent = r.sent;
                j.skipped = r.skipped;
                j.bytes = r.bytes;
                j.sd_sent = r.sd_sent;
                j.done = j.total;
                j.at = now();
                println!("reflect: {} → {} (gesendet {}, schon dort {}, {} Bytes)", &sd[..16], j.upstream, r.sent, r.skipped, r.bytes);
            }
            Err(e) => {
                println!("reflect: {} → {} Fehler: {e}", &sd[..16], j.upstream);
                j.state = "Fehler";
                j.error = e;
                j.at = now();
            }
        });
    });
    Ok(true)
}

pub fn cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

/// Für die Oberfläche: Adresse und alle Aufträge.
pub fn json() -> String {
    let g = jobs();
    let items: Vec<String> = g
        .iter()
        .map(|j| {
            format!(
                "{{\"sd_hash\":{},\"state\":{},\"done\":{},\"total\":{},\"sent\":{},\"skipped\":{},\"bytes\":{},\"sd_sent\":{},\"error\":{},\"at\":{}}}",
                json_str(&j.sd_hash), json_str(j.state), j.done, j.total, j.sent, j.skipped, j.bytes, j.sd_sent, json_str(&j.error), j.at
            )
        })
        .collect();
    format!("{{\"ok\":true,\"upstream\":{},\"jobs\":[{}]}}", json_str(&upstream()), items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adressen() {
        for ok in ["reflector.lbry.com:5566", "a-b.c:1", "10.0.0.1:65535"] {
            assert!(valid_address(ok), "{ok}");
        }
        for bad in ["", "reflector.lbry.com", ":5566", "host:0", "host:70000", "http://x.com:1", "a b:1", "x.com:1/pfad", "-x.com:5", "x.com.:5", "a@b.com:5"] {
            assert!(!valid_address(bad), "{bad}");
        }
    }
}
