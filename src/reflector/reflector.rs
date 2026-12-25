//! Reflector-Server (TCP 5566): nimmt Blobs von Publishern entgegen.
//!
//! Reines Protokoll, nur std. Alles, was den Node betrifft (Speicher, Quota,
//! Limits pro IP, Hash-Prüfung), kommt über das Trait `Backend`, damit sich
//! das Protokoll ohne den Rest des Nodes testen lässt.
//!
//! Ablauf (Version 0 = Blobs, Version 1 = zusätzlich SD-Blobs):
//!   Client {"version":1}                      -> Server {"version":1}
//!   Client {"blob_hash":h,"blob_size":n}      -> Server {"send_blob":true|false}
//!   Client <n Rohbytes>                       -> Server {"received_blob":true|false}
//!   Client {"sd_blob_hash":h,"sd_blob_size":n}-> Server {"send_sd_blob":bool[,"needed_blobs":[..]]}
//!   Client <n Rohbytes>                       -> Server {"received_sd_blob":true|false}
//! Fehler werden nicht gemeldet: `false` oder Verbindung zu.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

/// Größter erlaubter Blob.
pub const MAX_BLOB: u64 = 2 * 1024 * 1024;
/// Größte erlaubte JSON-Nachricht (Ankündigungen sind winzig).
const MAX_MSG: usize = 4096;
/// Frist für den Empfang eines ganzen Blobs.
const BLOB_DEADLINE: Duration = Duration::from_secs(90);
/// Wartezeit auf die nächste Nachricht.
const IDLE: Duration = Duration::from_secs(20);
/// Lebensdauer einer Verbindung insgesamt.
const MAX_LIFETIME: Duration = Duration::from_secs(15 * 60);
/// Höchstens so viele Ankündigungen pro Verbindung.
const MAX_ANNOUNCES: u32 = 2000;

pub trait Backend {
    /// Nimmt der Node gerade überhaupt Blobs an (Quota > 0)?
    fn enabled(&self) -> bool;
    /// Liegt der Blob schon bei uns?
    fn have(&self, hash: &str) -> bool;
    /// Darf diese IP jetzt einen Blob dieser Größe schicken (Quota, Tageslimit)?
    fn may_accept(&self, ip: &str, size: u64) -> bool;
    /// Prüft (Hash, bei SD-Blobs auch Inhalt) und speichert. `Err` = verworfen.
    fn store(&self, ip: &str, hash: &str, data: &[u8], is_sd: bool) -> Result<(), String>;
    /// Für einen SD-Blob, den wir schon haben: Hashes seiner Blobs, die uns fehlen.
    fn needed(&self, sd_hash: &str) -> Vec<String>;
    /// Quota und bisher belegter Platz für fremde Blobs in GB. Wird im Handshake mitgeschickt,
    /// damit andere Nodes die Kapazität sehen. `None` = nichts mitsenden (reines Standardprotokoll).
    fn capacity(&self) -> Option<(u64, u64)> {
        None
    }
    /// Für die Anzeige: Verbindung zu Ende.
    fn done(&self, _ip: &str, _accepted: u32, _rejected: u32, _bytes: u64, _why: &str) {}
}

/// Antwort auf den Handshake. Mit Kapazität kommen zwei zusätzliche Zahlenfelder dazu; alte Clients lesen nur `version`.
pub fn handshake_reply(version: i64, cap: Option<(u64, u64)>) -> String {
    match cap {
        Some((q, u)) => format!("{{\"version\":{version},\"lbrynode_quota_gb\":{q},\"lbrynode_used_gb\":{u}}}"),
        None => format!("{{\"version\":{version}}}"),
    }
}

pub fn is_hash(s: &str) -> bool {
    s.len() == 96 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

// ------------------------------------------------------------- kleines JSON

#[derive(Debug, PartialEq, Clone)]
pub enum Val {
    Str(String),
    Int(i64),
    Bool(bool),
    Other,
}

/// Liest genau ein JSON-Objekt (Bytes für Bytes, nichts darüber hinaus).
fn read_object(s: &mut TcpStream, deadline: Instant) -> Result<String, &'static str> {
    let mut buf: Vec<u8> = Vec::new();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    let mut b = [0u8; 1];
    loop {
        if Instant::now() > deadline {
            return Err(if buf.is_empty() { "Leerlauf" } else { "Zeitüberschreitung" });
        }
        match s.read(&mut b) {
            Ok(0) => return Err(if buf.is_empty() { "Client hat geschlossen" } else { "abgebrochen" }),
            Ok(_) => {
                let c = b[0];
                if buf.is_empty() {
                    if c.is_ascii_whitespace() {
                        continue;
                    }
                    if c != b'{' {
                        return Err("kein JSON");
                    }
                }
                buf.push(c);
                if buf.len() > MAX_MSG {
                    return Err("Nachricht zu groß");
                }
                if in_str {
                    if esc {
                        esc = false;
                    } else if c == b'\\' {
                        esc = true;
                    } else if c == b'"' {
                        in_str = false;
                    }
                } else if c == b'"' {
                    in_str = true;
                } else if c == b'{' || c == b'[' {
                    depth += 1;
                } else if c == b'}' || c == b']' {
                    depth -= 1;
                    if depth == 0 {
                        return String::from_utf8(buf).map_err(|_| "kein UTF-8");
                    }
                }
            }
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => continue,
            Err(_) => return Err("Lesefehler"),
        }
    }
}

/// Flaches Objekt -> Liste aus (Schlüssel, Wert). Verschachteltes wird als `Other` übersprungen.
pub fn parse_flat(text: &str) -> Option<Vec<(String, Val)>> {
    let b = text.as_bytes();
    let mut i = 0usize;
    let ws = |i: &mut usize| {
        while *i < b.len() && b[*i].is_ascii_whitespace() {
            *i += 1;
        }
    };
    let string = |i: &mut usize| -> Option<String> {
        if b.get(*i) != Some(&b'"') {
            return None;
        }
        *i += 1;
        let mut out = String::new();
        while *i < b.len() {
            match b[*i] {
                b'"' => {
                    *i += 1;
                    return Some(out);
                }
                b'\\' => {
                    *i += 1;
                    match *b.get(*i)? {
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        c @ (b'"' | b'\\' | b'/') => out.push(c as char),
                        b'u' => {
                            let hex = text.get(*i + 1..*i + 5)?;
                            out.push(char::from_u32(u32::from_str_radix(hex, 16).ok()?).unwrap_or('?'));
                            *i += 4;
                        }
                        _ => return None,
                    }
                    *i += 1;
                }
                _ => {
                    let ch = text[*i..].chars().next()?;
                    out.push(ch);
                    *i += ch.len_utf8();
                }
            }
        }
        None
    };
    ws(&mut i);
    if b.get(i) != Some(&b'{') {
        return None;
    }
    i += 1;
    let mut out = Vec::new();
    loop {
        ws(&mut i);
        match b.get(i)? {
            b'}' => return Some(out),
            b',' => {
                i += 1;
                continue;
            }
            _ => {}
        }
        let key = string(&mut i)?;
        ws(&mut i);
        if b.get(i) != Some(&b':') {
            return None;
        }
        i += 1;
        ws(&mut i);
        let val = match b.get(i)? {
            b'"' => Val::Str(string(&mut i)?),
            b't' if text[i..].starts_with("true") => {
                i += 4;
                Val::Bool(true)
            }
            b'f' if text[i..].starts_with("false") => {
                i += 5;
                Val::Bool(false)
            }
            b'-' | b'0'..=b'9' => {
                let st = i;
                i += 1;
                while i < b.len() && (b[i].is_ascii_digit() || matches!(b[i], b'.' | b'e' | b'E' | b'+' | b'-')) {
                    i += 1;
                }
                match text[st..i].parse::<i64>() {
                    Ok(n) => Val::Int(n),
                    Err(_) => Val::Other,
                }
            }
            b'{' | b'[' => {
                let (mut d, mut ins, mut es) = (0i32, false, false);
                while i < b.len() {
                    let c = b[i];
                    i += 1;
                    if ins {
                        if es {
                            es = false;
                        } else if c == b'\\' {
                            es = true;
                        } else if c == b'"' {
                            ins = false;
                        }
                    } else if c == b'"' {
                        ins = true;
                    } else if c == b'{' || c == b'[' {
                        d += 1;
                    } else if c == b'}' || c == b']' {
                        d -= 1;
                        if d == 0 {
                            break;
                        }
                    }
                }
                Val::Other
            }
            b'n' if text[i..].starts_with("null") => {
                i += 4;
                Val::Other
            }
            _ => return None,
        };
        out.push((key, val));
    }
}

fn get<'a>(m: &'a [(String, Val)], k: &str) -> Option<&'a Val> {
    m.iter().find(|(n, _)| n == k).map(|(_, v)| v)
}

fn get_str(m: &[(String, Val)], k: &str) -> Option<String> {
    match get(m, k)? {
        Val::Str(s) => Some(s.clone()),
        _ => None,
    }
}

fn get_int(m: &[(String, Val)], k: &str) -> Option<i64> {
    match get(m, k)? {
        Val::Int(n) => Some(*n),
        _ => None,
    }
}

// ------------------------------------------------------------- Empfang

fn read_exact_deadline(s: &mut TcpStream, n: usize, deadline: Instant) -> Result<Vec<u8>, &'static str> {
    let mut out = vec![0u8; n];
    let mut got = 0usize;
    while got < n {
        if Instant::now() > deadline {
            return Err("Blob zu langsam");
        }
        match s.read(&mut out[got..]) {
            Ok(0) => return Err("Client hat mitten im Blob geschlossen"),
            Ok(k) => got += k,
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => continue,
            Err(_) => return Err("Lesefehler"),
        }
    }
    Ok(out)
}

fn send(s: &mut TcpStream, text: &str) -> bool {
    s.write_all(text.as_bytes()).is_ok() && s.flush().is_ok()
}

/// Eine Verbindung bedienen, bis der Client geht oder eine Grenze greift.
pub fn serve<B: Backend>(mut s: TcpStream, ip: &str, b: &B) {
    let _ = s.set_nodelay(true);
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(30)));
    let started = Instant::now();
    let (mut accepted, mut rejected, mut bytes) = (0u32, 0u32, 0u64);
    let why = run(&mut s, ip, b, started, &mut accepted, &mut rejected, &mut bytes);
    b.done(ip, accepted, rejected, bytes, why);
}

fn run<B: Backend>(
    s: &mut TcpStream,
    ip: &str,
    b: &B,
    started: Instant,
    accepted: &mut u32,
    rejected: &mut u32,
    bytes: &mut u64,
) -> &'static str {
    // 1. Handshake
    let text = match read_object(s, Instant::now() + IDLE) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let Some(m) = parse_flat(&text) else { return "kein gültiges JSON" };
    let version = match get_int(&m, "version") {
        Some(v @ (0 | 1)) => v,
        _ => return "Version nicht unterstützt",
    };
    if !b.enabled() {
        return "Reflector aus";
    }
    if !send(s, &handshake_reply(version, b.capacity())) {
        return "Schreibfehler";
    }

    // 2. Ankündigen und Übertragen, beliebig oft
    for _ in 0..MAX_ANNOUNCES {
        if started.elapsed() > MAX_LIFETIME {
            return "Zeitlimit der Verbindung";
        }
        if !b.enabled() {
            return "Reflector aus";
        }
        let text = match read_object(s, Instant::now() + IDLE) {
            Ok(t) => t,
            Err("Client hat geschlossen") => return "Client hat geschlossen",
            Err(e) => return e,
        };
        let Some(m) = parse_flat(&text) else { return "kein gültiges JSON" };

        let (is_sd, hash, size) = if let Some(h) = get_str(&m, "sd_blob_hash") {
            if version < 1 {
                return "SD-Blob in Version 0";
            }
            (true, h, get_int(&m, "sd_blob_size").unwrap_or(0))
        } else if let Some(h) = get_str(&m, "blob_hash") {
            (false, h, get_int(&m, "blob_size").unwrap_or(0))
        } else {
            return "unbekannte Nachricht";
        };
        let hash = hash.trim().to_ascii_lowercase();
        if !is_hash(&hash) || size <= 0 || size as u64 > MAX_BLOB {
            // Ungültige Ankündigung: einfach ablehnen, Verbindung bleibt.
            *rejected += 1;
            let r = if is_sd { "{\"send_sd_blob\":false}" } else { "{\"send_blob\":false}" };
            if !send(s, r) {
                return "Schreibfehler";
            }
            continue;
        }
        let size = size as u64;

        let have = b.have(&hash);
        let want = !have && b.may_accept(ip, size);
        let reply = if is_sd {
            let needed = if have { b.needed(&hash) } else { Vec::new() };
            let list = needed.iter().map(|h| format!("\"{h}\"")).collect::<Vec<_>>().join(",");
            if have {
                format!("{{\"send_sd_blob\":false,\"needed_blobs\":[{list}]}}")
            } else {
                format!("{{\"send_sd_blob\":{want}}}")
            }
        } else {
            format!("{{\"send_blob\":{want}}}")
        };
        if !send(s, &reply) {
            return "Schreibfehler";
        }
        if !want {
            *rejected += 1;
            continue;
        }

        let data = match read_exact_deadline(s, size as usize, Instant::now() + BLOB_DEADLINE) {
            Ok(d) => d,
            Err(e) => return e,
        };
        let ok = b.store(ip, &hash, &data, is_sd).is_ok();
        let key = if is_sd { "received_sd_blob" } else { "received_blob" };
        if ok {
            *accepted += 1;
            *bytes += size;
        } else {
            *rejected += 1;
        }
        if !send(s, &format!("{{\"{key}\":{ok}}}")) {
            return "Schreibfehler";
        }
    }
    "Ankündigungslimit"
}

#[cfg(test)]
mod handshake_tests {
    use super::*;

    #[test]
    fn handshake_antwort() {
        assert_eq!(handshake_reply(1, None), "{\"version\":1}");
        assert_eq!(handshake_reply(0, Some((500, 12))), "{\"version\":0,\"lbrynode_quota_gb\":500,\"lbrynode_used_gb\":12}");
    }
}
