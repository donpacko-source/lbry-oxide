//! Kleiner HTTP/1.1-Client ohne externes Programm (statt `curl`).
//!
//! * http und https (TLS über rustls mit den eingebauten Wurzelzertifikaten, Feature `native-http`).
//! * Keine Weiterleitungen von allein: der Aufrufer sieht Status und `Location` und entscheidet selbst.
//! * Feste Zieladressen (`pin`): dann wird nicht aufgelöst, der Aufrufer hat die Adresse schon geprüft (Schutz vor
//!   Umlenkung auf interne Adressen). Der Name im Zertifikat und im `Host`-Kopf bleibt der aus der Adresse.
//! * Harte Grenzen: Antwortgröße, Gesamtzeit, Kopfgröße. Kein gzip (`Accept-Encoding: identity`).
//! * Gesetzter Proxy (`LBRY_HTTP_PROXY`): Rückfall auf das Programm `curl`, wenn vorhanden.
//!
//! Die Antwort läuft in eine Funktion (`sink`), damit auch große Dateien und Messungen ohne Zwischenspeicher gehen.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const MAX_HEAD: usize = 32 * 1024;
const USER_AGENT: &str = "Mozilla/5.0 (compatible; blobex)";

pub struct Url {
    pub https: bool,
    pub host: String,
    pub port: u16,
    pub path: String,
}

pub fn parse_url(u: &str) -> Result<Url, String> {
    if u.bytes().any(|b| b <= 0x20 || b == 0x7f) {
        return Err("ungültige Adresse".into());
    }
    let (https, rest) = if let Some(r) = u.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = u.strip_prefix("http://") {
        (false, r)
    } else {
        return Err("nur http und https".into());
    };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (auth, tail) = rest.split_at(end);
    if auth.contains('@') {
        return Err("keine Zugangsdaten in der Adresse".into());
    }
    let default = if https { 443 } else { 80 };
    let (host, port) = if let Some(r) = auth.strip_prefix('[') {
        let e = r.find(']').ok_or("ungültige Adresse")?;
        let after = &r[e + 1..];
        let port = match after.strip_prefix(':') {
            Some(p) => p.parse::<u16>().map_err(|_| "ungültiger Port")?,
            None if after.is_empty() => default,
            None => return Err("ungültige Adresse".into()),
        };
        (r[..e].to_string(), port)
    } else {
        match auth.rsplit_once(':') {
            Some((h, p)) => (h.to_string(), p.parse::<u16>().map_err(|_| "ungültiger Port")?),
            None => (auth.to_string(), default),
        }
    };
    if host.is_empty() || host.contains(['/', '\\', '?', '#', '@']) {
        return Err("ungültige Adresse".into());
    }
    let tail = tail.split('#').next().unwrap_or("");
    let path = if tail.is_empty() {
        "/".to_string()
    } else if tail.starts_with('?') {
        format!("/{tail}")
    } else {
        tail.to_string()
    };
    Ok(Url { https, host, port, path })
}

pub struct Request<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub headers: Vec<(&'a str, String)>,
    /// Kleiner Inhalt (z. B. JSON). Für große Uploads `send_stream` mit `upload` nutzen.
    pub body: Vec<u8>,
    /// Größte erlaubte Antwort in Bytes; darüber Fehler "Antwort zu groß".
    pub max_body: u64,
    /// Gesamtzeit für Verbinden, Senden und Empfangen.
    pub timeout: Duration,
    /// Feste Zieladressen statt Namensauflösung.
    pub pin: Option<Vec<SocketAddr>>,
    /// Klartext-http erlauben (nur für lokale Tests und ausdrücklich erlaubte Ziele).
    pub allow_http: bool,
}

impl<'a> Request<'a> {
    pub fn get(url: &'a str) -> Self {
        Request { method: "GET", url, headers: Vec::new(), body: Vec::new(), max_body: 1_000_000, timeout: Duration::from_secs(15), pin: None, allow_http: false }
    }
}

#[derive(Debug)]
pub struct Head {
    pub status: u16,
    pub headers: Vec<(String, String)>,
}

impl Head {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
}

#[derive(Debug)]
pub struct Response {
    pub head: Head,
    pub body: Vec<u8>,
}

/// Gültiger Proxy aus `LBRY_HTTP_PROXY` (nur bekannte Schemata, keine Steuerzeichen).
pub fn proxy() -> Option<String> {
    // Im Anonym-Modus gibt es nur den eigenen SOCKS5-Weg (siehe `send_stream`), nie einen fremden Proxy aus der Umgebung.
    if crate::anon::on() {
        return None;
    }
    let p = std::env::var("LBRY_HTTP_PROXY").ok()?.trim().to_string();
    let ok = ["socks5h://", "socks5://", "http://", "https://"].iter().any(|s| p.starts_with(s))
        && !p.chars().any(|c| c.is_whitespace() || c.is_control() || "\"'\\".contains(c));
    ok.then_some(p)
}

/// Holt die ganze Antwort in den Speicher.
pub fn send(req: &Request) -> Result<Response, String> {
    let mut body = Vec::new();
    let max = req.max_body;
    let head = send_stream(req, None, &mut |b: &[u8]| {
        if (body.len() + b.len()) as u64 > max {
            return Err("Antwort zu groß".to_string());
        }
        body.extend_from_slice(b);
        Ok(true)
    })?;
    Ok(Response { head, body })
}

/// Wie `send`, aber die Antwort läuft stückweise in `sink` (Rückgabe `Ok(false)` beendet früh, ohne Fehler).
/// `upload`: (Länge, Schreibfunktion) für große Inhalte; ersetzt `req.body`.
pub fn send_stream(
    req: &Request,
    upload: Option<(u64, &mut dyn FnMut(&mut dyn Write) -> std::io::Result<()>)>,
    sink: &mut dyn FnMut(&[u8]) -> Result<bool, String>,
) -> Result<Head, String> {
    if proxy().is_some() {
        return via_curl(req, upload, sink);
    }
    let url = parse_url(req.url)?;
    if !url.https && !req.allow_http {
        return Err("nur https erlaubt".into());
    }
    for (k, v) in &req.headers {
        if k.bytes().any(|b| b <= 0x20 || b == b':' || b >= 0x7f) || v.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0) {
            return Err("ungültiger Kopf".into());
        }
    }
    let t0 = Instant::now();
    let left = |what: &str| -> Result<Duration, String> {
        req.timeout.checked_sub(t0.elapsed()).filter(|d| !d.is_zero()).ok_or_else(|| format!("Zeitlimit ({what})"))
    };
    // Verbinden
    let anon = crate::anon::on();
    let addrs: Vec<SocketAddr> = if anon {
        Vec::new() // Anonym-Modus: kein lokales DNS, der Proxy löst den Namen auf
    } else {
        match &req.pin {
            Some(a) => a.clone(),
            None => (url.host.as_str(), url.port).to_socket_addrs().map_err(|_| "Name nicht auflösbar".to_string())?.collect(),
        }
    };
    let mut tcp = None;
    let mut last = String::from("keine Adresse");
    if anon {
        match crate::anon::connect(&url.host, url.port, left("verbinden")?.min(Duration::from_secs(30))) {
            Ok(s) => tcp = Some(s),
            Err(e) => last = e,
        }
    }
    for a in addrs.iter().take(4) {
        let d = left("verbinden")?.min(Duration::from_secs(10));
        match TcpStream::connect_timeout(a, d) {
            Ok(s) => {
                tcp = Some(s);
                break;
            }
            Err(e) => last = e.to_string(),
        }
    }
    let tcp = tcp.ok_or_else(|| format!("Server nicht erreichbar: {last}"))?;
    let _ = tcp.set_nodelay(true);
    let mut conn = Conn::open(tcp, &url, left("TLS")?)?;

    // Anfrage
    let hostport = if (url.https && url.port == 443) || (!url.https && url.port == 80) {
        if url.host.contains(':') { format!("[{}]", url.host) } else { url.host.clone() }
    } else if url.host.contains(':') {
        format!("[{}]:{}", url.host, url.port)
    } else {
        format!("{}:{}", url.host, url.port)
    };
    let mut head = format!("{} {} HTTP/1.1\r\nHost: {hostport}\r\nConnection: close\r\nAccept-Encoding: identity\r\n", req.method, url.path);
    if !req.headers.iter().any(|(k, _)| k.eq_ignore_ascii_case("user-agent")) {
        head.push_str(&format!("User-Agent: {USER_AGENT}\r\n"));
    }
    for (k, v) in &req.headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    let has_body = upload.is_some() || !req.body.is_empty() || req.method == "POST" || req.method == "PUT";
    let blen = match &upload {
        Some((n, _)) => *n,
        None => req.body.len() as u64,
    };
    if has_body {
        head.push_str(&format!("Content-Length: {blen}\r\n"));
    }
    head.push_str("\r\n");
    conn.limit(left("senden")?.min(Duration::from_secs(30)));
    conn.write_all(head.as_bytes()).map_err(|e| format!("Senden: {e}"))?;
    match upload {
        Some((_, w)) => {
            let r = w(&mut conn);
            if let Err(e) = r {
                return Err(format!("Senden: {e}"));
            }
        }
        None if !req.body.is_empty() => conn.write_all(&req.body).map_err(|e| format!("Senden: {e}"))?,
        None => {}
    }
    conn.flush().map_err(|e| format!("Senden: {e}"))?;

    // Antwort: Kopf
    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    let mut chunk = [0u8; 8192];
    let end = loop {
        if let Some(p) = find(&buf, b"\r\n\r\n") {
            break p;
        }
        if buf.len() > MAX_HEAD {
            return Err("Antwortkopf zu groß".into());
        }
        conn.limit(left("Antwort")?.min(Duration::from_secs(30)));
        let n = conn.read(&mut chunk).map_err(|e| format!("Empfangen: {e}"))?;
        if n == 0 {
            return Err("Verbindung ohne Antwort beendet".into());
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    let h = parse_head(&buf[..end])?;
    let rest = buf[end + 4..].to_vec();

    // Antwort: Inhalt
    let no_body = req.method == "HEAD" || h.status == 204 || h.status == 304 || (100..200).contains(&h.status);
    let chunked = h.header("transfer-encoding").map(|v| v.to_ascii_lowercase().contains("chunked")).unwrap_or(false);
    let clen: Option<u64> = h.header("content-length").and_then(|v| v.trim().parse().ok());
    if no_body {
        return Ok(h);
    }
    let mut rd = BufReader::new(std::io::Cursor::new(rest).chain(Timed { conn: &mut conn, t0, total: req.timeout }));
    let mut total: u64 = 0;
    let mut cont = true;
    if chunked {
        loop {
            let mut line = String::new();
            let n = (&mut rd).take(200).read_line(&mut line).map_err(|e| format!("Empfangen: {e}"))?;
            if n == 0 {
                return Err("Antwort abgebrochen".into());
            }
            let size_txt = line.trim().split(';').next().unwrap_or("");
            let size = u64::from_str_radix(size_txt, 16).map_err(|_| "ungültige Blockgröße".to_string())?;
            if size == 0 {
                break;
            }
            let mut left_n = size;
            while left_n > 0 {
                let want = left_n.min(chunk.len() as u64) as usize;
                let n = rd.read(&mut chunk[..want]).map_err(|e| format!("Empfangen: {e}"))?;
                if n == 0 {
                    return Err("Antwort abgebrochen".into());
                }
                left_n -= n as u64;
                total += n as u64;
                if !sink(&chunk[..n])? {
                    cont = false;
                    break;
                }
            }
            if !cont {
                break;
            }
            let mut crlf = String::new();
            let _ = (&mut rd).take(10).read_line(&mut crlf);
        }
    } else {
        let mut remaining = clen;
        loop {
            let want = match remaining {
                Some(0) => break,
                Some(r) => r.min(chunk.len() as u64) as usize,
                None => chunk.len(),
            };
            let n = rd.read(&mut chunk[..want]).map_err(|e| format!("Empfangen: {e}"))?;
            if n == 0 {
                if remaining.is_some() {
                    return Err("Antwort abgebrochen".into());
                }
                break;
            }
            if let Some(r) = remaining.as_mut() {
                *r -= n as u64;
            }
            total += n as u64;
            if !sink(&chunk[..n])? {
                break;
            }
        }
    }
    let _ = total;
    Ok(h)
}

/// Gleich wie `send`, aber folgt bis zu `max_redirs` Weiterleitungen (nur https oder, wenn erlaubt, http).
/// `check` prüft jedes neue Ziel (zum Beispiel auf interne Adressen) und liefert feste Adressen oder `None`.
pub fn send_follow(
    req: &Request,
    max_redirs: usize,
    check: &mut dyn FnMut(&str) -> Result<Option<Vec<SocketAddr>>, String>,
) -> Result<Response, String> {
    let mut url = req.url.to_string();
    let mut pin = req.pin.clone();
    for _ in 0..=max_redirs {
        let r = Request {
            method: req.method,
            url: &url,
            headers: req.headers.clone(),
            body: req.body.clone(),
            max_body: req.max_body,
            timeout: req.timeout,
            pin: pin.clone(),
            allow_http: req.allow_http,
        };
        let resp = send(&r)?;
        if (300..400).contains(&resp.head.status) {
            let loc = resp.head.header("location").ok_or("Weiterleitung ohne Ziel")?.trim().to_string();
            let next = resolve_location(&url, &loc)?;
            pin = check(&next)?;
            url = next;
            continue;
        }
        return Ok(resp);
    }
    Err("zu viele Weiterleitungen".into())
}

/// Absolute Adresse aus einem `Location`-Kopf: absolute http(s)-Adressen oder Pfade auf demselben Host.
pub fn resolve_location(cur: &str, loc: &str) -> Result<String, String> {
    if loc.starts_with("https://") || loc.starts_with("http://") {
        return Ok(loc.to_string());
    }
    let u = parse_url(cur)?;
    let origin = format!("{}://{}", if u.https { "https" } else { "http" }, {
        let hp = if u.host.contains(':') { format!("[{}]", u.host) } else { u.host.clone() };
        if (u.https && u.port == 443) || (!u.https && u.port == 80) { hp } else { format!("{hp}:{}", u.port) }
    });
    if loc.starts_with('/') && !loc.starts_with("//") {
        Ok(format!("{origin}{loc}"))
    } else {
        Err("Weiterleitung nicht erlaubt".into())
    }
}

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    h.windows(n.len()).position(|w| w == n)
}

pub fn parse_head(raw: &[u8]) -> Result<Head, String> {
    let text = String::from_utf8_lossy(raw);
    let mut lines = text.split("\r\n");
    let first = lines.next().ok_or("leere Antwort")?;
    let mut it = first.split_whitespace();
    let ver = it.next().unwrap_or("");
    if !ver.starts_with("HTTP/1.") {
        return Err("keine HTTP-Antwort".into());
    }
    let status: u16 = it.next().and_then(|s| s.parse().ok()).ok_or("ungültiger Status")?;
    let mut headers = Vec::new();
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    Ok(Head { status, headers })
}

/// Lesen mit Gesamtzeit: setzt vor jedem Lesen die Zeitgrenze des Sockets neu.
struct Timed<'a> {
    conn: &'a mut Conn,
    t0: Instant,
    total: Duration,
}

impl Read for Timed<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let left = self.total.checked_sub(self.t0.elapsed()).filter(|d| !d.is_zero());
        let Some(left) = left else {
            return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "Zeitlimit"));
        };
        self.conn.limit(left.min(Duration::from_secs(30)));
        self.conn.read(buf)
    }
}

enum Conn {
    Plain(TcpStream),
    #[cfg(feature = "native-http")]
    Tls(Box<rustls::StreamOwned<rustls::ClientConnection, TcpStream>>),
}

impl Conn {
    /// Zeitgrenzen für Lesen und Schreiben. Unter Windows gelten sie nur für genau dieses Socket-Objekt, nicht für eine
    /// Kopie aus `try_clone`, deshalb werden sie hier am Original gesetzt.
    fn limit(&self, d: Duration) {
        let s = match self {
            Conn::Plain(s) => s,
            #[cfg(feature = "native-http")]
            Conn::Tls(t) => &t.sock,
        };
        let d = Some(d.max(Duration::from_millis(50)));
        let _ = s.set_read_timeout(d);
        let _ = s.set_write_timeout(d);
    }

    fn open(tcp: TcpStream, url: &Url, _left: Duration) -> Result<Conn, String> {
        if !url.https {
            return Ok(Conn::Plain(tcp));
        }
        #[cfg(feature = "native-http")]
        {
            let name = rustls::pki_types::ServerName::try_from(url.host.clone()).map_err(|_| "ungültiger Servername".to_string())?;
            let c = rustls::ClientConnection::new(tls_config(), name).map_err(|e| format!("TLS: {e}"))?;
            Ok(Conn::Tls(Box::new(rustls::StreamOwned::new(c, tcp))))
        }
        #[cfg(not(feature = "native-http"))]
        {
            let _ = tcp;
            Err("https ist in diesem Programm nicht eingebaut (Feature native-http)".into())
        }
    }
}

impl Read for Conn {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Conn::Plain(s) => s.read(buf),
            #[cfg(feature = "native-http")]
            Conn::Tls(s) => match s.read(buf) {
                // Server schließt ohne close_notify: für "Connection: close" üblich, als Ende behandeln
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => Ok(0),
                r => r,
            },
        }
    }
}

impl Write for Conn {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Conn::Plain(s) => s.write(buf),
            #[cfg(feature = "native-http")]
            Conn::Tls(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Conn::Plain(s) => s.flush(),
            #[cfg(feature = "native-http")]
            Conn::Tls(s) => s.flush(),
        }
    }
}

#[cfg(feature = "native-http")]
fn tls_config() -> std::sync::Arc<rustls::ClientConfig> {
    use std::sync::{Arc, OnceLock};
    static CFG: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();
    CFG.get_or_init(|| {
        let mut roots = rustls::RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let cfg = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("TLS-Versionen")
            .with_root_certificates(roots)
            .with_no_client_auth();
        Arc::new(cfg)
    })
    .clone()
}

/// Rückfall über das Programm `curl` (nur wenn ein Proxy gesetzt ist): Kopf und Inhalt kommen mit `-i`.
fn via_curl(
    req: &Request,
    upload: Option<(u64, &mut dyn FnMut(&mut dyn Write) -> std::io::Result<()>)>,
    sink: &mut dyn FnMut(&[u8]) -> Result<bool, String>,
) -> Result<Head, String> {
    let secs = req.timeout.as_secs().max(1).to_string();
    let mut cmd = Command::new("curl");
    cmd.args(["-sS", "-i", "--http1.1", "--max-time", &secs, "--max-redirs", "0", "-X", req.method, "-A", USER_AGENT]);
    if !req.allow_http {
        cmd.args(["--proto", "=https"]);
    }
    if let Some(p) = proxy() {
        cmd.args(["--proxy", &p]);
    }
    for (k, v) in &req.headers {
        cmd.args(["-H", &format!("{k}: {v}")]);
    }
    let has_body = upload.is_some() || !req.body.is_empty();
    if has_body {
        cmd.args(["--data-binary", "@-"]);
    }
    cmd.arg(req.url).stdin(if has_body { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("curl nicht startbar ({e}). Mit gesetztem Proxy wird curl gebraucht"))?;
    if has_body {
        let mut si = child.stdin.take().ok_or("curl: keine Eingabe")?;
        match upload {
            Some((_, w)) => w(&mut si).map_err(|e| format!("Senden: {e}"))?,
            None => si.write_all(&req.body).map_err(|e| format!("Senden: {e}"))?,
        }
    }
    let mut out = child.stdout.take().ok_or("curl: keine Ausgabe")?;
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 8192];
    // Bei einem Proxy gibt curl vor der eigentlichen Antwort eine Zeile "200 Connection established" ohne Kopf aus.
    let (h, mut first) = loop {
        let end = loop {
            if let Some(p) = find(&buf, b"\r\n\r\n") {
                break p;
            }
            if buf.len() > MAX_HEAD {
                let _ = child.kill();
                return Err("Antwortkopf zu groß".into());
            }
            let n = out.read(&mut chunk).map_err(|e| format!("curl: {e}"))?;
            if n == 0 {
                let mut err = String::new();
                if let Some(se) = child.stderr.take() {
                    let _ = se.take(500).read_to_string(&mut err);
                }
                let _ = child.wait();
                return Err(format!("Server nicht erreichbar: {}", err.lines().next().unwrap_or("keine Antwort")));
            }
            buf.extend_from_slice(&chunk[..n]);
        };
        let h = parse_head(&buf[..end])?;
        let rest = buf[end + 4..].to_vec();
        if h.status == 200 && h.headers.is_empty() {
            buf = rest;
            continue;
        }
        break (h, rest);
    };
    let mut total: u64 = 0;
    loop {
        if !first.is_empty() {
            total += first.len() as u64;
            if !sink(&first)? {
                break;
            }
            first.clear();
        }
        let n = out.read(&mut chunk).map_err(|e| format!("curl: {e}"))?;
        if n == 0 {
            break;
        }
        first.extend_from_slice(&chunk[..n]);
    }
    let _ = total;
    let _ = child.kill();
    let _ = child.wait();
    Ok(h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// Einmaliger lokaler Server: liest die Anfrage bis zur Leerzeile (und `want` Bytes Inhalt), schickt `reply`.
    fn serve(reply: Vec<u8>, want_body: usize) -> (u16, std::thread::JoinHandle<Vec<u8>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let h = crate::thr::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut got = Vec::new();
            let mut b = [0u8; 4096];
            loop {
                let n = s.read(&mut b).unwrap();
                got.extend_from_slice(&b[..n]);
                if let Some(p) = find(&got, b"\r\n\r\n") {
                    if got.len() >= p + 4 + want_body {
                        break;
                    }
                }
                if n == 0 {
                    break;
                }
            }
            s.write_all(&reply).unwrap();
            got
        });
        (port, h)
    }

    fn req(url: &str) -> Request<'_> {
        let mut r = Request::get(url);
        r.allow_http = true;
        r
    }

    #[test]
    fn adressen() {
        let u = parse_url("https://a.b/x?y=1#z").unwrap();
        assert!(u.https && u.host == "a.b" && u.port == 443 && u.path == "/x?y=1");
        let u = parse_url("http://127.0.0.1:8080").unwrap();
        assert!(!u.https && u.port == 8080 && u.path == "/");
        assert_eq!(parse_url("https://a.b?q=1").unwrap().path, "/?q=1");
        let u = parse_url("https://[::1]:99/p").unwrap();
        assert!(u.host == "::1" && u.port == 99 && u.path == "/p");
        assert!(parse_url("ftp://a").is_err());
        assert!(parse_url("https://u:p@a.b/").is_err());
        assert!(parse_url("https://a b/").is_err());
        assert!(parse_url("https:///x").is_err());
        assert!(parse_url("https://a.b:99999/").is_err());
    }

    #[test]
    fn location() {
        assert_eq!(resolve_location("https://a.b/x", "/y").unwrap(), "https://a.b/y");
        assert_eq!(resolve_location("https://a.b:8443/x", "/y").unwrap(), "https://a.b:8443/y");
        assert_eq!(resolve_location("https://a.b/x", "https://c.d/z").unwrap(), "https://c.d/z");
        assert!(resolve_location("https://a.b/x", "//evil/z").is_err());
        assert!(resolve_location("https://a.b/x", "y").is_err());
    }

    #[test]
    fn antwort_mit_laenge() {
        let (port, h) = serve(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nX-A: b\r\n\r\nhello".to_vec(), 0);
        let url = format!("http://127.0.0.1:{port}/p?q=1");
        let mut r = req(&url);
        r.headers.push(("Accept", "application/json".into()));
        let resp = send(&r).unwrap();
        assert_eq!(resp.head.status, 200);
        assert_eq!(resp.body, b"hello");
        assert_eq!(resp.head.header("x-a"), Some("b"));
        let got = String::from_utf8(h.join().unwrap()).unwrap();
        assert!(got.starts_with("GET /p?q=1 HTTP/1.1\r\n"), "{got}");
        assert!(got.contains(&format!("Host: 127.0.0.1:{port}\r\n")));
        assert!(got.contains("Accept: application/json\r\n"));
        assert!(got.contains("Connection: close\r\n"));
    }

    #[test]
    fn antwort_in_bloecken_und_ohne_laenge() {
        let (port, _h) = serve(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6;x=1\r\n world\r\n0\r\n\r\n".to_vec(), 0);
        let url = format!("http://127.0.0.1:{port}/");
        assert_eq!(send(&req(&url)).unwrap().body, b"hello world");
        let (port, _h) = serve(b"HTTP/1.0 200 OK\r\n\r\nbis zum Ende".to_vec(), 0);
        let url = format!("http://127.0.0.1:{port}/");
        assert_eq!(send(&req(&url)).unwrap().body, b"bis zum Ende");
    }

    #[test]
    fn weiterleitung_wird_gemeldet_nicht_gefolgt() {
        let (port, _h) = serve(b"HTTP/1.1 302 Found\r\nLocation: /neu\r\nContent-Length: 0\r\n\r\n".to_vec(), 0);
        let url = format!("http://127.0.0.1:{port}/alt");
        let r = send(&req(&url)).unwrap();
        assert_eq!(r.head.status, 302);
        assert_eq!(r.head.header("location"), Some("/neu"));
    }

    #[test]
    fn weiterleitung_folgen_mit_pruefung() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let h = crate::thr::spawn(move || {
            for i in 0..2 {
                let (mut s, _) = l.accept().unwrap();
                let mut b = [0u8; 2048];
                let _ = s.read(&mut b).unwrap();
                let r: &[u8] = if i == 0 { b"HTTP/1.1 301 Moved\r\nLocation: /ziel\r\nContent-Length: 0\r\n\r\n" } else { b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok" };
                s.write_all(r).unwrap();
            }
        });
        let url = format!("http://127.0.0.1:{port}/start");
        let mut seen = Vec::new();
        let r = send_follow(&req(&url), 3, &mut |u: &str| {
            seen.push(u.to_string());
            Ok(None)
        })
        .unwrap();
        h.join().unwrap();
        assert_eq!(r.body, b"ok");
        assert_eq!(seen, vec![format!("http://127.0.0.1:{port}/ziel")]);
        // Prüfung lehnt ab
        let (port, _h) = serve(b"HTTP/1.1 301 Moved\r\nLocation: /x\r\nContent-Length: 0\r\n\r\n".to_vec(), 0);
        let url = format!("http://127.0.0.1:{port}/");
        assert!(send_follow(&req(&url), 3, &mut |_| Err("nein".into())).is_err());
    }

    #[test]
    fn grenzen() {
        let mut body = b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n".to_vec();
        body.extend(vec![b'x'; 100]);
        let (port, _h) = serve(body, 0);
        let url = format!("http://127.0.0.1:{port}/");
        let mut r = req(&url);
        r.max_body = 50;
        assert_eq!(send(&r).unwrap_err(), "Antwort zu groß");
        // abgebrochene Antwort
        let (port, _h) = serve(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\nkurz".to_vec(), 0);
        let url = format!("http://127.0.0.1:{port}/");
        assert!(send(&req(&url)).unwrap_err().contains("abgebrochen"));
        // kein HTTP
        let (port, _h) = serve(b"SSH-2.0-x\r\n\r\n".to_vec(), 0);
        let url = format!("http://127.0.0.1:{port}/");
        assert!(send(&req(&url)).is_err());
        // http nur erlaubt, wenn gewünscht
        let url = "http://127.0.0.1:1/";
        assert_eq!(send(&Request::get(url)).unwrap_err(), "nur https erlaubt");
        // Kopf-Einschleusung
        let mut r = req("http://127.0.0.1:1/");
        r.headers.push(("X", "a\r\nB: c".into()));
        assert_eq!(send(&r).unwrap_err(), "ungültiger Kopf");
    }

    #[test]
    fn zeitlimit() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let _h = crate::thr::spawn(move || {
            let (_s, _) = l.accept().unwrap();
            std::thread::sleep(Duration::from_secs(3));
        });
        let url = format!("http://127.0.0.1:{port}/");
        let mut r = req(&url);
        r.timeout = Duration::from_millis(400);
        let t = Instant::now();
        assert!(send(&r).is_err());
        assert!(t.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn post_mit_inhalt_und_festen_adressen() {
        let (port, h) = serve(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok".to_vec(), 7);
        // Name wird nicht aufgelöst: fester Adressraum
        let url = format!("http://kein-solcher-name.invalid:{port}/api");
        let mut r = req(&url);
        r.method = "POST";
        r.body = b"{\"a\":1}".to_vec();
        r.headers.push(("Content-Type", "application/json".into()));
        r.pin = Some(vec![format!("127.0.0.1:{port}").parse().unwrap()]);
        let resp = send(&r).unwrap();
        assert_eq!(resp.body, b"ok");
        let got = String::from_utf8(h.join().unwrap()).unwrap();
        assert!(got.starts_with("POST /api HTTP/1.1\r\n"));
        assert!(got.contains("Content-Length: 7\r\n"));
        assert!(got.contains(&format!("Host: kein-solcher-name.invalid:{port}\r\n")));
        assert!(got.ends_with("{\"a\":1}"));
    }

    #[test]
    fn grosser_upload_und_frueher_abbruch_beim_empfang() {
        let (port, h) = serve(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\n0123456789".to_vec(), 300_000);
        let url = format!("http://127.0.0.1:{port}/up");
        let mut r = req(&url);
        r.method = "POST";
        let mut w = |o: &mut dyn Write| -> std::io::Result<()> {
            for _ in 0..3 {
                o.write_all(&vec![0u8; 100_000])?;
            }
            Ok(())
        };
        let mut got = Vec::new();
        let head = send_stream(&r, Some((300_000, &mut w)), &mut |b: &[u8]| {
            got.extend_from_slice(b);
            Ok(got.len() < 4) // nach dem ersten Stück abbrechen
        })
        .unwrap();
        assert_eq!(head.status, 200);
        assert!(!got.is_empty() && got.len() <= 10);
        let req_bytes = h.join().unwrap();
        assert!(req_bytes.len() >= 300_000);
    }
}
