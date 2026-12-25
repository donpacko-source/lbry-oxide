//! Reflector-Client: schickt einen eigenen Stream (SD-Blob + Blobs) an einen Reflector (Standard-Port 5566),
//! damit er auch dann im Netz abrufbar bleibt, wenn der eigene Node gerade aus ist.
//!
//! Reines Protokoll, nur std, gegen jedes `Read + Write` testbar. Gegenstück zu `reflector.rs` (Server):
//!   Client {"version":1}                       -> Server {"version":1}
//!   Client {"sd_blob_hash":h,"sd_blob_size":n} -> Server {"send_sd_blob":bool[,"needed_blobs":[..]]}
//!   Client <n Rohbytes>                        -> Server {"received_sd_blob":bool[,"needed_blobs":[..]]}
//!   Client {"blob_hash":h,"blob_size":n}       -> Server {"send_blob":bool}
//!   Client <n Rohbytes>                        -> Server {"received_blob":bool}
//! Hat der Server den SD-Blob schon, nennt er mit `needed_blobs`, was ihm noch fehlt (leer = alles da).
//! Wurde der SD-Blob gerade erst geschickt und der Server nennt nichts, gelten alle Blobs des Streams als nötig.

use std::io::{Read, Write};

/// Ein Blob des Streams: Hash und Größe (verschlüsselte Länge, wie auf der Platte).
pub type BlobRef = (String, u64);

#[derive(Debug, Default, PartialEq, Clone)]
pub struct Report {
    /// SD-Blob wurde übertragen (false: Reflector kannte ihn schon).
    pub sd_sent: bool,
    /// Blobs, die übertragen wurden.
    pub sent: usize,
    /// Blobs, die der Reflector schon hatte oder nicht wollte.
    pub skipped: usize,
    /// Übertragene Bytes (SD-Blob + Blobs).
    pub bytes: u64,
}

pub fn is_hash(s: &str) -> bool {
    s.len() == 96 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Liest genau ein JSON-Objekt, Byte für Byte, nichts darüber hinaus. Whitespace vor dem Objekt wird übersprungen.
fn read_object<R: Read>(r: &mut R) -> Result<String, String> {
    const MAX: usize = 256 * 1024; // needed_blobs kann bei langen Streams ein paar KB werden
    let mut buf: Vec<u8> = Vec::new();
    let (mut depth, mut in_str, mut esc) = (0i32, false, false);
    let mut b = [0u8; 1];
    loop {
        match r.read(&mut b) {
            Ok(0) => return Err("Reflector hat die Verbindung geschlossen".into()),
            Ok(_) => {
                let c = b[0];
                if buf.is_empty() {
                    if c.is_ascii_whitespace() {
                        continue;
                    }
                    if c != b'{' {
                        return Err("Antwort des Reflectors ist kein JSON".into());
                    }
                }
                buf.push(c);
                if buf.len() > MAX {
                    return Err("Antwort des Reflectors zu groß".into());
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
                        return String::from_utf8(buf).map_err(|_| "Antwort des Reflectors ist kein UTF-8".to_string());
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {
                return Err("Reflector antwortet nicht (Zeitüberschreitung)".into())
            }
            Err(e) => return Err(format!("Lesefehler: {e}")),
        }
    }
}

/// Antwort ohne Leerraum außerhalb von Strings, damit `"key": true` (Python) und `"key":true` (Go) gleich aussehen.
fn compact(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut in_str, mut esc) = (false, false);
    for c in text.chars() {
        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
        } else if c == '"' {
            in_str = true;
            out.push(c);
        } else if !c.is_whitespace() {
            out.push(c);
        }
    }
    out
}

/// `Some(true/false)`, wenn der Schlüssel als Boolean vorkommt, sonst `None`.
fn flag(text: &str, key: &str) -> Option<bool> {
    let t = compact(text);
    let k = format!("\"{key}\":");
    let i = t.find(&k)? + k.len();
    let rest = &t[i..];
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// Ganzzahl-Wert (für `version`).
fn number(text: &str, key: &str) -> Option<i64> {
    let t = compact(text);
    let k = format!("\"{key}\":");
    let i = t.find(&k)? + k.len();
    let digits: String = t[i..].chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// Hashes aus `"needed_blobs":[...]`. Nur gültige 96-Hex-Hashes; `None`, wenn der Schlüssel fehlt.
fn needed(text: &str) -> Option<Vec<String>> {
    let t = compact(text);
    let k = "\"needed_blobs\":";
    let i = t.find(k)? + k.len();
    let rest = &t[i..];
    if rest.starts_with("null") {
        return Some(Vec::new());
    }
    if !rest.starts_with('[') {
        return None;
    }
    let end = rest.find(']')?;
    Some(rest[1..end].split(',').map(|p| p.trim_matches('"')).filter(|h| is_hash(h)).map(|h| h.to_string()).collect())
}

fn put<W: Write>(w: &mut W, bytes: &[u8]) -> Result<(), String> {
    w.write_all(bytes).and_then(|_| w.flush()).map_err(|e| format!("Schreibfehler zum Reflector: {e}"))
}

/// Schickt einen Stream an den Reflector.
///
/// * `sd_hash`, `sd_data`: der SD-Blob (Hash muss zu den Bytes passen, das prüft der Aufrufer).
/// * `blobs`: alle Daten-Blobs des Streams in Reihenfolge, ohne den leeren Abschluss-Blob.
/// * `read_blob`: liefert die Bytes eines Blobs (aus dem Blob-Ordner).
/// * `progress(fertig, gesamt)`: nach jedem Blob; `cancel()` true bricht ab.
pub fn push<S: Read + Write>(
    s: &mut S,
    sd_hash: &str,
    sd_data: &[u8],
    blobs: &[BlobRef],
    read_blob: &dyn Fn(&str) -> Option<Vec<u8>>,
    progress: &dyn Fn(usize, usize),
    cancel: &dyn Fn() -> bool,
) -> Result<Report, String> {
    if !is_hash(sd_hash) || sd_data.is_empty() {
        return Err("SD-Blob ungültig".into());
    }
    let mut rep = Report::default();

    // 1. Handshake
    put(s, b"{\"version\":1}")?;
    let hs = read_object(s)?;
    match number(&hs, "version") {
        Some(1) => {}
        Some(_) => return Err("Dieser Reflector nimmt keine Streams mit SD-Blob an (alte Protokollversion)".into()),
        None => return Err(format!("Unerwartete Antwort auf den Handshake: {}", short(&hs))),
    }

    // 2. SD-Blob anbieten
    put(s, format!("{{\"sd_blob_hash\":\"{sd_hash}\",\"sd_blob_size\":{}}}", sd_data.len()).as_bytes())?;
    let r = read_object(s)?;
    let send_sd = flag(&r, "send_sd_blob").ok_or_else(|| format!("Unerwartete Antwort auf den SD-Blob: {}", short(&r)))?;
    let mut need: Option<Vec<String>> = needed(&r);
    if send_sd {
        put(s, sd_data)?;
        let r2 = read_object(s)?;
        if flag(&r2, "received_sd_blob") != Some(true) {
            return Err("Der Reflector hat den SD-Blob nicht angenommen (Prüfung fehlgeschlagen oder Speicher voll)".into());
        }
        rep.sd_sent = true;
        rep.bytes += sd_data.len() as u64;
        if let Some(n) = needed(&r2) {
            if !n.is_empty() {
                need = Some(n);
            }
        }
    }
    // Wer fehlt? Hat der Server nichts genannt und den SD-Blob gerade erst bekommen, fehlt ihm alles.
    let todo: Vec<&BlobRef> = match need {
        Some(list) if !list.is_empty() => blobs.iter().filter(|(h, _)| list.contains(h)).collect(),
        Some(_) if !send_sd => Vec::new(), // kannte den SD-Blob und braucht nichts mehr
        _ => blobs.iter().collect(),
    };
    rep.skipped += blobs.len() - todo.len();

    // 3. Blobs
    let total = todo.len();
    for (i, (hash, size)) in todo.iter().enumerate() {
        if cancel() {
            return Err("Abgebrochen".into());
        }
        let data = read_blob(hash).ok_or_else(|| format!("Blob {}… fehlt lokal", &hash[..12.min(hash.len())]))?;
        if data.len() as u64 != *size {
            return Err(format!("Blob {}… hat nicht die erwartete Größe", &hash[..12.min(hash.len())]));
        }
        put(s, format!("{{\"blob_hash\":\"{hash}\",\"blob_size\":{size}}}").as_bytes())?;
        let r = read_object(s)?;
        match flag(&r, "send_blob") {
            Some(true) => {
                put(s, &data)?;
                let r2 = read_object(s)?;
                if flag(&r2, "received_blob") != Some(true) {
                    return Err(format!("Der Reflector hat Blob {}… nicht angenommen", &hash[..12.min(hash.len())]));
                }
                rep.sent += 1;
                rep.bytes += data.len() as u64;
            }
            Some(false) => rep.skipped += 1,
            None => return Err(format!("Unerwartete Antwort auf einen Blob: {}", short(&r))),
        }
        progress(i + 1, total);
    }
    Ok(rep)
}

fn short(s: &str) -> String {
    let t: String = s.chars().take(80).collect();
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};
    use std::net::{TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    fn h(c: char) -> String {
        c.to_string().repeat(96)
    }

    /// Reflector-Backend im Speicher, mit dem echten Server aus `reflector.rs`.
    struct Mem {
        have: Mutex<HashMap<String, Vec<u8>>>,
        needed: Vec<String>,
        refuse_blob: Option<String>,
    }
    impl crate::reflector::Backend for Mem {
        fn enabled(&self) -> bool {
            true
        }
        fn have(&self, hash: &str) -> bool {
            self.have.lock().unwrap_or_else(|e| e.into_inner()).contains_key(hash)
        }
        fn may_accept(&self, _ip: &str, _size: u64) -> bool {
            true
        }
        fn store(&self, _ip: &str, hash: &str, data: &[u8], _sd: bool) -> Result<(), String> {
            if self.refuse_blob.as_deref() == Some(hash) {
                return Err("nein".into());
            }
            self.have.lock().unwrap_or_else(|e| e.into_inner()).insert(hash.to_string(), data.to_vec());
            Ok(())
        }
        fn needed(&self, _sd: &str) -> Vec<String> {
            self.needed.clone()
        }
    }

    /// Startet den echten Reflector-Server für genau eine Verbindung.
    fn server(mem: Arc<Mem>) -> (TcpStream, std::thread::JoinHandle<()>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let t = crate::thr::spawn(move || {
            let (s, _) = l.accept().unwrap();
            crate::reflector::serve(s, "127.0.0.1", &*mem);
        });
        let c = TcpStream::connect(addr).unwrap();
        c.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        (c, t)
    }

    fn blobs3() -> (Vec<BlobRef>, HashMap<String, Vec<u8>>) {
        let mut files = HashMap::new();
        let mut list = Vec::new();
        for (i, c) in ['1', '2', '3'].iter().enumerate() {
            let data = vec![i as u8 + 7; 100 + i * 10];
            list.push((h(*c), data.len() as u64));
            files.insert(h(*c), data);
        }
        (list, files)
    }

    #[test]
    fn json_antworten_lesen() {
        assert_eq!(flag("{\"send_sd_blob\": true}", "send_sd_blob"), Some(true));
        assert_eq!(flag("{\"send_sd_blob\":false,\"needed_blobs\":[]}", "send_sd_blob"), Some(false));
        assert_eq!(flag("{\"x\":1}", "send_sd_blob"), None);
        assert_eq!(number("{ \"version\" : 1 }", "version"), Some(1));
        assert_eq!(needed("{\"needed_blobs\":[]}"), Some(vec![]));
        assert_eq!(needed("{\"needed_blobs\": null}"), Some(vec![]));
        assert_eq!(needed("{\"send_sd_blob\":true}"), None);
        let a = h('a');
        let b = h('b');
        assert_eq!(needed(&format!("{{\"needed_blobs\": [\"{a}\", \"{b}\", \"kaputt\"]}}")), Some(vec![a, b]));
    }

    #[test]
    fn objekt_lesen_bis_zur_klammer() {
        let mut r: &[u8] = b"  {\"a\":\"}\\\"{\",\"b\":[1,{\"c\":2}]}{\"zweites\":1}";
        assert_eq!(read_object(&mut r).unwrap(), "{\"a\":\"}\\\"{\",\"b\":[1,{\"c\":2}]}");
        assert_eq!(read_object(&mut r).unwrap(), "{\"zweites\":1}");
        let mut leer: &[u8] = b"";
        assert!(read_object(&mut leer).is_err());
        let mut kein: &[u8] = b"hallo";
        assert!(read_object(&mut kein).is_err());
    }

    #[test]
    fn neuer_stream_wird_komplett_uebertragen() {
        let mem = Arc::new(Mem { have: Mutex::new(HashMap::new()), needed: vec![], refuse_blob: None });
        let (mut c, t) = server(mem.clone());
        let (list, files) = blobs3();
        let sd = b"{\"sd\":true}".to_vec();
        let seen = Mutex::new(Vec::new());
        let rep = push(&mut c, &h('e'), &sd, &list, &|x| files.get(x).cloned(), &|d, g| seen.lock().unwrap_or_else(|e| e.into_inner()).push((d, g)), &|| false).unwrap();
        drop(c);
        t.join().unwrap();
        assert_eq!(rep.sd_sent, true);
        assert_eq!(rep.sent, 3);
        assert_eq!(rep.skipped, 0);
        assert_eq!(rep.bytes, 11 + 100 + 110 + 120);
        assert_eq!(*seen.lock().unwrap_or_else(|e| e.into_inner()), vec![(1, 3), (2, 3), (3, 3)]);
        let have = mem.have.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(have.len(), 4);
        assert_eq!(have.get(&h('2')).unwrap(), files.get(&h('2')).unwrap());
    }

    #[test]
    fn bekannter_sd_blob_nur_fehlende_blobs() {
        // Reflector kennt den SD-Blob und die Blobs 1 und 3, ihm fehlt nur Blob 2.
        let mut have = HashMap::new();
        have.insert(h('e'), b"x".to_vec());
        have.insert(h('1'), vec![1]);
        have.insert(h('3'), vec![3]);
        let mem = Arc::new(Mem { have: Mutex::new(have), needed: vec![h('2')], refuse_blob: None });
        let (mut c, t) = server(mem.clone());
        let (list, files) = blobs3();
        let rep = push(&mut c, &h('e'), b"{\"sd\":true}", &list, &|x| files.get(x).cloned(), &|_, _| {}, &|| false).unwrap();
        drop(c);
        t.join().unwrap();
        assert_eq!((rep.sd_sent, rep.sent, rep.skipped), (false, 1, 2));
        assert!(mem.have.lock().unwrap_or_else(|e| e.into_inner()).contains_key(&h('2')));
    }

    #[test]
    fn schon_komplett_ist_kein_fehler() {
        let mut have = HashMap::new();
        have.insert(h('e'), b"x".to_vec());
        let mem = Arc::new(Mem { have: Mutex::new(have), needed: vec![], refuse_blob: None });
        let (mut c, t) = server(mem);
        let (list, files) = blobs3();
        let rep = push(&mut c, &h('e'), b"{\"sd\":true}", &list, &|x| files.get(x).cloned(), &|_, _| {}, &|| false).unwrap();
        drop(c);
        t.join().unwrap();
        assert_eq!((rep.sd_sent, rep.sent, rep.skipped, rep.bytes), (false, 0, 3, 0));
    }

    #[test]
    fn abgelehnter_blob_und_fehlende_datei_und_abbruch() {
        let mem = Arc::new(Mem { have: Mutex::new(HashMap::new()), needed: vec![], refuse_blob: Some(h('2')) });
        let (mut c, t) = server(mem);
        let (list, files) = blobs3();
        let e = push(&mut c, &h('e'), b"{\"sd\":true}", &list, &|x| files.get(x).cloned(), &|_, _| {}, &|| false).unwrap_err();
        drop(c);
        t.join().unwrap();
        assert!(e.contains("nicht angenommen"), "{e}");

        let mem = Arc::new(Mem { have: Mutex::new(HashMap::new()), needed: vec![], refuse_blob: None });
        let (mut c, t) = server(mem);
        let e = push(&mut c, &h('e'), b"{\"sd\":true}", &list, &|_| None, &|_, _| {}, &|| false).unwrap_err();
        drop(c);
        t.join().unwrap();
        assert!(e.contains("fehlt lokal"), "{e}");

        let mem = Arc::new(Mem { have: Mutex::new(HashMap::new()), needed: vec![], refuse_blob: None });
        let (mut c, t) = server(mem);
        let n = Mutex::new(0);
        let e = push(&mut c, &h('e'), b"{\"sd\":true}", &list, &|x| files.get(x).cloned(), &|_, _| {}, &|| {
            let mut g = n.lock().unwrap_or_else(|e| e.into_inner());
            *g += 1;
            *g > 1
        })
        .unwrap_err();
        drop(c);
        t.join().unwrap();
        assert_eq!(e, "Abgebrochen");

        let mut falsch = files.clone();
        falsch.insert(h('1'), vec![0; 5]);
        let mem = Arc::new(Mem { have: Mutex::new(HashMap::new()), needed: vec![], refuse_blob: None });
        let (mut c, t) = server(mem);
        let e = push(&mut c, &h('e'), b"{\"sd\":true}", &list, &|x| falsch.get(x).cloned(), &|_, _| {}, &|| false).unwrap_err();
        drop(c);
        t.join().unwrap();
        assert!(e.contains("Größe"), "{e}");
    }

    #[test]
    fn alte_version_und_muell() {
        // Server, der nur Version 0 kennt
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let t = crate::thr::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut b = [0u8; 64];
            let _ = s.read(&mut b);
            s.write_all(b"{\"version\":0}").unwrap();
        });
        let mut c = TcpStream::connect(addr).unwrap();
        let e = push(&mut c, &h('e'), b"{}", &[], &|_| None, &|_, _| {}, &|| false).unwrap_err();
        t.join().unwrap();
        assert!(e.contains("alte Protokollversion"), "{e}");

        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let t = crate::thr::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut b = [0u8; 64];
            let _ = s.read(&mut b);
            s.write_all(b"HTTP/1.1 400").unwrap();
        });
        let mut c = TcpStream::connect(addr).unwrap();
        let e = push(&mut c, &h('e'), b"{}", &[], &|_| None, &|_, _| {}, &|| false).unwrap_err();
        t.join().unwrap();
        assert!(e.contains("kein JSON"), "{e}");
        let _: HashSet<u8> = HashSet::new();
    }
}
