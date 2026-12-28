//! Automatische Port-Freigabe beim Start (wie `use_upnp` im alten LBRY-Daemon), ohne zusätzliche Bibliotheken.
//!  - IPv4: UPnP-IGD (AddPortMapping), sonst NAT-PMP (RFC 6886).
//!  - IPv6: UPnP-IGDv2 `WANIPv6FirewallControl` (AddPinhole), nur für den eigenen Port.
//! Freigaben haben eine Ablaufzeit (1 Stunde) und werden alle 20 Minuten erneuert.
//! Ob der Node wirklich erreichbar ist, sagt die Rückruf-Probe der Brücke, nicht diese Meldung.
//! Sicherheit: Es wird nur mit dem Gerät gesprochen, das im lokalen Netz auf SSDP antwortet. Adressen aus der
//! Gerätebeschreibung werden nur als Pfad benutzt, der Host bleibt der des Routers.

use log::{info, warn};
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const LEASE: u32 = 3600;
const RENEW: Duration = Duration::from_secs(1200);

#[derive(Clone, Default)]
struct State {
    v4: String,       // aus | suche | kein_router | ok | unwirksam | abgelehnt
    v4_via: String,   // upnp | natpmp
    v4_msg: String,   // technische Einzelheit (Fehlercode), nicht übersetzt
    ext_ip: String,
    ext_kind: String, // oeffentlich | privat | cgnat | dslite | keine
    v6: String,       // aus | suche | kein_ipv6 | kein_router | kein_pinhole | ok | abgelehnt
    v6_msg: String,
    v6_addr: String,
    gateway: String,
    local_ip: String,
    port: u16,
    at: Option<Instant>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn upd(f: impl FnOnce(&mut State)) {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.get_or_insert_with(State::default);
    f(s);
    s.at = Some(Instant::now());
}

fn upd_if(on: bool, f: impl FnOnce(&mut State)) {
    if on {
        upd(f);
    }
}

/// Weitere Ports, die zusätzlich zum Blob-Port freigegeben werden (DHT, Hello-Port, Reflector, iroh-UDP).
static EXTRA: Mutex<Vec<(u16, &'static str)>> = Mutex::new(Vec::new());
static DIRTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Meldet einen weiteren Port an (`proto` = "TCP" oder "UDP"). Die Freigabe wird gleich versucht und alle 20 Minuten erneuert.
pub fn add_extra(port: u16, proto: &'static str) {
    if port == 0 {
        return;
    }
    let mut g = EXTRA.lock().unwrap_or_else(|e| e.into_inner());
    if !g.contains(&(port, proto)) {
        g.push((port, proto));
        DIRTY.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Internet-Adresse laut Router.
pub fn ext_ip() -> Option<Ipv4Addr> {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|s| classify(&s.ext_ip) == "oeffentlich").and_then(|s| s.ext_ip.parse().ok())
}

/// Gleich noch einmal beim Router anfragen, zum Beispiel weil die Windows-Firewall seine Antworten bis eben verworfen hat.
#[cfg(windows)]
pub fn again() {
    DIRTY.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn esc(s: &str) -> String {
    crate::stats::json_str(s)
}

/// Kurzfassung für die Fähigkeitsprüfung: (hat öffentliche lokale Adresse, Zustand IPv4, Art der Adresse). None = noch nicht geprüft.
pub fn facts() -> Option<(bool, String, String)> {
    let g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref().map(|s| (classify(&s.local_ip) == "oeffentlich", s.v4.clone(), s.ext_kind.clone()))
}

/// Zustand für die UI.
pub fn json() -> String {
    let g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    match g.as_ref() {
        None => "null".to_string(),
        Some(s) => format!(
            "{{\"local_public\":{},\"port\":{},\"v4\":{},\"via\":{},\"v4_msg\":{},\"ext_ip\":{},\"ext_kind\":{},\"v6\":{},\"v6_msg\":{},\"v6_addr\":{},\"gateway\":{},\"age\":{}}}",
            classify(&s.local_ip) == "oeffentlich",
            s.port, esc(&s.v4), esc(&s.v4_via), esc(&s.v4_msg), esc(&s.ext_ip), esc(&s.ext_kind), esc(&s.v6), esc(&s.v6_msg), esc(&s.v6_addr), esc(&s.gateway),
            s.at.map(|t| t.elapsed().as_secs() as i64).unwrap_or(-1)
        ),
    }
}

/// Beim Start aufrufen. Läuft im Hintergrund, blockiert nichts.
pub fn start(port: u16) {
    if crate::anon::on() {
        return;
    }
    let off = crate::limits::phone()
        || std::env::var("LBRY_PORTMAP").map(|v| v == "0").unwrap_or(false)
        || crate::settings::get("portmap").map(|v| v == "0").unwrap_or(false);
    if off {
        upd(|s| {
            s.port = port;
            s.v4 = "aus".into();
            s.v6 = "aus".into();
        });
        info!("portmap: aus (Einstellung)");
        return;
    }
    upd(|s| {
        s.port = port;
        s.v4 = "suche".into();
        s.v6 = "suche".into();
    });
    crate::thr::spawn(move || loop {
        let off = crate::settings::get("portmap").map(|v| v == "0").unwrap_or(false);
        if !off {
            run_once(port);
        } else {
            upd(|s| {
                s.v4 = "aus".into();
                s.v6 = "aus".into();
            });
        }
        // Eine neue Internet-Adresse heißt oft: Der Router hat neu gestartet und die Freigaben vergessen.
        let (t0, moves) = (Instant::now(), crate::dht::moves());
        while t0.elapsed() < RENEW && moves == crate::dht::moves() && !DIRTY.swap(false, std::sync::atomic::Ordering::Relaxed) {
            std::thread::sleep(Duration::from_secs(5));
        }
    });
}

// ───────────── kleine Helfer ─────────────

fn tag<'a>(s: &'a str, name: &str) -> Option<&'a str> {
    let o = format!("<{name}>");
    let c = format!("</{name}>");
    let a = s.find(&o)? + o.len();
    let b = s[a..].find(&c)?;
    Some(s[a..a + b].trim())
}

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn is_private4(ip: Ipv4Addr) -> bool {
    ip.is_private() || ip.is_loopback() || ip.is_link_local()
}

/// Einordnung der WAN-Adresse, die der Router meldet.
fn classify(ip: &str) -> &'static str {
    match ip.parse::<Ipv4Addr>() {
        Err(_) => "keine",
        Ok(a) => {
            let o = a.octets();
            if a.is_unspecified() {
                "keine"
            } else if o[0] == 192 && o[1] == 0 && o[2] == 0 {
                "dslite" // 192.0.0.0/24 (B4-Adresse bei DS-Lite)
            } else if o[0] == 100 && (o[1] & 0xc0) == 64 {
                "cgnat" // 100.64.0.0/10
            } else if a.is_private() || a.is_loopback() || a.is_link_local() {
                "privat"
            } else {
                "oeffentlich"
            }
        }
    }
}

/// `http://host:port/pfad` zerlegen. Nur http.
fn split_url(u: &str) -> Option<(String, String)> {
    let r = u.strip_prefix("http://")?;
    let (hp, path) = match r.find('/') {
        Some(i) => (&r[..i], &r[i..]),
        None => (r, "/"),
    };
    if hp.is_empty() {
        return None;
    }
    let hp = if hp.contains(':') { hp.to_string() } else { format!("{hp}:80") };
    Some((hp, path.to_string()))
}

fn dechunk(b: &str) -> String {
    let mut out = String::new();
    let mut rest = b;
    loop {
        let Some(i) = rest.find("\r\n") else { break };
        let n = usize::from_str_radix(rest[..i].trim().split(';').next().unwrap_or("0"), 16).unwrap_or(0);
        if n == 0 || rest.len() < i + 2 + n {
            break;
        }
        out.push_str(&rest[i + 2..i + 2 + n]);
        rest = rest[i + 2 + n..].trim_start_matches("\r\n");
    }
    out
}

fn http(hp: &str, req: &str) -> Result<(u16, String), String> {
    crate::anon::guard("Portfreigabe")?;
    let addr = hp.to_socket_addrs().map_err(|e| e.to_string())?.next().ok_or("keine Adresse")?;
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(3)).map_err(|e| e.to_string())?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(4)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(4)));
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    let _ = (&mut s).take(262_144).read_to_end(&mut buf);
    if buf.is_empty() {
        return Err("keine Antwort".into());
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let code = head.split_whitespace().nth(1).and_then(|c| c.parse::<u16>().ok()).ok_or("keine HTTP-Antwort")?;
    let body = if head.to_ascii_lowercase().contains("transfer-encoding: chunked") { dechunk(body) } else { body.to_string() };
    Ok((code, body))
}

// ───────────── UPnP ─────────────

/// SSDP-Suche nach dem Router (IPv4, Multicast). Gibt die Adresse der Gerätebeschreibung zurück.
fn discover() -> Option<String> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    let _ = s.set_read_timeout(Some(Duration::from_millis(700)));
    // Multicast und zusätzlich direkt an die Gateway-Kandidaten: Die Windows-Firewall verwirft Antworten auf
    // Multicast-Suchen oft (Netzwerkprofil "Öffentlich"); eine Antwort auf eine direkte Anfrage lässt sie durch.
    let mut ziele = vec!["239.255.255.250:1900".to_string()];
    for g in gateway_candidates() {
        ziele.push(format!("{g}:1900"));
    }
    for st in ["urn:schemas-upnp-org:device:InternetGatewayDevice:2", "urn:schemas-upnp-org:device:InternetGatewayDevice:1"] {
        for z in &ziele {
            let m = format!("M-SEARCH * HTTP/1.1\r\nHOST: {z}\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: {st}\r\n\r\n");
            let _ = s.send_to(m.as_bytes(), z.as_str());
        }
    }
    let end = Instant::now() + Duration::from_secs(4);
    let mut buf = [0u8; 2048];
    while Instant::now() < end {
        let Ok((n, from)) = s.recv_from(&mut buf) else { continue };
        let t = String::from_utf8_lossy(&buf[..n]).to_string();
        for l in t.lines() {
            if l.len() > 9 && l[..9].eq_ignore_ascii_case("location:") {
                let loc = l[9..].trim().to_string();
                // nur ein Gerät im lokalen Netz, und die Adresse muss zum Absender passen
                if let (Some((hp, _)), IpAddr::V4(f)) = (split_url(&loc), from.ip()) {
                    let host = hp.rsplit_once(':').map(|x| x.0).unwrap_or(&hp).to_string();
                    if is_private4(f) && host == f.to_string() {
                        return Some(loc);
                    }
                }
            }
        }
    }
    None
}

struct Gw {
    hp: String,
    ip: String,
    svcs: Vec<(String, String)>, // (serviceType, controlURL-Pfad)
}

fn fetch_gw(loc: &str) -> Result<Gw, String> {
    let (hp, path) = split_url(loc).ok_or("Adresse unbrauchbar")?;
    let req = format!("GET {path} HTTP/1.1\r\nHost: {hp}\r\nConnection: close\r\n\r\n");
    let (code, body) = http(&hp, &req)?;
    if code != 200 {
        return Err(format!("Beschreibung: HTTP {code}"));
    }
    let dir = path.rsplit_once('/').map(|x| format!("{}/", x.0)).unwrap_or_else(|| "/".into());
    let mut svcs = Vec::new();
    for ch in body.split("<service>").skip(1) {
        let ch = ch.split("</service>").next().unwrap_or("");
        if let (Some(t), Some(c)) = (tag(ch, "serviceType"), tag(ch, "controlURL")) {
            // nur den Pfad nehmen, Host bleibt der Router
            let p = if let Some(r) = c.strip_prefix("http://") {
                r.find('/').map(|i| r[i..].to_string()).unwrap_or_else(|| "/".into())
            } else if c.starts_with('/') {
                c.to_string()
            } else {
                format!("{dir}{c}")
            };
            svcs.push((t.to_string(), p));
        }
    }
    let ip = hp.rsplit_once(':').map(|x| x.0.to_string()).unwrap_or_else(|| hp.clone());
    Ok(Gw { hp, ip, svcs })
}

/// SOAP-Aufruf. Fehler als "Code Text".
fn soap(g: &Gw, path: &str, svc: &str, action: &str, args: &[(&str, String)]) -> Result<String, String> {
    let mut a = String::new();
    for (k, v) in args {
        a.push_str(&format!("<{k}>{}</{k}>", xml_esc(v)));
    }
    let body = format!(
        "<?xml version=\"1.0\"?><s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\"><s:Body><u:{action} xmlns:u=\"{svc}\">{a}</u:{action}></s:Body></s:Envelope>"
    );
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: {}\r\nContent-Type: text/xml; charset=\"utf-8\"\r\nSOAPAction: \"{svc}#{action}\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        g.hp,
        body.len()
    );
    let (code, resp) = http(&g.hp, &req)?;
    if code == 200 {
        Ok(resp)
    } else {
        let c = tag(&resp, "errorCode").unwrap_or("");
        let d = tag(&resp, "errorDescription").unwrap_or("");
        Err(if c.is_empty() { format!("HTTP {code}") } else { format!("{c} {d}") })
    }
}

fn local_v4_towards(gw_ip: &str) -> Option<String> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect(format!("{gw_ip}:1900")).ok()?;
    match s.local_addr().ok()?.ip() {
        IpAddr::V4(a) if !a.is_unspecified() => Some(a.to_string()),
        _ => None,
    }
}

fn local_v6() -> Option<String> {
    if let Ok(v) = std::env::var("LBRY_PORTMAP_V6ADDR") {
        return Some(v);
    }
    let s = UdpSocket::bind("[::]:0").ok()?;
    s.connect("[2001:4860:4860::8888]:80").ok()?;
    match s.local_addr().ok()?.ip() {
        IpAddr::V6(a) => {
            let o = a.octets();
            // nur globale Adressen (2000::/3)
            if (o[0] & 0xe0) == 0x20 {
                Some(a.to_string())
            } else {
                None
            }
        }
        _ => None,
    }
}

fn upnp_v4(g: &Gw, port: u16, proto: &str, primary: bool) {
    let Some((svc, path)) = g.svcs.iter().find(|(t, _)| t.contains("WANIPConnection") || t.contains("WANPPPConnection")).cloned() else {
        upd_if(primary, |s| {
            s.v4 = "kein_router".into();
            s.v4_msg = "kein WANIPConnection-Dienst".into();
        });
        return;
    };
    let ext = soap(g, &path, &svc, "GetExternalIPAddress", &[]).ok().and_then(|r| tag(&r, "NewExternalIPAddress").map(|x| x.to_string())).unwrap_or_default();
    let kind = classify(&ext);
    let Some(local) = local_v4_towards(&g.ip) else {
        upd_if(primary, |s| {
            s.v4 = "abgelehnt".into();
            s.v4_msg = "eigene Adresse unbekannt".into();
        });
        return;
    };
    let add = |lease: u32| {
        soap(
            g,
            &path,
            &svc,
            "AddPortMapping",
            &[
                ("NewRemoteHost", String::new()),
                ("NewExternalPort", port.to_string()),
                ("NewProtocol", proto.to_string()),
                ("NewInternalPort", port.to_string()),
                ("NewInternalClient", local.clone()),
                ("NewEnabled", "1".into()),
                ("NewPortMappingDescription", "LBRY Oxide".into()),
                ("NewLeaseDuration", lease.to_string()),
            ],
        )
    };
    let mut r = add(LEASE);
    let first_err = r.as_ref().err().cloned();
    if let Some(e) = first_err {
        if e.starts_with("725") || e.starts_with("402") {
            r = add(0); // Router kann nur dauerhafte Freigaben
        } else if e.starts_with("718") {
            let _ = soap(g, &path, &svc, "DeletePortMapping", &[("NewRemoteHost", String::new()), ("NewExternalPort", port.to_string()), ("NewProtocol", proto.to_string())]);
            r = add(LEASE);
        }
    }
    match r {
        Ok(_) => {
            info!("portmap: UPnP-Freigabe {proto} {port} -> {local}, Router-WAN {ext} ({kind})");
            upd_if(primary, |s| {
                s.v4 = if kind == "oeffentlich" { "ok".into() } else { "unwirksam".into() };
                s.v4_via = "upnp".into();
                s.v4_msg.clear();
                s.ext_ip = ext.clone();
                s.ext_kind = kind.into();
            });
        }
        Err(e) => {
            warn!("portmap: UPnP {proto} {port} abgelehnt: {e}");
            upd_if(primary, |s| {
                s.v4 = "abgelehnt".into();
                s.v4_via = "upnp".into();
                s.v4_msg = e;
                s.ext_ip = ext.clone();
                s.ext_kind = kind.into();
            });
        }
    }
}

fn upnp_v6(g: &Gw, port: u16, proto: &str, primary: bool) {
    let Some((svc, path)) = g.svcs.iter().find(|(t, _)| t.contains("WANIPv6FirewallControl")).cloned() else {
        upd_if(primary, |s| {
            s.v6 = "kein_pinhole".into();
            s.v6_msg = "Router bietet keinen IPv6-Firewall-Dienst an".into();
        });
        return;
    };
    let Some(addr) = local_v6() else {
        upd_if(primary, |s| {
            s.v6 = "kein_ipv6".into();
            s.v6_msg.clear();
        });
        return;
    };
    upd_if(primary, |s| s.v6_addr = addr.clone());
    if let Ok(r) = soap(g, &path, &svc, "GetFirewallStatus", &[]) {
        if tag(&r, "InboundPinholeAllowed").map(|v| v == "0").unwrap_or(false) {
            upd_if(primary, |s| {
                s.v6 = "abgelehnt".into();
                s.v6_msg = "InboundPinholeAllowed=0".into();
            });
            return;
        }
    }
    let add = |client: &str| {
        soap(
            g,
            &path,
            &svc,
            "AddPinhole",
            &[
                ("RemoteHost", String::new()),
                ("RemotePort", "0".into()),
                ("InternalClient", client.to_string()),
                ("InternalPort", port.to_string()),
                ("Protocol", (if proto == "UDP" { "17" } else { "6" }).into()),
                ("LeaseTime", LEASE.to_string()),
            ],
        )
    };
    let r = add(&addr).or_else(|e| if e.starts_with("7") || e.starts_with("402") { add("") } else { Err(e) });
    match r {
        Ok(resp) => {
            info!("portmap: IPv6-Pinhole {proto} {port} für {addr} ({})", tag(&resp, "UniqueID").unwrap_or("?"));
            upd_if(primary, |s| {
                s.v6 = "ok".into();
                s.v6_msg.clear();
            });
        }
        Err(e) => {
            warn!("portmap: IPv6-Pinhole abgelehnt: {e}");
            upd_if(primary, |s| {
                s.v6 = "abgelehnt".into();
                s.v6_msg = e;
            });
        }
    }
}

// ───────────── NAT-PMP ─────────────

fn default_gateway() -> Option<String> {
    #[cfg(windows)]
    {
        let o = crate::prog::command("route").args(["print", "-4", "0.0.0.0"]).output().ok()?;
        let t = String::from_utf8_lossy(&o.stdout).to_string();
        for l in t.lines() {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() >= 3 && f[0] == "0.0.0.0" && f[1] == "0.0.0.0" && f[2].parse::<Ipv4Addr>().is_ok() {
                return Some(f[2].to_string());
            }
        }
        None
    }
    #[cfg(target_os = "macos")]
    {
        let o = crate::prog::command("route").args(["-n", "get", "default"]).output().ok()?;
        gateway_from_route(&String::from_utf8_lossy(&o.stdout))
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let t = std::fs::read_to_string("/proc/net/route").ok()?;
        for l in t.lines().skip(1) {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() > 2 && f[1] == "00000000" {
                let v = u32::from_str_radix(f[2], 16).ok()?;
                let b = v.to_le_bytes();
                return Some(Ipv4Addr::new(b[0], b[1], b[2], b[3]).to_string());
            }
        }
        None
    }
}

/// macOS: Zeile „gateway: 192.168.1.1“ aus `route -n get default`.
#[cfg(any(test, target_os = "macos"))]
fn gateway_from_route(t: &str) -> Option<String> {
    t.lines().find_map(|l| l.trim().strip_prefix("gateway:")).map(str::trim).filter(|g| g.parse::<Ipv4Addr>().is_ok()).map(str::to_string)
}

/// Eigene IPv4-Adresse auf dem Weg ins Internet (es wird nichts gesendet).
pub fn local_v4() -> Option<Ipv4Addr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("8.8.8.8:80").ok()?;
    match s.local_addr().ok()? {
        SocketAddr::V4(a) if !a.ip().is_unspecified() => Some(*a.ip()),
        _ => None,
    }
}

/// Mögliche Router-Adressen: Standard-Gateway und die ".1" des eigenen Netzes.
fn gateway_candidates() -> Vec<String> {
    let mut v = Vec::new();
    if let Some(g) = default_gateway() {
        v.push(g);
    }
    if let Some(ip) = local_v4() {
        let o = ip.octets();
        if is_private4(ip) && !ip.is_loopback() {
            let g = Ipv4Addr::new(o[0], o[1], o[2], 1).to_string();
            if !v.contains(&g) {
                v.push(g);
            }
        }
    }
    v
}

fn natpmp_call(gw: &str, req: &[u8]) -> Option<Vec<u8>> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect(format!("{gw}:5351")).ok()?;
    let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
    let mut buf = [0u8; 32];
    for _ in 0..3 {
        if s.send(req).is_err() {
            return None;
        }
        if let Ok(n) = s.recv(&mut buf) {
            return Some(buf[..n].to_vec());
        }
    }
    None
}

fn natpmp(gw: &str, port: u16, proto: &str, primary: bool) -> bool {
    let op: u8 = if proto == "UDP" { 1 } else { 2 };
    let Some(r) = natpmp_call(gw, &[0, 0]) else { return false };
    if r.len() < 12 || r[1] != 128 || r[2] != 0 || r[3] != 0 {
        return false;
    }
    let ext = Ipv4Addr::new(r[8], r[9], r[10], r[11]).to_string();
    let mut q = vec![0u8, op, 0, 0];
    q.extend_from_slice(&port.to_be_bytes());
    q.extend_from_slice(&port.to_be_bytes());
    q.extend_from_slice(&LEASE.to_be_bytes());
    let Some(m) = natpmp_call(gw, &q) else { return false };
    if m.len() < 16 || m[1] != 128 + op {
        return false;
    }
    let code = u16::from_be_bytes([m[2], m[3]]);
    let kind = classify(&ext);
    if code != 0 {
        upd_if(primary, |s| {
            s.v4 = "abgelehnt".into();
            s.v4_via = "natpmp".into();
            s.v4_msg = format!("NAT-PMP Ergebnis {code}");
        });
        return true;
    }
    info!("portmap: NAT-PMP-Freigabe {proto} {port}, Router-WAN {ext} ({kind})");
    upd_if(primary, |s| {
        s.v4 = if kind == "oeffentlich" { "ok".into() } else { "unwirksam".into() };
        s.v4_via = "natpmp".into();
        s.v4_msg.clear();
        s.ext_ip = ext;
        s.ext_kind = kind.into();
    });
    true
}

// ───────────── Ablauf ─────────────

/// `lbry-oxide --portmap-test [Port]`: einmal alles versuchen und lesbar ausgeben. Ändert nur die Freigabe des Ports im Router.
pub fn test(port: u16) {
    println!("Suche Router (UPnP, NAT-PMP) und versuche Port {port} freizugeben ...");
    upd(|s| s.port = port);
    run_once(port);
    let g = STATE.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default();
    println!("Router (Gateway):  {}", if g.gateway.is_empty() { "nicht gefunden" } else { &g.gateway });
    println!("IPv4:  {} ({}) {}", g.v4, g.v4_via, g.v4_msg);
    println!("  WAN-Adresse laut Router: {} ({})", g.ext_ip, g.ext_kind);
    println!("IPv6:  {} {}", g.v6, g.v6_msg);
    println!("  eigene IPv6-Adresse: {}", g.v6_addr);
    println!("ERGEBNIS: {}", json());
}

fn run_once(port: u16) {
    DIRTY.store(false, std::sync::atomic::Ordering::Relaxed);
    if let Some(ip) = local_v4() {
        upd(|s| s.local_ip = ip.to_string());
    }
    let loc = std::env::var("LBRY_PORTMAP_LOCATION").ok().or_else(discover);
    let mut gw_ip = default_gateway();
    let mut gw: Option<Gw> = None;
    match loc {
        Some(l) => match fetch_gw(&l) {
            Ok(g) => {
                gw_ip = Some(g.ip.clone());
                upd(|s| s.gateway = g.ip.clone());
                upnp_v4(&g, port, "TCP", true);
                upnp_v6(&g, port, "TCP", true);
                gw = Some(g);
            }
            Err(e) => {
                warn!("portmap: Router-Beschreibung: {e}");
                upd(|s| {
                    s.v4 = "kein_router".into();
                    s.v4_msg = e.clone();
                    s.v6 = "kein_router".into();
                    s.v6_msg = e;
                });
            }
        },
        None => {
            upd(|s| {
                s.v4 = "kein_router".into();
                s.v4_msg = format!("keine Antwort auf die Suche (Router-Kandidaten: {})", gateway_candidates().join(", "));
                s.v6 = "kein_router".into();
                s.v6_msg.clear();
            });
        }
    }
    // Kein UPnP-Erfolg für IPv4: NAT-PMP versuchen
    let v4 = STATE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|s| s.v4.clone()).unwrap_or_default();
    let mut pmp = false;
    if v4 == "kein_router" || v4 == "abgelehnt" {
        if let Some(gwi) = gw_ip.clone() {
            if natpmp(&gwi, port, "TCP", true) {
                pmp = true;
                upd(|s| {
                    if s.gateway.is_empty() {
                        s.gateway = gwi.clone();
                    }
                });
            }
        }
    }
    // Weitere Ports (DHT, Hello, Reflector, iroh-UDP): gleicher Weg wie beim Blob-Port, Ergebnis nur im Log.
    let extras: Vec<(u16, &'static str)> = EXTRA.lock().unwrap_or_else(|e| e.into_inner()).clone();
    for (p, proto) in extras {
        if p == port && proto == "TCP" {
            continue;
        }
        if let Some(g) = &gw {
            upnp_v4(g, p, proto, false);
            upnp_v6(g, p, proto, false);
        }
        if pmp || gw.is_none() {
            if let Some(gwi) = &gw_ip {
                natpmp(gwi, p, proto, false);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn klassen() {
        assert_eq!(classify("8.8.8.8"), "oeffentlich");
        assert_eq!(classify("192.168.0.1"), "privat");
        assert_eq!(classify("100.64.1.2"), "cgnat");
        assert_eq!(classify("100.128.0.1"), "oeffentlich");
        assert_eq!(classify("192.0.0.2"), "dslite");
        assert_eq!(classify("0.0.0.0"), "keine");
        assert_eq!(classify(""), "keine");
    }

    #[test]
    fn url_und_tag() {
        assert_eq!(split_url("http://192.168.0.1:5000/rootDesc.xml"), Some(("192.168.0.1:5000".into(), "/rootDesc.xml".into())));
        assert_eq!(split_url("http://192.168.0.1"), Some(("192.168.0.1:80".into(), "/".into())));
        assert_eq!(split_url("https://x/"), None);
        assert_eq!(tag("<a> x </a>", "a"), Some("x"));
        assert_eq!(dechunk("5\r\nhello\r\n4\r\n abc\r\n0\r\n\r\n"), "hello abc");
    }
}
