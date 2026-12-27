//! Vorschaubilder über den Node laden, damit fremde Bild-Server nur die Server-IP des Nodes sehen
//! und nicht die IP des Browsers. Der Node holt das Bild per `curl` (optional über LBRY_HTTP_PROXY),
//! prüft es und legt es in `thumbs/` ab (Quota, älteste zuerst entfernt).
//!
//! Schutz gegen Missbrauch des Nodes als Relais:
//! - nur https, nur Port 443, keine Zugangsdaten in der Adresse; Weiterleitungen (höchstens 3) nur nach https,
//!   und jede Station wird wieder komplett geprüft (Name, Adresse, Port)
//! - der Hostname wird vorher selbst aufgelöst; zeigt er auf eine private/lokale Adresse, wird abgelehnt.
//!   `curl --resolve` erzwingt danach genau diese geprüfte Adresse (kein DNS-Rebinding)
//! - höchstens 2 MB, Inhalt muss JPEG, PNG, GIF oder WebP sein (kein SVG, kein HTML)
//! - höchstens 8 gleichzeitige Abrufe, weitere warten, bis einer fertig ist. Dasselbe Bild wird nur einmal geholt, auch wenn es mehrere
//!   Karten zugleich wollen
//! - was der Bild-Server ablehnt, wird 10 Minuten lang nicht erneut versucht, nach Störungen der Leitung geht es nach 20 Sekunden wieder

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

const MAX_BYTES: usize = 2_000_000;
const MAX_HOPS: usize = 3;
const MAX_PARALLEL: usize = 8;
/// So lange wartet ein Bild darauf, dass andere fertig werden.
const MAX_WAIT: Duration = Duration::from_secs(20);
const FAIL_TTL: Duration = Duration::from_secs(600);
/// nach Störungen der Leitung (kein Netz, keine Antwort)
const LINE_TTL: Duration = Duration::from_secs(20);

/// Bilder, die gerade geholt werden
static BUSY: (Mutex<Vec<String>>, Condvar) = (Mutex::new(Vec::new()), Condvar::new());
/// Adresse -> ab wann es wieder versucht werden darf
static FAILED: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();

fn failed() -> &'static Mutex<HashMap<String, Instant>> {
    FAILED.get_or_init(|| Mutex::new(HashMap::new()))
}

fn dir() -> PathBuf {
    PathBuf::from("thumbs")
}

fn quota_bytes() -> u64 {
    std::env::var("LBRY_THUMB_MB").ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(200).clamp(1, 20_000) * 1024 * 1024
}

/// Öffentliche, global routbare IPv4-Adresse?
pub(crate) fn is_public(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || o[0] == 0
        || (o[0] == 100 && (64..128).contains(&o[1])) // CGNAT
        || (o[0] == 192 && o[1] == 0 && o[2] == 0)
        || (o[0] == 198 && (o[1] == 18 || o[1] == 19))
        || o[0] >= 240)
}

/// Prüft die Adresse und liefert den Hostnamen.
pub(crate) fn check_url(url: &str) -> Result<String, String> {
    let bad = || "Adresse nicht erlaubt".to_string();
    if url.len() > 400 || url.chars().any(|c| c.is_whitespace() || c.is_control() || "\"'\\<>`".contains(c)) {
        return Err(bad());
    }
    let rest = url.strip_prefix("https://").ok_or_else(bad)?;
    let auth = rest.split(['/', '?', '#']).next().unwrap_or("");
    if auth.is_empty() || auth.contains('@') || auth.starts_with('[') {
        return Err(bad());
    }
    let (host, port) = match auth.rsplit_once(':') {
        Some((h, p)) => (h, p),
        None => (auth, "443"),
    };
    if port != "443" {
        return Err(bad());
    }
    let host = host.to_ascii_lowercase();
    if host.is_empty()
        || host == "localhost"
        || !host.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".localdomain")
        || host.ends_with(".lan")
        || host.starts_with('.')
        || host.ends_with('.')
    {
        return Err(bad());
    }
    // wörtliche IPv4-Adresse muss öffentlich sein; Kurzformen wie 127.1 oder Zahlen gelten als unzulässig
    if host.chars().all(|c| c.is_ascii_digit() || c == '.') {
        match host.parse::<Ipv4Addr>() {
            Ok(ip) if is_public(ip) => {}
            _ => return Err(bad()),
        }
    }
    Ok(host)
}

/// Erkennt das Bildformat an den ersten Bytes.
pub(crate) fn sniff(b: &[u8]) -> Option<&'static str> {
    if b.len() >= 3 && b[..3] == [0xFF, 0xD8, 0xFF] {
        Some("image/jpeg")
    } else if b.len() >= 8 && b[..8] == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
        Some("image/png")
    } else if b.len() >= 6 && (&b[..6] == b"GIF87a" || &b[..6] == b"GIF89a") {
        Some("image/gif")
    } else if b.len() >= 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

fn key(url: &str) -> String {
    crate::claim::sha256(url.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

fn read_cached(dir: &Path, k: &str) -> Option<Vec<u8>> {
    let b = std::fs::read(dir.join(k)).ok()?;
    sniff(&b).map(|_| b)
}

/// Entfernt die ältesten Dateien, bis das Verzeichnis unter der Quota liegt.
pub(crate) fn evict(dir: &Path, quota: u64) {
    let mut files: Vec<(std::time::SystemTime, u64, PathBuf)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if let Ok(m) = e.metadata() {
                if m.is_file() {
                    files.push((m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len(), e.path()));
                }
            }
        }
    }
    let mut total: u64 = files.iter().map(|f| f.1).sum();
    if total <= quota {
        return;
    }
    files.sort_by_key(|f| f.0);
    for (_, len, p) in files {
        if total <= quota {
            break;
        }
        if std::fs::remove_file(&p).is_ok() {
            total = total.saturating_sub(len);
        }
    }
}

/// Belegt einen Platz für das Bild `k`. None: Es liegt inzwischen da oder es wurde kein Platz frei.
struct Turn(String);

impl Turn {
    fn take(k: &str, wait: Duration) -> Option<Turn> {
        let t0 = Instant::now();
        let mut g = BUSY.0.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            let same = g.iter().any(|x| x == k);
            if !same && g.len() < MAX_PARALLEL {
                g.push(k.to_string());
                return Some(Turn(k.to_string()));
            }
            let left = wait.checked_sub(t0.elapsed())?;
            g = BUSY.1.wait_timeout(g, left).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        BUSY.0.lock().unwrap_or_else(|e| e.into_inner()).retain(|x| *x != self.0);
        BUSY.1.notify_all();
    }
}

/// Ein neues Bild ablegen. Wie viel der Ordner belegt, zählt der Node mit: Vorher las er ihn nach jedem Bild ganz durch.
fn store(dir: &Path, k: &str, b: &[u8], quota: u64) {
    static TOTAL: Mutex<Option<u64>> = Mutex::new(None);
    let _ = std::fs::create_dir_all(dir);
    let tmp = dir.join(format!("{k}.part"));
    if std::fs::write(&tmp, b).is_err() || std::fs::rename(&tmp, dir.join(k)).is_err() {
        return;
    }
    let mut g = TOTAL.lock().unwrap_or_else(|e| e.into_inner());
    let n = g.map_or_else(|| used(dir), |n| n + b.len() as u64);
    *g = Some(if n > quota {
        evict(dir, quota / 10 * 9);
        used(dir)
    } else {
        n
    });
}

fn used(dir: &Path) -> u64 {
    std::fs::read_dir(dir).map(|rd| rd.flatten().filter_map(|e| e.metadata().ok()).filter(|m| m.is_file()).map(|m| m.len()).sum()).unwrap_or(0)
}

/// Holt das Bild (aus dem Cache oder aus dem Netz). Rückgabe: Bytes und Inhaltstyp.
pub fn get(url: &str) -> Result<(Vec<u8>, &'static str), String> {
    let host = check_url(url)?;
    get_inner(url, &host, &dir(), None)
}

/// `local`: nur für Tests, Abruf von `http://127.0.0.1:port` ohne Adressprüfung.
fn get_inner(url: &str, host: &str, dir: &Path, local: Option<u16>) -> Result<(Vec<u8>, &'static str), String> {
    let k = key(url);
    let cached = || read_cached(dir, &k).map(|b| (sniff(&b).unwrap_or("application/octet-stream"), b)).map(|(t, b)| (b, t));
    if let Some(x) = cached() {
        return Ok(x);
    }
    let recent = || failed().lock().ok().and_then(|m| m.get(&k).copied()).is_some_and(|t| Instant::now() < t);
    if recent() {
        return Err("Bild kürzlich nicht ladbar".into());
    }
    let _turn = Turn::take(&k, MAX_WAIT).ok_or("zu viele Abrufe gleichzeitig")?;
    // Beim Warten kann es schon jemand geholt haben
    if let Some(x) = cached() {
        return Ok(x);
    }
    if recent() {
        return Err("Bild kürzlich nicht ladbar".into());
    }
    let (r, ttl) = match follow(url, host, local) {
        Ok(b) => match sniff(&b) {
            Some(t) => {
                store(dir, &k, &b, quota_bytes());
                return Ok((b, t));
            }
            None => ("kein Bild (JPEG, PNG, GIF oder WebP erwartet)".to_string(), FAIL_TTL),
        },
        Err(e) => {
            let line = e.starts_with(LINE);
            (e, if line { LINE_TTL } else { FAIL_TTL })
        }
    };
    if let Ok(mut m) = failed().lock() {
        if m.len() > 2000 {
            m.clear();
        }
        m.insert(k.clone(), Instant::now() + ttl);
    }
    Err(r)
}

/// So beginnt die Meldung, wenn nicht der Bild-Server das Bild ablehnt, sondern die Leitung nicht mitmacht.
const LINE: &str = "keine Verbindung";

/// Name -> geprüfte, öffentliche Adresse. Fünf Minuten gemerkt, sonst kostete jedes Bild eine eigene Namensauflösung.
fn address(host: &str) -> Result<Ipv4Addr, String> {
    static KNOWN: Mutex<Vec<(String, Instant, Ipv4Addr)>> = Mutex::new(Vec::new());
    let known = || KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(x) = known().iter().find(|x| x.0 == host && x.1.elapsed() < Duration::from_secs(300)) {
        return Ok(x.2);
    }
    let ips: Vec<Ipv4Addr> = (host, 443)
        .to_socket_addrs()
        .map_err(|_| format!("{LINE}: Name nicht auflösbar"))?
        .filter_map(|a| match a.ip() {
            IpAddr::V4(v) => Some(v),
            _ => None,
        })
        .collect();
    if ips.is_empty() || ips.iter().any(|ip| !is_public(*ip)) {
        return Err("Adresse nicht erlaubt".into());
    }
    let mut g = known();
    g.retain(|x| x.0 != host && x.1.elapsed() < Duration::from_secs(300));
    if g.len() >= 50 {
        g.remove(0);
    }
    g.push((host.to_string(), Instant::now(), ips[0]));
    Ok(ips[0])
}

enum Dl {
    Body(Vec<u8>),
    Redirect(String),
}

/// Neue Adresse aus dem `Location`-Header: nur absolute https-Adressen oder Pfade auf demselben Host.
fn next_url(cur_host: &str, loc: &str) -> Result<String, String> {
    let loc = loc.trim();
    if loc.starts_with("https://") {
        Ok(loc.to_string())
    } else if loc.starts_with('/') && !loc.starts_with("//") {
        Ok(format!("https://{cur_host}{loc}"))
    } else {
        Err("Weiterleitung nicht erlaubt".into())
    }
}

/// Lädt die Adresse und folgt Weiterleitungen, jede Station wird neu geprüft.
fn follow(url: &str, host: &str, local: Option<u16>) -> Result<Vec<u8>, String> {
    let (mut cur, mut h) = (url.to_string(), host.to_string());
    for _ in 0..=MAX_HOPS {
        match download(&cur, &h, local)? {
            Dl::Body(b) => return Ok(b),
            Dl::Redirect(loc) => {
                let next = next_url(&h, &loc)?;
                h = check_url(&next)?;
                cur = next;
            }
        }
    }
    Err("zu viele Weiterleitungen".into())
}

fn download(url: &str, host: &str, local: Option<u16>) -> Result<Dl, String> {
    let target = match local {
        Some(port) => format!("http://127.0.0.1:{port}{}", url.splitn(4, '/').nth(3).map(|p| format!("/{p}")).unwrap_or_else(|| "/".into())),
        None => url.to_string(),
    };
    let mut r = crate::http::Request::get(&target);
    r.max_body = MAX_BYTES as u64;
    r.timeout = Duration::from_secs(15);
    r.allow_http = local.is_some();
    r.keep = true;
    // Mit Proxy löst dieser den Namen selbst auf, die lokale Prüfung gilt dann nicht (der Client nutzt dann curl).
    if local.is_none() && crate::http::proxy().is_none() && !crate::anon::on() {
        // Verbunden wird genau mit der geprüften Adresse
        r.pin = Some(vec![std::net::SocketAddr::new(IpAddr::V4(address(host)?), 443)]);
    }
    let resp = crate::http::send(&r).map_err(|e| if e == "Antwort zu groß" { "Bild zu groß".to_string() } else { format!("{LINE}: {e}") })?;
    let code = resp.head.status;
    if (300..400).contains(&code) {
        let loc = resp.head.header("location").unwrap_or("").trim();
        if loc.is_empty() {
            return Err("Weiterleitung ohne Ziel".into());
        }
        // Im Test zeigt die Adresse auf den lokalen Server, dort zählt nur der Pfad
        let loc = match local {
            Some(port) => loc.strip_prefix(&format!("http://127.0.0.1:{port}")).unwrap_or(loc),
            None => loc,
        };
        return Ok(Dl::Redirect(loc.to_string()));
    }
    if !(200..300).contains(&code) {
        return Err(format!("Bild nicht ladbar: HTTP {code}"));
    }
    Ok(Dl::Body(resp.body))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn tmpdir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("blobex-thumbs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn png() -> Vec<u8> {
        let mut v = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        v.extend_from_slice(&[0u8; 64]);
        v
    }

    fn serve(bodies: Vec<Vec<u8>>) -> (u16, std::thread::JoinHandle<()>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let h = crate::thr::spawn(move || {
            for body in bodies {
                let (mut s, _) = l.accept().unwrap();
                let mut buf = [0u8; 2048];
                let _ = s.read(&mut buf);
                let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = s.write_all(&body);
            }
        });
        (port, h)
    }

    /// Ein Bild-Server, der sich Zeit lässt. Zählt, wie oft er gefragt wurde.
    fn slow(ms: u64) -> (u16, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let n = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let c = n.clone();
        crate::thr::spawn(move || {
            for s in l.incoming() {
                let (mut s, c) = (s.unwrap(), c.clone());
                crate::thr::spawn(move || {
                    let mut buf = [0u8; 2048];
                    while s.read(&mut buf).is_ok_and(|n| n > 0) {
                        c.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        std::thread::sleep(Duration::from_millis(ms));
                        let body = png();
                        let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
                        let _ = s.write_all(&body);
                    }
                });
            }
        });
        (port, n)
    }

    #[test]
    fn eine_ganze_seite_auf_einmal() {
        let d = tmpdir("seite");
        let (port, asked) = slow(60);
        // 24 Karten zugleich, je zwei mit demselben Bild: Keine geht leer aus, und jedes Bild wird nur einmal geholt
        let l: Vec<_> = (0..24)
            .map(|i| {
                let d = d.clone();
                crate::thr::spawn(move || get_inner(&format!("https://seite.example/{}.png", i / 2), "seite.example", &d, Some(port)).map(|x| x.1))
            })
            .collect();
        for t in l {
            assert_eq!(t.join().unwrap(), Ok("image/png"));
        }
        assert_eq!(asked.load(std::sync::atomic::Ordering::SeqCst), 12);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn stoerung_wird_bald_wieder_versucht() {
        let d = tmpdir("stoerung");
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port(); // gleich wieder frei: Niemand antwortet
        let u = "https://stoerung.example/a.png";
        assert!(get_inner(u, "stoerung.example", &d, Some(port)).unwrap_err().starts_with(LINE));
        let wait = failed().lock().unwrap()[&key(u)] - Instant::now();
        assert!(wait <= LINE_TTL && wait > LINE_TTL / 2, "{wait:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn adressen() {
        assert_eq!(check_url("https://Thumbs.Odycdn.com/abc.jpg").unwrap(), "thumbs.odycdn.com");
        assert!(check_url("https://8.8.8.8/x.png").is_ok());
        for bad in [
            "http://example.com/a.png",
            "https://localhost/a.png",
            "https://127.0.0.1/a.png",
            "https://10.0.0.5/a.png",
            "https://192.168.1.1/a.png",
            "https://169.254.169.254/latest/meta-data",
            "https://100.64.0.1/a.png",
            "https://127.1/a.png",
            "https://2130706433/a.png",
            "https://[::1]/a.png",
            "https://user:pw@example.com/a.png",
            "https://example.com:8080/a.png",
            "https://nas.local/a.png",
            "https://a b/c.png",
            "file:///etc/passwd",
            "https://",
            "https://exa_mple.com/x",
        ] {
            assert!(check_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn oeffentliche_ips() {
        assert!(is_public(Ipv4Addr::new(8, 8, 8, 8)));
        assert!(is_public(Ipv4Addr::new(169, 58, 140, 122)));
        for ip in [[10, 1, 2, 3], [172, 16, 0, 1], [192, 168, 0, 1], [127, 0, 0, 1], [0, 0, 0, 0], [169, 254, 1, 1], [100, 100, 0, 1], [224, 0, 0, 1], [255, 255, 255, 255], [198, 18, 0, 1]] {
            assert!(!is_public(Ipv4Addr::from(ip)), "{ip:?}");
        }
    }

    #[test]
    fn bildformate() {
        assert_eq!(sniff(&png()), Some("image/png"));
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 0]), Some("image/jpeg"));
        assert_eq!(sniff(b"GIF89a....."), Some("image/gif"));
        assert_eq!(sniff(b"RIFF\x00\x00\x00\x00WEBPVP8 "), Some("image/webp"));
        assert_eq!(sniff(b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>"), None);
        assert_eq!(sniff(b"<html>"), None);
        assert_eq!(sniff(b""), None);
    }

    #[test]
    fn laden_cache_und_ablehnung() {
        let d = tmpdir("laden");
        let (port, h) = serve(vec![png(), b"<html>kein bild</html>".to_vec()]);
        let u1 = "https://x.test/a.png";
        let (b, t) = get_inner(u1, "x.test", &d, Some(port)).unwrap();
        assert_eq!(t, "image/png");
        assert_eq!(b, png());
        // zweiter Abruf kommt aus dem Cache (Server nimmt keine Verbindung mehr an für u1)
        let (b2, _) = get_inner(u1, "x.test", &d, Some(port)).unwrap();
        assert_eq!(b2, png());
        // HTML wird abgelehnt und nicht gespeichert
        let u2 = "https://x.test/b.png";
        let e = get_inner(u2, "x.test", &d, Some(port)).unwrap_err();
        assert!(e.contains("kein Bild"), "{e}");
        assert!(read_cached(&d, &key(u2)).is_none());
        h.join().unwrap();
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn zu_gross_und_fehler_merken() {
        let d = tmpdir("gross");
        let mut big = png();
        big.extend(vec![1u8; MAX_BYTES + 10]);
        let (port, h) = serve(vec![big]);
        let u = "https://x.test/big.png";
        let e = get_inner(u, "x.test", &d, Some(port)).unwrap_err();
        assert!(e.contains("zu groß") || e.contains("nicht ladbar"), "{e}");
        let _ = h.join();
        // zweiter Versuch sofort: wird nicht noch einmal geholt
        let e2 = get_inner(u, "x.test", &d, Some(port)).unwrap_err();
        assert!(e2.contains("kürzlich"), "{e2}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn aelteste_zuerst_entfernen() {
        let d = tmpdir("evict");
        std::fs::create_dir_all(&d).unwrap();
        for i in 0..5u8 {
            std::fs::write(d.join(format!("f{i}")), vec![i; 1000]).unwrap();
            std::thread::sleep(Duration::from_millis(30));
        }
        evict(&d, 2500);
        let mut left: Vec<String> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        left.sort();
        assert_eq!(left, vec!["f3", "f4"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Ein Server, der nacheinander rohe HTTP-Antworten liefert.
    fn serve_raw(responses: Vec<Vec<u8>>) -> (u16, std::thread::JoinHandle<()>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let h = crate::thr::spawn(move || {
            for r in responses {
                let (mut s, _) = l.accept().unwrap();
                let mut buf = [0u8; 2048];
                let _ = s.read(&mut buf);
                let _ = s.write_all(&r);
            }
        });
        (port, h)
    }

    fn redirect(loc: &str) -> Vec<u8> {
        format!("HTTP/1.1 302 Found\r\nLocation: {loc}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").into_bytes()
    }

    fn ok_png() -> Vec<u8> {
        let b = png();
        let mut v = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", b.len()).into_bytes();
        v.extend(b);
        v
    }

    #[test]
    fn weiterleitung_auf_demselben_host_wird_gefolgt() {
        let d = tmpdir("redir");
        let (port, h) = serve_raw(vec![redirect("/b/neu.png"), ok_png()]);
        let (b, t) = get_inner("https://spee.ch/b/alt.jpg", "spee.ch", &d, Some(port)).unwrap();
        h.join().unwrap();
        assert_eq!(t, "image/png");
        assert_eq!(b, png());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn weiterleitungsschleife_und_unerlaubte_ziele() {
        let d = tmpdir("loop");
        let (port, h) = serve_raw(vec![redirect("/a"), redirect("/b"), redirect("/c"), redirect("/d")]);
        let e = get_inner("https://spee.ch/x.jpg", "spee.ch", &d, Some(port)).unwrap_err();
        h.join().unwrap();
        assert_eq!(e, "zu viele Weiterleitungen");
        for (loc, why) in [("http://example.com/a.png", "Weiterleitung nicht erlaubt"), ("//evil.example/a.png", "Weiterleitung nicht erlaubt"), ("https://127.0.0.1/a.png", "Adresse nicht erlaubt")] {
            let (port, h) = serve_raw(vec![redirect(loc)]);
            let e = get_inner(&format!("https://spee.ch/{}.jpg", loc.len()), "spee.ch", &d, Some(port)).unwrap_err();
            h.join().unwrap();
            assert_eq!(e, why, "{loc}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn location_auswerten() {
        assert_eq!(next_url("a.example", "/p/q.png").unwrap(), "https://a.example/p/q.png");
        assert_eq!(next_url("a.example", "https://b.example/x").unwrap(), "https://b.example/x");
        assert!(next_url("a.example", "//b.example/x").is_err());
        assert!(next_url("a.example", "ftp://b.example/x").is_err());
        assert!(next_url("a.example", "").is_err());
    }
}
