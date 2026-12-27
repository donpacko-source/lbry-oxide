//! Blobs aus dem eigenen Speicher ausliefern: sofort antworten, direkt aus der Datei senden, den Hash nebenbei prüfen.
//!
//!  * Kleine Dateien und Beschreibungen (SD-Blobs): ganz lesen, prüfen, in einem Stück senden.
//!  * Geprüfte Daten-Blobs, solange die Datei dieselbe ist: Das Betriebssystem sendet sie direkt an die Leitung (Linux: sendfile),
//!    ohne den Umweg über unseren Arbeitsspeicher. Geprüft ist, was der Node eben geladen hat, was die Bestandsprüfung (`scrub.rs`)
//!    gelesen hat, seit es hier liegt, und was in dieser Woche schon einmal hinausging.
//!  * Alles andere: in Stücken senden und den Hash dabei mitrechnen. Das letzte Stück geht erst hinaus, wenn er stimmt. Ein
//!    beschädigter Blob kommt deshalb nie vollständig an, und die Bestandsprüfung erfährt davon.
//!
//! Der Name kommt von außen, und die ersten Bytes gehen hinaus, bevor der Hash feststeht. Deshalb nimmt `open` nur echte
//! Blob-Namen (96 Hex-Zeichen): Mit `../` ließe sich sonst jede Datei des Nodes anfragen.

use log::warn;
use std::collections::HashSet;
use std::fs::{File, Metadata};
use std::io::{Read, Seek, Write};
use std::net::TcpStream;
use std::sync::Mutex;

const MAX_BLOB: u64 = 2 * 1024 * 1024;
/// Stückgröße beim Senden mit Prüfung. So viel (statt des doppelten Blobs) belegt eine Verbindung dabei im Arbeitsspeicher.
const PIECE: usize = 128 * 1024;
/// So viele geprüfte Dateien merken wir uns höchstens (rund 2 MB), danach beginnt die Liste neu.
const REMEMBER: usize = 200_000;
/// Anfang der Fehlermeldung, wenn die Datei nicht zu ihrem Namen passt.
pub const DAMAGED: &str = "beschädigt: ";

/// In dieser Woche geprüfte Dateien, als Fingerabdruck aus Name, Größe, Änderungszeit und Dateinummer. Was still auf der Platte
/// kaputtgeht, findet die Bestandsprüfung (`scrub.rs`), und jeder Empfänger prüft den Hash ohnehin selbst.
struct Checked {
    week: u64,
    good: HashSet<u64>,
    /// Dateien, deren Inhalt nicht zum Namen passt: Die lesen wir vor der Antwort ganz und sagen dann sauber „nicht da“.
    bad: HashSet<u64>,
}
static CHECKED: Mutex<Option<Checked>> = Mutex::new(None);

impl Checked {
    fn new(week: u64) -> Checked {
        Checked { week, good: HashSet::new(), bad: HashSet::new() }
    }

    /// Neue Woche: jede Datei wird bei ihrer nächsten Abgabe wieder geprüft.
    fn turn(&mut self, week: u64) {
        if self.week != week {
            *self = Checked::new(week);
        }
    }

    fn add(&mut self, s: u64) {
        if self.good.len() >= REMEMBER {
            self.good = HashSet::new();
        }
        self.bad.remove(&s);
        self.good.insert(s);
    }
}

fn this_week() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / (7 * 86_400)).unwrap_or(0)
}

fn with<R>(f: impl FnOnce(&mut Checked) -> R) -> R {
    let week = this_week();
    let mut g = CHECKED.lock().unwrap_or_else(|e| e.into_inner());
    let c = g.get_or_insert_with(|| Checked::new(week));
    c.turn(week);
    f(c)
}

fn stamp(hash: &str, m: &Metadata) -> Option<u64> {
    use std::hash::{Hash, Hasher};
    let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (hash, m.len(), t.as_nanos()).hash(&mut h);
    #[cfg(unix)]
    std::os::unix::fs::MetadataExt::ino(m).hash(&mut h);
    Some(h.finish())
}

fn mark_good(s: u64) {
    with(|c| c.add(s));
}

/// Seit wann die Datei unverändert hier liegt (Unix-Sekunden). Die Änderungszeit allein reicht nicht: Beim Kopieren von einer anderen
/// Platte kann sie alt bleiben. Unix merkt sich zusätzlich die letzte Änderung am Eintrag, Windows die Ankunft auf dieser Platte.
fn since(m: &Metadata) -> Option<u64> {
    let secs = |t: std::time::SystemTime| t.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs());
    let changed = secs(m.modified().ok()?)?;
    #[cfg(unix)]
    let came = std::os::unix::fs::MetadataExt::ctime(m).max(0) as u64;
    #[cfg(not(unix))]
    let came = secs(m.created().ok()?)?;
    Some(changed.max(came))
}

/// Eben geladen, geprüft und gespeichert: Bei der ersten Abgabe muss niemand noch einmal rechnen.
pub fn stored(hash: &str) {
    if let Some(s) = crate::shelf::open_in("blobs", hash).ok().and_then(|f| f.metadata().ok()).and_then(|m| stamp(hash, &m)) {
        mark_good(s);
    }
}

pub struct Blob {
    file: File,
    len: u64,
    stamp: u64,
    /// geprüft und seitdem unverändert
    good: bool,
    /// erst ganz lesen und prüfen, dann antworten (als defekt bekannt oder ohne brauchbare Änderungszeit)
    strict: bool,
}

/// Blob aus dem eigenen Speicher öffnen. `None`: kein gültiger Name, nicht da oder keine brauchbare Datei.
pub fn open(hash: &str) -> Option<Blob> {
    open_in("blobs", hash)
}

fn open_in(dir: &str, hash: &str) -> Option<Blob> {
    if !crate::streams::is_hash(hash) {
        return None;
    }
    let file = crate::shelf::open_in(dir, hash).ok()?;
    let m = file.metadata().ok()?;
    if !m.is_file() || m.len() == 0 {
        return None;
    }
    if m.len() > MAX_BLOB {
        warn!("Blob zu gross, nicht ausliefern: {}", hash);
        return None;
    }
    let s = stamp(hash, &m);
    let (good, bad) = s.map(|s| with(|c| (c.good.contains(&s), c.bad.contains(&s)))).unwrap_or((false, true));
    let good = good || !bad && since(&m).is_some_and(|t| crate::scrub::covered(hash, t));
    Some(Blob { file, len: m.len(), stamp: s.unwrap_or(0), good, strict: bad || crate::scrub::is_bad(hash) })
}

impl Blob {
    /// Der Inhalt passt nicht zum Namen: merken und der Bestandsprüfung melden.
    fn damaged(&self, hash: &str, got: &str) {
        warn!("Datei {} heisst nicht wie ihr Hash ({})", hash, got);
        if self.stamp != 0 {
            with(|c| {
                c.good.remove(&self.stamp);
                if c.bad.len() < 10_000 {
                    c.bad.insert(self.stamp);
                }
            });
        }
        crate::scrub::suspect(hash);
    }

    /// Ganz in den Arbeitsspeicher lesen. `None`, wenn der Inhalt nicht zum Namen passt.
    pub fn read(mut self, hash: &str) -> Option<Vec<u8>> {
        self.load(hash)
    }

    fn load(&mut self, hash: &str) -> Option<Vec<u8>> {
        let mut d = vec![0u8; self.len as usize];
        self.file.read_exact(&mut d).ok()?;
        if self.good && !self.strict {
            return Some(d);
        }
        let got = crate::blob::hash_hex(&d);
        if got != hash {
            self.damaged(hash, &got);
            return None;
        }
        if !self.strict {
            mark_good(self.stamp);
        }
        Some(d)
    }

    /// Beschreibungen (SD-Blobs) sind Text und beginnen mit `{`. Die Brücke liest darin, was als Nächstes gebraucht wird.
    fn looks_like_sd(&mut self) -> bool {
        let mut b = [0u8; 1];
        let sd = self.file.read_exact(&mut b).is_ok() && b[0] == b'{';
        self.file.rewind().is_err() || sd
    }

    /// Kopf und Inhalt senden. Rückgabe: Bytes des Blobs, `None`, wenn er hier nicht brauchbar liegt (dann ist noch nichts
    /// gesendet). Ein Fehler heißt: Verbindung beenden, beim Gegenüber fehlt das Ende.
    pub fn send(mut self, stream: &mut TcpStream, hash: &str) -> Result<Option<u64>, String> {
        let len = self.len;
        // Bei Abbruch genau sagen, was gesendet werden sollte (Blob, Größe), damit Abbrüche deutbar sind.
        let cut = |e: std::io::Error| format!("{e} [Blob {}.. vorhanden, {} B]", &hash[..12], len);
        // Volle 2 MiB hat nur ein Daten-Blob, nie eine Beschreibung: dort muss niemand hineinsehen
        if len as usize <= PIECE || self.strict || (len < MAX_BLOB && self.looks_like_sd()) {
            let Some(d) = self.load(hash) else { return Ok(None) };
            crate::bridge_iroh::observe(hash, &d);
            stream.write_all(&crate::blobex::encode_blob_reply(hash, &d)?).map_err(cut)?;
            return Ok(Some(len));
        }
        ahead(&self.file, len);
        crate::bridge_iroh::observe(hash, &[]);
        send_head(stream, &crate::blobex::encode_blob_head(hash, len)?).map_err(cut)?;
        if self.good {
            let n = direct(&self.file, stream, len).map_err(cut)?;
            if n != len {
                return Err(format!("Datei kürzer als erwartet ({n} von {len} B): {hash}"));
            }
        } else {
            self.send_checked(stream, hash, cut)?;
        }
        Ok(Some(len))
    }

    fn send_checked(&mut self, stream: &mut TcpStream, hash: &str, cut: impl Fn(std::io::Error) -> String) -> Result<(), String> {
        use sha2::{Digest, Sha384};
        let mut h = Sha384::new();
        let mut buf = vec![0u8; PIECE];
        let mut left = self.len as usize;
        while left > PIECE {
            self.file.read_exact(&mut buf).map_err(&cut)?;
            h.update(&buf);
            stream.write_all(&buf).map_err(&cut)?;
            left -= PIECE;
        }
        // Das letzte Stück erst senden, wenn der Hash stimmt
        self.file.read_exact(&mut buf[..left]).map_err(&cut)?;
        h.update(&buf[..left]);
        let got = hex::encode(h.finalize());
        if got != hash {
            self.damaged(hash, &got);
            return Err(format!("{DAMAGED}Blob {}.. abgebrochen", &hash[..12]));
        }
        stream.write_all(&buf[..left]).map_err(&cut)?;
        mark_good(self.stamp);
        Ok(())
    }
}

/// Sendeverfahren BBR für eine Verbindung einschalten, auf der wir viel abgeben (Linux; am System selbst ändert sich nichts).
///
/// Das übliche Verfahren (CUBIC) hält jeden Paketverlust für einen Stau und bremst. BBR misst Tempo und Laufzeit der Leitung.
/// Gemessen über eine nachgestellte Leitung mit 300 Mbit/s, 30 ms und 0,1 % Verlust: 31 gegen 167 Mbit/s auf einer Verbindung.
/// Es fängt auch nach einer Pause nicht wieder klein an und füllt die Puffer im Heimrouter weniger.
/// Fehlt es oder darf der Node es nicht einschalten (nur als root sicher), bleibt es beim Verfahren des Systems.
/// `LBRY_TCP_CC` wählt ein anderes, leer = das des Systems.
#[cfg(target_os = "linux")]
pub fn fast_send<S: std::os::fd::AsFd>(s: &S) {
    static TOLD: std::sync::Once = std::sync::Once::new();
    let name = std::env::var("LBRY_TCP_CC").unwrap_or_else(|_| "bbr".into());
    if name.is_empty() {
        return;
    }
    let r = socket2::SockRef::from(s).set_tcp_congestion(name.as_bytes());
    TOLD.call_once(|| match r {
        Ok(()) => log::info!("Sendeverfahren: {name}"),
        Err(e) => log::info!("Sendeverfahren {name} geht hier nicht ({e}), es bleibt bei dem des Systems"),
    });
}
#[cfg(not(target_os = "linux"))]
pub fn fast_send<S>(_: &S) {}

/// Den Kopf so senden, dass er mit dem Anfang des Blobs in ein Paket passt, statt ein eigenes zu belegen.
fn send_head(stream: &mut TcpStream, head: &[u8]) -> std::io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        const MORE: i32 = 0x8000; // MSG_MORE: es kommt gleich noch etwas
        const NOSIGNAL: i32 = 0x4000;
        let n = socket2::SockRef::from(&*stream).send_with_flags(head, MORE | NOSIGNAL)?;
        return stream.write_all(&head[n..]);
    }
    #[cfg(not(target_os = "linux"))]
    stream.write_all(head)
}

/// Der Platte sagen, dass gleich die ganze Datei gebraucht wird: Sie liest sie dann in einem Zug. Ohne das holte sie bei einem
/// langsamen Abnehmer viele kleine Stücke, und die Köpfe einer Festplatte sprängen ständig hin und her.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn ahead(f: &File, len: u64) {
    use std::os::fd::AsRawFd;
    extern "C" {
        fn posix_fadvise(fd: i32, off: i64, len: i64, advice: i32) -> i32;
    }
    const WILLNEED: i32 = 3;
    // SAFETY: gültiger Dateideskriptor für die Dauer des Aufrufs, es wird kein Speicher übergeben.
    unsafe {
        posix_fadvise(f.as_raw_fd(), 0, len as i64, WILLNEED);
    }
}
#[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
fn ahead(_: &File, _: u64) {}

/// Datei ohne Prüfung an die Verbindung geben. Unter Linux reicht das Betriebssystem sie selbst weiter (`sendfile`): kein
/// Kopieren durch unseren Speicher, ein einziger Aufruf. `std::io::copy` macht das für Netzverbindungen nicht (mehr), es kopiert
/// in 8-KB-Schritten. Kann das Dateisystem es nicht, geht es stückweise weiter. Rückgabe: gesendete Bytes.
fn direct(f: &File, stream: &mut TcpStream, len: u64) -> std::io::Result<u64> {
    #[allow(unused_mut)]
    let mut n = 0u64;
    #[cfg(all(any(target_os = "linux", target_os = "android"), target_pointer_width = "64"))]
    {
        use std::os::fd::AsRawFd;
        extern "C" {
            fn sendfile(out_fd: i32, in_fd: i32, offset: *mut i64, count: usize) -> isize;
        }
        while n < len {
            // SAFETY: beide Deskriptoren sind für die Dauer des Aufrufs gültig; ohne Offset-Zeiger zählt die Dateiposition.
            let r = unsafe { sendfile(stream.as_raw_fd(), f.as_raw_fd(), std::ptr::null_mut(), (len - n) as usize) };
            if r > 0 {
                n += r as u64;
                continue;
            }
            if r == 0 {
                return Ok(n); // Dateiende
            }
            let e = std::io::Error::last_os_error();
            match e.kind() {
                std::io::ErrorKind::Interrupted => {}
                std::io::ErrorKind::InvalidInput | std::io::ErrorKind::Unsupported => break,
                _ => return Err(e),
            }
        }
    }
    copy(f, stream, n, len)
}

/// Stückweise über einen Puffer senden, ab der aktuellen Dateiposition.
fn copy(mut f: &File, stream: &mut TcpStream, mut n: u64, len: u64) -> std::io::Result<u64> {
    if n >= len {
        return Ok(n);
    }
    let mut buf = vec![0u8; PIECE];
    while n < len {
        let want = (len - n).min(PIECE as u64) as usize;
        match f.read(&mut buf[..want]) {
            Ok(0) => break,
            Ok(k) => {
                stream.write_all(&buf[..k])?;
                n += k as u64;
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn dir(n: &str) -> String {
        let d = std::env::temp_dir().join(format!("deliver_{n}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.to_string_lossy().to_string()
    }

    /// Blob mit zufälligem Inhalt ablegen, der nicht wie eine Beschreibung beginnt.
    fn put(d: &str, n: usize) -> (String, Vec<u8>) {
        let mut b: Vec<u8> = (0..n).map(|_| rand::random::<u8>()).collect();
        b[0] = 1;
        let h = crate::blob::hash_hex(&b);
        std::fs::write(format!("{d}/{h}"), &b).unwrap();
        (h, b)
    }

    /// Senden und auf der anderen Seite alles bis zum Ende lesen: (Ergebnis, Kopf, Inhalt).
    fn trip(d: &str, h: &str) -> (Result<Option<u64>, String>, Option<serde_json::Value>, Vec<u8>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut c = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (mut s, _) = l.accept().unwrap();
        let r = std::thread::spawn(move || {
            let mut v = Vec::new();
            c.read_to_end(&mut v).unwrap();
            v
        });
        let out = match open_in(d, h) {
            Some(b) => b.send(&mut s, h),
            None => Ok(None),
        };
        drop(s);
        let v = r.join().unwrap();
        let end = (0..v.len()).filter(|i| v[*i] == b'}').find(|i| serde_json::from_slice::<serde_json::Value>(&v[..=*i]).is_ok());
        match end {
            Some(i) => (out, serde_json::from_slice(&v[..=i]).ok(), v[i + 1..].to_vec()),
            None => (out, None, v),
        }
    }

    #[test]
    fn erste_und_zweite_abgabe_sind_gleich() {
        let d = dir("zweimal");
        for n in [1usize, 5000, PIECE - 1, PIECE, PIECE + 1, 2 * PIECE, 3 * PIECE + 7, MAX_BLOB as usize] {
            let (h, b) = put(&d, n);
            for round in 0..3 {
                let good = open_in(&d, &h).unwrap().good;
                assert_eq!(good, round > 0, "{n} Byte, Runde {round}");
                let (r, head, body) = trip(&d, &h);
                assert_eq!(r, Ok(Some(n as u64)));
                let head = head.unwrap();
                assert_eq!(head["incoming_blob"]["length"], n as u64);
                assert_eq!(head["incoming_blob"]["blob_hash"], h.as_str());
                assert!(head["incoming_blob"].get("error").is_none());
                assert!(body == b, "{n} Byte, Runde {round}: Inhalt anders");
            }
            assert!(open_in(&d, &h).unwrap().read(&h).unwrap() == b);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Dateien ohne eigene Größe und ohne Unterstützung für `sendfile` (hier aus /proc) kommen trotzdem vollständig an.
    #[cfg(target_os = "linux")]
    #[test]
    fn dateisystem_ohne_sendfile() {
        for p in ["/proc/version", "/proc/cpuinfo", "/proc/filesystems"] {
            let want = std::fs::read(p).unwrap();
            let l = TcpListener::bind("127.0.0.1:0").unwrap();
            let mut c = TcpStream::connect(l.local_addr().unwrap()).unwrap();
            let (mut s, _) = l.accept().unwrap();
            let n = direct(&File::open(p).unwrap(), &mut s, 1 << 20).unwrap();
            drop(s);
            let mut got = Vec::new();
            c.read_to_end(&mut got).unwrap();
            assert_eq!((n as usize, got.len()), (want.len(), want.len()), "{p}");
        }
    }

    #[test]
    fn stueckweises_senden_als_ersatz() {
        let d = dir("ersatz");
        let (h, b) = put(&d, 5 * PIECE + 3);
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut c = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (mut s, _) = l.accept().unwrap();
        let mut f = File::open(format!("{d}/{h}")).unwrap();
        let r = std::thread::spawn(move || {
            let mut v = Vec::new();
            c.read_to_end(&mut v).unwrap();
            v
        });
        // die ersten 1000 Byte gingen schon hinaus, dann übernimmt der Ersatz
        let mut head = vec![0u8; 1000];
        f.read_exact(&mut head).unwrap();
        s.write_all(&head).unwrap();
        assert_eq!(copy(&f, &mut s, 1000, b.len() as u64).unwrap(), b.len() as u64);
        drop(s);
        assert!(r.join().unwrap() == b);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn beschaedigter_blob_kommt_nie_vollstaendig_an() {
        let d = dir("kaputt");
        let (h, mut b) = put(&d, MAX_BLOB as usize);
        b[700_000] ^= 1;
        std::fs::write(format!("{d}/{h}"), &b).unwrap();
        // erste Anfrage: läuft an, das letzte Stück fehlt
        let (r, _, body) = trip(&d, &h);
        assert!(r.unwrap_err().starts_with(DAMAGED));
        assert_eq!(body.len(), MAX_BLOB as usize - PIECE);
        // danach ist die Datei bekannt: sauberes „nicht da“, es geht kein Byte hinaus
        let (r, head, body) = trip(&d, &h);
        assert_eq!(r, Ok(None));
        assert!(head.is_none() && body.is_empty());
        assert!(open_in(&d, &h).unwrap().read(&h).is_none());
        // Ersatz an derselben Stelle: gilt sofort wieder
        b[700_000] ^= 1;
        let neu = format!("{d}/neu");
        std::fs::write(&neu, &b).unwrap();
        std::fs::rename(&neu, format!("{d}/{h}")).unwrap();
        let (r, _, body) = trip(&d, &h);
        assert_eq!(r, Ok(Some(MAX_BLOB)));
        assert!(body == b);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn geaenderte_datei_wird_neu_geprueft() {
        let d = dir("neu");
        let (h, mut b) = put(&d, 4 * PIECE);
        assert!(trip(&d, &h).0.is_ok() && open_in(&d, &h).unwrap().good);
        b[9] ^= 1;
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(format!("{d}/{h}"), &b).unwrap();
        assert!(!open_in(&d, &h).unwrap().good);
        assert!(trip(&d, &h).0.is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn fremde_namen_oeffnen_keine_datei() {
        let d = dir("namen");
        std::fs::create_dir_all(format!("{d}/blobs")).unwrap();
        std::fs::write(format!("{d}/geheim"), vec![7u8; 3 * PIECE]).unwrap();
        let blobs = format!("{d}/blobs");
        let long = format!("{}geheim", "../blobs/".repeat(10) + "../"); // 99 Zeichen, zeigt auf eine echte Datei
        assert!(std::path::Path::new(&format!("{blobs}/{long}")).exists());
        for n in [long.as_str(), &long[3..], "../geheim", "..", ".", "", "/etc/passwd"] {
            assert!(open_in(&blobs, n).is_none(), "{n}");
        }
        let (h, _) = put(&blobs, 100);
        assert!(open_in(&blobs, &h).is_some());
        assert!(open_in(&blobs, &h.to_uppercase()).is_none());
        assert!(open_in(&blobs, &format!("{h}/")).is_none());
        std::fs::create_dir_all(format!("{blobs}/{}", "a".repeat(96))).unwrap();
        assert!(open_in(&blobs, &"a".repeat(96)).is_none()); // ein Ordner ist kein Blob
        std::fs::write(format!("{blobs}/{}", "b".repeat(96)), b"").unwrap();
        assert!(open_in(&blobs, &"b".repeat(96)).is_none()); // leer
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn langsamer_abnehmer_und_abbruch() {
        let d = dir("langsam");
        let (h, b) = put(&d, MAX_BLOB as usize);
        for round in 0..2 {
            let l = TcpListener::bind("127.0.0.1:0").unwrap();
            let mut c = TcpStream::connect(l.local_addr().unwrap()).unwrap();
            let (mut s, _) = l.accept().unwrap();
            let _ = s.set_write_timeout(Some(std::time::Duration::from_secs(5)));
            let r = std::thread::spawn(move || {
                let (mut v, mut p) = (Vec::new(), vec![0u8; 64 * 1024]);
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(3));
                    match c.read(&mut p).unwrap() {
                        0 => return v,
                        n => v.extend_from_slice(&p[..n]),
                    }
                }
            });
            assert_eq!(open_in(&d, &h).unwrap().send(&mut s, &h), Ok(Some(MAX_BLOB)), "Runde {round}");
            drop(s);
            assert!(r.join().unwrap().ends_with(&b));
        }
        // Gegenüber legt mittendrin auf: Fehler statt Hängen
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut c = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (mut s, _) = l.accept().unwrap();
        let _ = s.set_write_timeout(Some(std::time::Duration::from_millis(400)));
        let mut p = [0u8; 1000];
        c.read_exact(&mut p[..0]).unwrap();
        // liest nichts mehr: nach der Schreibfrist ist Schluss, sofern der Blob nicht ganz in die Puffer passt
        let t = std::time::Instant::now();
        let mut failed = false;
        for _ in 0..40 {
            if open_in(&d, &h).unwrap().send(&mut s, &h).is_err() {
                failed = true;
                break;
            }
        }
        assert!(failed && t.elapsed() < std::time::Duration::from_secs(20));
        drop(c);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn neue_woche_beginnt_von_vorn() {
        let mut c = Checked { week: 5, good: HashSet::from([1, 2]), bad: HashSet::from([3]) };
        c.turn(5);
        assert_eq!((c.good.len(), c.bad.len()), (2, 1));
        c.add(3);
        assert_eq!((c.good.len(), c.bad.len()), (3, 0));
        c.turn(6);
        assert_eq!((c.good.len(), c.bad.len(), c.week), (0, 0, 6));
        // die Liste wächst nicht unbegrenzt
        (0..REMEMBER as u64 + 5).for_each(|i| c.add(i));
        assert_eq!(c.good.len(), 5);
    }
}
