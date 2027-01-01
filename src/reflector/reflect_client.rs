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

/// Begrüßt den Reflector und bietet den SD-Blob an. Zurück: welche Blobs ihm fehlen, und ob er den SD-Blob gebraucht hat.
fn greet<'a, S: Read + Write>(s: &mut S, sd_hash: &str, sd_data: &[u8], blobs: &'a [BlobRef]) -> Result<(Vec<&'a BlobRef>, bool), String> {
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
        if let Some(n) = needed(&r2) {
            if !n.is_empty() {
                need = Some(n);
            }
        }
    }
    // Wer fehlt? Hat der Server nichts genannt und den SD-Blob gerade erst bekommen, fehlt ihm alles.
    let todo = match need {
        Some(list) if !list.is_empty() => {
            let list: std::collections::HashSet<String> = list.into_iter().collect();
            blobs.iter().filter(|(h, _)| list.contains(h)).collect()
        }
        Some(_) if !send_sd => Vec::new(), // kannte den SD-Blob und braucht nichts mehr
        _ => blobs.iter().collect(),
    };
    Ok((todo, send_sd))
}

/// Bietet einen Blob an und schickt ihn, wenn der Reflector ihn will. Zurück: ob er geschickt wurde.
fn give<S: Read + Write>(s: &mut S, hash: &str, data: &[u8]) -> Result<bool, String> {
    put(s, format!("{{\"blob_hash\":\"{hash}\",\"blob_size\":{}}}", data.len()).as_bytes())?;
    let r = read_object(s)?;
    match flag(&r, "send_blob") {
        Some(true) => {
            put(s, data)?;
            let r2 = read_object(s)?;
            if flag(&r2, "received_blob") != Some(true) {
                return Err(format!("Der Reflector hat Blob {}… nicht angenommen", &hash[..12.min(hash.len())]));
            }
            Ok(true)
        }
        Some(false) => Ok(false),
        None => Err(format!("Unerwartete Antwort auf einen Blob: {}", short(&r))),
    }
}

/// So viele Verbindungen zugleich. Jeder Blob braucht zwei Antworten des Reflectors, auf einer allein steht die Leitung dabei still.
const LINES: usize = 4;
/// Braucht schon das erste Stück länger, ist die eigene Leitung die Bremse, und mehr Verbindungen hülfen nicht.
const SLOW: std::time::Duration = std::time::Duration::from_secs(4);

/// Woher die Blobs kommen und wer zusieht.
pub struct Hooks<'a> {
    /// liefert die Bytes eines Blobs (aus dem Blob-Ordner)
    pub read_blob: &'a (dyn Fn(&str) -> Option<Vec<u8>> + Sync),
    /// (fertig, gesamt), nach jedem Blob
    pub progress: &'a (dyn Fn(usize, usize) + Sync),
    /// `true` bricht ab
    pub cancel: &'a (dyn Fn() -> bool + Sync),
}

/// Schickt einen Stream an den Reflector.
///
/// * `sd_hash`, `sd_data`: der SD-Blob (Hash muss zu den Bytes passen, das prüft der Aufrufer).
/// * `blobs`: alle Daten-Blobs des Streams in Reihenfolge, ohne den leeren Abschluss-Blob.
/// * `another`: öffnet eine weitere Verbindung zum selben Reflector. Lehnt er sie ab, geht es auf den anderen weiter.
pub fn push<S: Read + Write>(
    s: &mut S,
    another: Option<&(dyn Fn() -> Result<S, String> + Sync)>,
    sd_hash: &str,
    sd_data: &[u8],
    blobs: &[BlobRef],
    hooks: &Hooks,
) -> Result<Report, String> {
    use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::SeqCst};
    if !is_hash(sd_hash) || sd_data.is_empty() {
        return Err("SD-Blob ungültig".into());
    }
    let (todo, sd_sent) = greet(s, sd_hash, sd_data, blobs)?;
    let total = todo.len();
    let (sent, skipped, bytes, done) = (AtomicUsize::new(0), AtomicUsize::new(blobs.len() - total), AtomicU64::new(if sd_sent { sd_data.len() as u64 } else { 0 }), AtomicUsize::new(0));
    let (queue, open, stop) = (std::sync::Mutex::new(todo.into_iter().collect::<std::collections::VecDeque<_>>()), AtomicUsize::new(0), AtomicBool::new(false));
    let lock = || queue.lock().unwrap_or_else(|e| e.into_inner());
    // Der nächste Blob. Wer ihn nimmt, gilt als beschäftigt, bis er `open` wieder senkt
    let take = || {
        let mut q = lock();
        q.pop_front().inspect(|_| {
            open.fetch_add(1, SeqCst);
        })
    };
    let one = |s: &mut S, (hash, size): &BlobRef| -> Result<(), String> {
        let data = (hooks.read_blob)(hash).ok_or_else(|| format!("Blob {}… fehlt lokal", &hash[..12.min(hash.len())]))?;
        if data.len() as u64 != *size {
            return Err(format!("Blob {}… hat nicht die erwartete Größe", &hash[..12.min(hash.len())]));
        }
        if give(s, hash, &data)? {
            sent.fetch_add(1, SeqCst);
            bytes.fetch_add(*size, SeqCst);
        } else {
            skipped.fetch_add(1, SeqCst);
        }
        (hooks.progress)(done.fetch_add(1, SeqCst) + 1, total);
        Ok(())
    };
    std::thread::scope(|sc| {
        let mut helpers = another.filter(|_| total > 2);
        loop {
            if (hooks.cancel)() {
                stop.store(true, SeqCst);
                return Err("Abgebrochen".to_string());
            }
            let Some(b) = take() else {
                if open.load(SeqCst) == 0 && lock().is_empty() {
                    return Ok(());
                }
                // Ein Helfer ist noch dran. Scheitert er, kommt sein Blob zurück
                std::thread::sleep(std::time::Duration::from_millis(50));
                continue;
            };
            let t = std::time::Instant::now();
            let r = one(s, b);
            open.fetch_sub(1, SeqCst);
            if let Err(e) = r {
                stop.store(true, SeqCst);
                return Err(e);
            }
            let Some(another) = helpers.take().filter(|_| t.elapsed() < SLOW) else { continue };
            for _ in 1..LINES.min(total) {
                let (take, one, open, stop, lock) = (&take, &one, &open, &stop, &lock);
                sc.spawn(move || {
                    let Ok(mut s) = another() else { return };
                    if greet(&mut s, sd_hash, sd_data, blobs).is_err() {
                        return;
                    }
                    while !stop.load(SeqCst) && !(hooks.cancel)() {
                        let Some(b) = take() else { return };
                        let r = one(&mut s, b);
                        if r.is_err() {
                            lock().push_front(b);
                        }
                        open.fetch_sub(1, SeqCst);
                        if r.is_err() {
                            return;
                        }
                    }
                });
            }
        }
    })?;
    Ok(Report { sd_sent, sent: sent.into_inner(), skipped: skipped.into_inner(), bytes: bytes.into_inner() })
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

    /// Nur eine Verbindung.
    fn serial(c: &mut TcpStream, sd: &str, data: &[u8], list: &[BlobRef], read_blob: &(dyn Fn(&str) -> Option<Vec<u8>> + Sync), progress: &(dyn Fn(usize, usize) + Sync), cancel: &(dyn Fn() -> bool + Sync)) -> Result<Report, String> {
        push(c, None, sd, data, list, &Hooks { read_blob, progress, cancel })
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
        let rep = serial(&mut c, &h('e'), &sd, &list, &|x| files.get(x).cloned(), &|d, g| seen.lock().unwrap_or_else(|e| e.into_inner()).push((d, g)), &|| false).unwrap();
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
        let rep = serial(&mut c, &h('e'), b"{\"sd\":true}", &list, &|x| files.get(x).cloned(), &|_, _| {}, &|| false).unwrap();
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
        let rep = serial(&mut c, &h('e'), b"{\"sd\":true}", &list, &|x| files.get(x).cloned(), &|_, _| {}, &|| false).unwrap();
        drop(c);
        t.join().unwrap();
        assert_eq!((rep.sd_sent, rep.sent, rep.skipped, rep.bytes), (false, 0, 3, 0));
    }

    #[test]
    fn abgelehnter_blob_und_fehlende_datei_und_abbruch() {
        let mem = Arc::new(Mem { have: Mutex::new(HashMap::new()), needed: vec![], refuse_blob: Some(h('2')) });
        let (mut c, t) = server(mem);
        let (list, files) = blobs3();
        let e = serial(&mut c, &h('e'), b"{\"sd\":true}", &list, &|x| files.get(x).cloned(), &|_, _| {}, &|| false).unwrap_err();
        drop(c);
        t.join().unwrap();
        assert!(e.contains("nicht angenommen"), "{e}");

        let mem = Arc::new(Mem { have: Mutex::new(HashMap::new()), needed: vec![], refuse_blob: None });
        let (mut c, t) = server(mem);
        let e = serial(&mut c, &h('e'), b"{\"sd\":true}", &list, &|_| None, &|_, _| {}, &|| false).unwrap_err();
        drop(c);
        t.join().unwrap();
        assert!(e.contains("fehlt lokal"), "{e}");

        let mem = Arc::new(Mem { have: Mutex::new(HashMap::new()), needed: vec![], refuse_blob: None });
        let (mut c, t) = server(mem);
        let n = Mutex::new(0);
        let e = serial(&mut c, &h('e'), b"{\"sd\":true}", &list, &|x| files.get(x).cloned(), &|_, _| {}, &|| {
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
        let e = serial(&mut c, &h('e'), b"{\"sd\":true}", &list, &|x| falsch.get(x).cloned(), &|_, _| {}, &|| false).unwrap_err();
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
        let e = serial(&mut c, &h('e'), b"{}", &[], &|_| None, &|_, _| {}, &|| false).unwrap_err();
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
        let e = serial(&mut c, &h('e'), b"{}", &[], &|_| None, &|_, _| {}, &|| false).unwrap_err();
        t.join().unwrap();
        assert!(e.contains("kein JSON"), "{e}");
        let _: HashSet<u8> = HashSet::new();
    }

    /// Mehrere Verbindungen zugleich, zwei davon weist der Reflector ab.
    #[test]
    fn mehrere_verbindungen() {
        use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
        let mem = Arc::new(Mem { have: Mutex::new(HashMap::new()), needed: vec![], refuse_blob: None });
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let (m, n) = (mem.clone(), Arc::new(AtomicUsize::new(0)));
        let n2 = n.clone();
        crate::thr::spawn(move || {
            for s in l.incoming().flatten() {
                let m = m.clone();
                if n2.fetch_add(1, SeqCst) < 2 {
                    crate::thr::spawn(move || crate::reflector::serve(s, "127.0.0.1", &*m));
                }
            }
        });
        let open = || {
            let s = TcpStream::connect(addr).map_err(|e| e.to_string())?;
            let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
            Ok(s)
        };
        let files: HashMap<String, Vec<u8>> = (0..40u8).map(|i| (format!("{i:02x}").repeat(48), vec![i; 1000 + i as usize])).collect();
        let list: Vec<BlobRef> = files.iter().map(|(h, d)| (h.clone(), d.len() as u64)).collect();
        let last = Mutex::new(0);
        let hooks = Hooks {
            read_blob: &|h| {
                std::thread::sleep(Duration::from_millis(3));
                files.get(h).cloned()
            },
            progress: &|d, g| {
                let mut l = last.lock().unwrap();
                *l = (*l).max(d * 100 + g);
            },
            cancel: &|| false,
        };
        let rep = push(&mut open().unwrap(), Some(&open), &h('e'), b"{}", &list, &hooks).unwrap();
        assert_eq!((rep.sent, rep.skipped), (40, 0));
        assert_eq!(mem.have.lock().unwrap().len(), 41);
        assert_eq!(*last.lock().unwrap(), 4040);
        assert_eq!(n.load(SeqCst), LINES);
    }
}
