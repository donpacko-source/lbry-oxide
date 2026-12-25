//! Quellcode als Git-Repo: von GitHub holen, ansehen und an `git clone` ausliefern. Ohne installiertes Git.
//!
//!  * Veröffentlicht wird ein Git-Bundle: ein kurzer Kopf mit den Zweigen und Marken, danach das gewöhnliche Pack mit dem ganzen
//!    Verlauf. Git versteht die Datei auch direkt (`git clone projekt.bundle`).
//!  * Holen: Smart-HTTP-Protokoll von Git (Fassung 0). GitHub schickt das Pack fertig, der Node setzt nur den Kopf davor.
//!  * Ausliefern: dasselbe Protokoll andersherum. Es geht immer das ganze Pack hinaus, deshalb funktioniert auch `git pull`.
//!  * Ansehen: Beim ersten Mal wird das Pack einmal gelesen und ein Verzeichnis `git/<Kennung>.idx` angelegt. Dabei sucht der Node
//!    nach privaten Schlüsseln im Verlauf, denn Veröffentlichtes lässt sich nicht zurückholen.

use crate::stats::json_str as q;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const DIR: &str = "git";
const MAX_FETCH: u64 = 4 << 30;
/// Grenzen für das Ansehen. Klonen geht darüber hinaus.
const MAX_OBJECTS: u32 = 400_000;
const MAX_OBJECT: u64 = 64 << 20;
const MAX_PACK: u64 = 1 << 30;
const MAX_REFS: usize = 20_000;
const KEEP: usize = 8;

type Oid = [u8; 20];

// ------------------------------------------------------------------ SHA-1 (von Git für Namen benutzt, nicht als Schutz)
struct Sha1 {
    h: [u32; 5],
    buf: [u8; 64],
    n: usize,
    len: u64,
}

impl Sha1 {
    fn new() -> Self {
        Sha1 { h: [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0], buf: [0; 64], n: 0, len: 0 }
    }
    fn block(h: &mut [u32; 5], b: &[u8]) {
        let mut w = [0u32; 80];
        for (i, c) in b.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b2, mut c, mut d, mut e] = *h;
        for (i, x) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b2 & c) | (!b2 & d), 0x5A827999),
                20..=39 => (b2 ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b2 & c) | (b2 & d) | (c & d), 0x8F1BBCDC),
                _ => (b2 ^ c ^ d, 0xCA62C1D6u32),
            };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*x);
            e = d;
            d = c;
            c = b2.rotate_left(30);
            b2 = a;
            a = t;
        }
        for (x, y) in h.iter_mut().zip([a, b2, c, d, e]) {
            *x = x.wrapping_add(y);
        }
    }
    fn update(&mut self, mut d: &[u8]) {
        self.len += d.len() as u64;
        if self.n > 0 {
            let k = d.len().min(64 - self.n);
            self.buf[self.n..self.n + k].copy_from_slice(&d[..k]);
            self.n += k;
            d = &d[k..];
            if self.n < 64 {
                return;
            }
            let b = self.buf;
            Self::block(&mut self.h, &b);
            self.n = 0;
        }
        let mut it = d.chunks_exact(64);
        for b in &mut it {
            Self::block(&mut self.h, b);
        }
        let r = it.remainder();
        self.buf[..r.len()].copy_from_slice(r);
        self.n = r.len();
    }
    fn finish(mut self) -> Oid {
        let bits = self.len * 8;
        self.update(&[0x80]);
        while self.n != 56 {
            self.update(&[0]);
        }
        self.update(&bits.to_be_bytes());
        let mut o = [0u8; 20];
        for (i, x) in self.h.iter().enumerate() {
            o[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes());
        }
        o
    }
}

fn oid_of(kind: u8, data: &[u8]) -> Oid {
    let mut h = Sha1::new();
    h.update(format!("{} {}\0", ["", "commit", "tree", "blob", "tag"][kind as usize], data.len()).as_bytes());
    h.update(data);
    h.finish()
}

fn parse_oid(s: &str) -> Option<Oid> {
    if s.len() != 40 || !s.is_ascii() {
        return None;
    }
    let mut o = [0u8; 20];
    hex::decode_to_slice(s, &mut o).ok().map(|_| o)
}

fn io(e: std::io::Error) -> String {
    format!("Lesen oder Schreiben: {e}")
}

// ------------------------------------------------------------------ Holen von GitHub
#[derive(Default, Clone)]
struct Job {
    on: bool,
    stop: bool,
    repo: String,
    bytes: u64,
    err: String,
    file: String,
}
static JOB: Mutex<Option<Job>> = Mutex::new(None);

fn job<T>(f: impl FnOnce(&mut Job) -> T) -> T {
    f(JOB.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Job::default))
}

pub fn job_json() -> String {
    let j = job(|j| j.clone());
    format!("{{\"ok\":true,\"on\":{},\"repo\":{},\"bytes\":{},\"err\":{},\"file\":{}}}", j.on, q(&j.repo), j.bytes, q(&j.err), q(&j.file))
}

pub fn job_stop() -> String {
    job(|j| j.stop = true);
    job_json()
}

/// Zeilen im Format von Git: vier Hex-Zeichen Länge, dann Inhalt. `None` = Trennzeichen "0000".
fn pkts(b: &[u8]) -> Vec<Option<&[u8]>> {
    let (mut v, mut i) = (Vec::new(), 0);
    while i + 4 <= b.len() {
        let Some(n) = std::str::from_utf8(&b[i..i + 4]).ok().and_then(|s| usize::from_str_radix(s, 16).ok()) else { break };
        if n < 4 {
            v.push(None);
            i += 4;
        } else if i + n <= b.len() {
            v.push(Some(&b[i + 4..i + n]));
            i += n;
        } else {
            break;
        }
    }
    v
}

fn pkt(s: &str) -> String {
    format!("{:04x}{s}", s.len() + 4)
}

fn ref_ok(r: &str) -> bool {
    r.len() < 250 && (r.starts_with("refs/heads/") || r.starts_with("refs/tags/")) && !r.ends_with("^{}") && r.bytes().all(|b| b > 0x20 && b != 0x7f && b != b'\\') && !r.contains("..")
}

/// Zweige und Marken aus der Antwort des Servers, dazu der Hauptzweig.
fn refs_of(b: &[u8]) -> Result<(Vec<(String, Oid)>, Option<String>), String> {
    let (mut v, mut head) = (Vec::new(), None);
    for l in pkts(b).into_iter().flatten() {
        let l = String::from_utf8_lossy(l);
        if l.starts_with('#') {
            continue;
        }
        if let Some(e) = l.strip_prefix("ERR ") {
            return Err(format!("Git-Server: {}", e.trim()));
        }
        let (line, caps) = l.split_once('\0').unwrap_or((&l, ""));
        if let Some(h) = caps.split_whitespace().find_map(|c| c.strip_prefix("symref=HEAD:")) {
            head = Some(h.to_string());
        }
        if let Some((o, r)) = line.trim_end().split_once(' ') {
            if let (Some(o), true) = (parse_oid(o), ref_ok(r)) {
                v.push((r.to_string(), o));
            }
        }
    }
    if v.len() > MAX_REFS {
        return Err("Das Repo hat zu viele Zweige und Marken".into());
    }
    Ok((v, head))
}

fn git_base(o: &str, r: &str) -> (String, bool) {
    match crate::relbatch::test_base() {
        Some(b) => (format!("{b}/{o}/{r}.git"), true),
        None => (format!("https://github.com/{o}/{r}.git"), false),
    }
}

fn request<'a>(url: &'a str, http: bool) -> crate::http::Request<'a> {
    let mut r = crate::http::Request::get(url);
    r.allow_http = http;
    // Nur wer sich als git meldet, bekommt von GitHub das Git-Protokoll
    r.headers.push(("User-Agent", "git/2.40 (lbry-node)".into()));
    r
}

/// Stand der Zweige und Marken, ohne etwas zu laden.
fn remote_refs(o: &str, r: &str) -> Result<(Vec<(String, Oid)>, Option<String>), String> {
    let (base, http) = git_base(o, r);
    let url = format!("{base}/info/refs?service=git-upload-pack");
    let mut rq = request(&url, http);
    rq.timeout = Duration::from_secs(60);
    rq.max_body = 32 << 20;
    let a = crate::http::send(&rq).map_err(|e| format!("GitHub antwortet nicht: {e}"))?;
    match a.head.status {
        200 => refs_of(&a.body),
        401 | 403 | 404 => Err("Projekt nicht gefunden. Es muss öffentlich sein.".into()),
        301 | 302 | 307 | 308 => Err("Das Projekt ist umgezogen. Gib die neue Adresse ein.".into()),
        s => Err(format!("GitHub antwortet mit {s}")),
    }
}

/// Aktueller Stand des Hauptzweigs bei GitHub.
pub fn remote_head(repo: &str) -> Result<String, String> {
    let (o, r) = crate::relbatch::repo_of(repo).ok_or("Projekt ungültig")?;
    let (refs, head) = remote_refs(&o, &r)?;
    let h = head.as_deref().and_then(|h| refs.iter().find(|x| x.0 == h)).or(refs.first());
    Ok(h.map(|x| hex::encode(x.1)).unwrap_or_default())
}

/// Kopf eines Bundles. HEAD steht zuerst, damit ein Klon den Hauptzweig findet.
fn bundle_head(refs: &[(String, Oid)], head: Option<&str>) -> String {
    let mut t = String::from("# v2 git bundle\n");
    if let Some((_, o)) = head.and_then(|h| refs.iter().find(|r| r.0 == h)) {
        t.push_str(&format!("{} HEAD\n", hex::encode(o)));
    }
    for (r, o) in refs {
        t.push_str(&format!("{} {r}\n", hex::encode(o)));
    }
    t.push('\n');
    t
}

fn fetch(o: &str, r: &str, to: &str) -> Result<(), String> {
    let (refs, head) = remote_refs(o, r)?;
    if refs.is_empty() {
        return Err("Das Repo ist leer".into());
    }
    let (base, http) = git_base(o, r);
    let url = format!("{base}/git-upload-pack");
    let wants: HashSet<Oid> = refs.iter().map(|x| x.1).collect();
    let mut body = String::new();
    for (i, w) in wants.iter().enumerate() {
        body.push_str(&pkt(&format!("want {}{}\n", hex::encode(w), if i == 0 { " ofs-delta no-progress agent=git/2.40" } else { "" })));
    }
    body.push_str("0000");
    body.push_str(&pkt("done\n"));
    let mut rq = request(&url, http);
    rq.method = "POST";
    rq.headers.push(("Content-Type", "application/x-git-upload-pack-request".into()));
    rq.headers.push(("Accept", "application/x-git-upload-pack-result".into()));
    rq.body = body.into_bytes();
    rq.timeout = Duration::from_secs(4 * 3600);
    rq.max_body = MAX_FETCH;
    let mut f = BufWriter::new(File::create(to).map_err(io)?);
    f.write_all(bundle_head(&refs, head.as_deref()).as_bytes()).map_err(io)?;
    // Erst "0008NAK\n", danach das Pack. Seine letzten 20 Bytes sind die Prüfsumme über alles davor.
    let (mut lead, mut sum, mut tail, mut n, mut checked) = (Vec::<u8>::new(), Sha1::new(), Vec::<u8>::new(), 0u64, 0u64);
    let a = crate::http::send_stream(&rq, None, &mut |mut b: &[u8]| {
        if lead.len() < 12 {
            let k = b.len().min(12 - lead.len());
            lead.extend_from_slice(&b[..k]);
            b = &b[k..];
            if lead.len() < 12 {
                return Ok(true);
            }
            if &lead[..] != b"0008NAK\nPACK" {
                return Err(format!("Unerwartete Antwort: {}", String::from_utf8_lossy(&lead)));
            }
            tail.extend_from_slice(b"PACK");
        }
        n += b.len() as u64;
        tail.extend_from_slice(b);
        if tail.len() > 20 {
            let k = tail.len() - 20;
            sum.update(&tail[..k]);
            f.write_all(&tail[..k]).map_err(io)?;
            tail.drain(..k);
        }
        if n > checked + (8 << 20) {
            checked = n;
            if crate::studio::free_space().map(|x| x < 1_000_000_000).unwrap_or(false) {
                return Err("Zu wenig freier Speicherplatz auf dem Node".into());
            }
        }
        if job(|j| {
            j.bytes = n;
            j.stop
        }) {
            return Err("Abgebrochen".into());
        }
        Ok(true)
    })
    .map_err(|e| e.to_string())?;
    if a.status != 200 {
        return Err(format!("GitHub antwortet mit {}", a.status));
    }
    if tail.len() != 20 || sum.finish()[..] != tail[..] {
        return Err("Das Repo kam unvollständig an. Versuche es noch einmal.".into());
    }
    f.write_all(&tail).map_err(io)?;
    f.flush().map_err(io)
}

/// Repo im Hintergrund holen. Das Ergebnis liegt danach bei den Dateien auf dem Node.
pub fn start(repo: &str) -> Result<String, String> {
    let (o, r) = crate::relbatch::repo_of(repo).ok_or("Gib das Projekt als name/projekt ein, zum Beispiel lbryio/lbcd")?;
    if job(|j| {
        let was = j.on;
        if !was {
            *j = Job { on: true, repo: format!("{o}/{r}"), ..Job::default() };
        }
        was
    }) {
        return Err("Es wird schon ein Repo geholt".into());
    }
    crate::thr::spawn(move || {
        let d = crate::upload_run::Dirs::default();
        let _ = std::fs::create_dir_all(&d.uploads);
        let part = format!("{}/{r}-source.bundle.part", d.uploads);
        let res = std::panic::catch_unwind(|| fetch(&o, &r, &part)).unwrap_or_else(|_| Err("Unerwarteter Fehler".into())).and_then(|_| {
            let name = crate::upload_run::free_name(&d.uploads, &format!("{r}-source-{}.bundle", day(crate::stats::now())));
            std::fs::rename(&part, format!("{}/{name}", d.uploads)).map_err(io).map(|_| name)
        });
        let _ = std::fs::remove_file(&part);
        job(|j| {
            j.on = false;
            match res {
                Ok(n) => j.file = n,
                Err(e) => j.err = e,
            }
        });
    });
    Ok(job_json())
}

/// JJJJMMTT
fn day(t: u64) -> String {
    let z = (t / 86_400) as i64 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{}{m:02}{:02}", yoe + era * 400 + (m <= 2) as i64, doy - (153 * mp + 2) / 5 + 1)
}

// ------------------------------------------------------------------ Bundle und Pack lesen
#[derive(Clone)]
struct Head {
    refs: Vec<(String, Oid)>,
    head: Option<Oid>,
    /// Ab hier beginnt das Pack.
    pack: u64,
    size: u64,
}

fn read_head(path: &str) -> Result<Head, String> {
    let mut f = BufReader::new(File::open(path).map_err(io)?);
    let size = f.get_ref().metadata().map_err(io)?.len();
    let (mut pos, mut refs, mut head, mut first) = (0u64, Vec::new(), None, true);
    loop {
        let mut l = Vec::new();
        let n = (&mut f).take(4096).read_until(b'\n', &mut l).map_err(io)?;
        pos += n as u64;
        if n == 0 || l.last() != Some(&b'\n') {
            return Err("Das ist kein Git-Bundle".into());
        }
        let l = String::from_utf8_lossy(&l[..n - 1]).into_owned();
        if first {
            if l != "# v2 git bundle" {
                return Err("Das ist kein Git-Bundle (Fassung 2)".into());
            }
            first = false;
        } else if l.is_empty() {
            break;
        } else if l.starts_with('-') {
            return Err("Dieses Bundle enthält nur einen Teil des Verlaufs. Erzeuge es mit --all.".into());
        } else if let Some((o, r)) = l.split_once(' ') {
            let o = parse_oid(o).ok_or("Bundle beschädigt")?;
            if r == "HEAD" {
                head = Some(o);
            } else if ref_ok(r) {
                refs.push((r.to_string(), o));
            }
            if refs.len() > MAX_REFS {
                return Err("Das Repo hat zu viele Zweige und Marken".into());
            }
        }
    }
    let mut m = [0u8; 4];
    f.read_exact(&mut m).map_err(io)?;
    if &m != b"PACK" || refs.is_empty() {
        return Err("Bundle beschädigt".into());
    }
    Ok(Head { refs, head, pack: pos, size })
}

impl Head {
    /// Hauptzweig: der Zweig, auf den HEAD zeigt, sonst main, master oder der erste.
    fn main(&self) -> Option<&(String, Oid)> {
        let b = |n: &str| self.refs.iter().find(|r| r.0 == n && self.head.map(|h| h == r.1).unwrap_or(true));
        b("refs/heads/main")
            .or_else(|| b("refs/heads/master"))
            .or_else(|| self.refs.iter().find(|r| r.0.starts_with("refs/heads/") && Some(r.1) == self.head))
            .or_else(|| self.refs.iter().find(|r| r.0.starts_with("refs/heads/")))
            .or_else(|| self.refs.first())
    }
}

/// Kopf eines Objekts: Art, Größe, bei Unterschieden die Grundlage.
enum Base {
    None,
    At(u64),
    Id(Oid),
}

fn byte(f: &mut impl Read, n: &mut u64) -> Result<u8, String> {
    let mut b = [0u8; 1];
    f.read_exact(&mut b).map_err(io)?;
    *n += 1;
    Ok(b[0])
}

fn obj_head(f: &mut impl Read, at: u64) -> Result<(u8, u64, Base, u64), String> {
    let mut n = 0;
    let mut c = byte(f, &mut n)?;
    let (kind, mut size, mut sh) = ((c >> 4) & 7, (c & 15) as u64, 4);
    while c & 0x80 != 0 {
        c = byte(f, &mut n)?;
        if sh > 56 {
            return Err("Pack beschädigt".into());
        }
        size |= ((c & 0x7f) as u64) << sh;
        sh += 7;
    }
    let base = match kind {
        1..=4 => Base::None,
        6 => {
            c = byte(f, &mut n)?;
            let mut o = (c & 0x7f) as u64;
            while c & 0x80 != 0 {
                c = byte(f, &mut n)?;
                o = o.checked_add(1).and_then(|x| x.checked_mul(128)).ok_or("Pack beschädigt")? | (c & 0x7f) as u64;
            }
            Base::At(at.checked_sub(o).filter(|x| *x < at).ok_or("Pack beschädigt")?)
        }
        7 => {
            let mut o = [0u8; 20];
            f.read_exact(&mut o).map_err(io)?;
            n += 20;
            Base::Id(o)
        }
        _ => return Err("Pack beschädigt".into()),
    };
    if size > MAX_OBJECT {
        return Err("Das Repo enthält sehr große Dateien und lässt sich nur klonen, nicht ansehen".into());
    }
    Ok((kind, size, base, n))
}

fn inflate(f: &mut impl BufRead, size: u64) -> Result<(Vec<u8>, u64), String> {
    let mut d = flate2::bufread::ZlibDecoder::new(f);
    let mut v = Vec::with_capacity(size.min(1 << 20) as usize);
    (&mut d).take(size + 1).read_to_end(&mut v).map_err(|_| "Pack beschädigt".to_string())?;
    if v.len() as u64 != size {
        return Err("Pack beschädigt".into());
    }
    Ok((v, d.total_in()))
}

fn delta(base: &[u8], d: &[u8]) -> Result<Vec<u8>, String> {
    const E: &str = "Pack beschädigt";
    let mut i = 0usize;
    let num = |i: &mut usize| -> Result<u64, String> {
        let (mut v, mut s) = (0u64, 0);
        loop {
            let c = *d.get(*i).ok_or(E)?;
            *i += 1;
            if s > 56 {
                return Err(E.into());
            }
            v |= ((c & 0x7f) as u64) << s;
            s += 7;
            if c & 0x80 == 0 {
                return Ok(v);
            }
        }
    };
    let (src, dst) = (num(&mut i)?, num(&mut i)?);
    if src != base.len() as u64 || dst > MAX_OBJECT {
        return Err(E.into());
    }
    let mut o = Vec::with_capacity(dst as usize);
    while i < d.len() {
        let c = d[i];
        i += 1;
        if c & 0x80 != 0 {
            let (mut off, mut len) = (0usize, 0usize);
            for k in 0..7 {
                if c & (1 << k) != 0 {
                    let x = *d.get(i).ok_or(E)? as usize;
                    i += 1;
                    if k < 4 {
                        off |= x << (8 * k);
                    } else {
                        len |= x << (8 * (k - 4));
                    }
                }
            }
            if len == 0 {
                len = 0x10000;
            }
            o.extend_from_slice(off.checked_add(len).and_then(|e| base.get(off..e)).ok_or(E)?);
        } else if c != 0 {
            o.extend_from_slice(d.get(i..i + c as usize).ok_or(E)?);
            i += c as usize;
        } else {
            return Err(E.into());
        }
        if o.len() as u64 > dst {
            return Err(E.into());
        }
    }
    if o.len() as u64 != dst {
        return Err(E.into());
    }
    Ok(o)
}

/// Sieht das nach einem geheimen Schlüssel aus? Nur eindeutige Muster.
fn secret(d: &[u8]) -> Option<&'static str> {
    if d.len() > 2 << 20 || d.iter().take(8000).any(|b| *b == 0) {
        return None;
    }
    let t = String::from_utf8_lossy(d);
    let long = |p: &str, n: usize| {
        t.match_indices(p).any(|(i, _)| {
            let r = &t.as_bytes()[i + p.len()..];
            r.len() >= n && r[..n].iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_') && (i == 0 || !t.as_bytes()[i - 1].is_ascii_alphanumeric())
        })
    };
    if t.match_indices("-----BEGIN ").any(|(i, _)| {
        let r: String = t[i + 11..].chars().take(400).collect();
        // Ein echter Schlüssel hat unter der Kopfzeile Daten, ein Beispiel im Fließtext nicht
        r.split_once("PRIVATE KEY-----").map(|(a, b)| a.len() < 20 && b.trim_start_matches(['\\', 'n', '\r', '\n', ' ']).bytes().take(40).filter(|c| c.is_ascii_alphanumeric() || b"+/=".contains(c)).count() >= 40).unwrap_or(false)
    }) {
        return Some("privater Schlüssel");
    }
    if long("ghp_", 36) || long("github_pat_", 40) || long("gho_", 36) {
        return Some("GitHub-Zugang");
    }
    if long("AKIA", 16) {
        return Some("Amazon-Zugang");
    }
    if long("xoxb-", 10) || long("sk_live_", 20) {
        return Some("Zugangsschlüssel");
    }
    None
}

struct Repo {
    path: String,
    head: Head,
    /// (Name, Stelle im Pack), nach Namen sortiert
    idx: Vec<(Oid, u64)>,
    /// (Art, Name des Objekts)
    found: Vec<(String, Oid)>,
}

#[derive(Default, Clone)]
struct Build {
    key: String,
    done: u64,
    total: u64,
    err: String,
}
static BUILD: Mutex<Option<Build>> = Mutex::new(None);
static OPEN: Mutex<Option<(String, Arc<Repo>, u64)>> = Mutex::new(None);

/// Alle Objekte einmal lesen und benennen. `on(fertig, gesamt)`.
fn index(path: &str, head: &Head, on: &mut dyn FnMut(u64, u64)) -> Result<(Vec<(Oid, u64)>, Vec<(String, Oid)>), String> {
    if head.size - head.pack > MAX_PACK {
        return Err("Das Repo ist zu groß zum Ansehen. Klonen geht trotzdem.".into());
    }
    let mut f = BufReader::with_capacity(256 * 1024, File::open(path).map_err(io)?);
    f.seek(SeekFrom::Start(head.pack)).map_err(io)?;
    let mut h = [0u8; 12];
    f.read_exact(&mut h).map_err(io)?;
    let n = u32::from_be_bytes([h[8], h[9], h[10], h[11]]);
    if &h[..4] != b"PACK" || !matches!(h[7], 2 | 3) {
        return Err("Pack beschädigt".into());
    }
    if n > MAX_OBJECTS {
        return Err("Das Repo ist zu groß zum Ansehen. Klonen geht trotzdem.".into());
    }
    let mut out: Vec<(Oid, u64)> = Vec::with_capacity(n as usize);
    let mut found = Vec::new();
    let mut by_at: HashMap<u64, Vec<u64>> = HashMap::new();
    let mut by_id: HashMap<Oid, Vec<u64>> = HashMap::new();
    let mut plain: Vec<u64> = Vec::new();
    let mut at = head.pack + 12;
    let mut look = |k: u8, d: &[u8], o: Oid| {
        if k == 3 && found.len() < 50 {
            if let Some(w) = secret(d) {
                found.push((w.to_string(), o));
            }
        }
    };
    for i in 0..n as u64 {
        let (kind, size, base, hn) = obj_head(&mut f, at)?;
        let (d, used) = inflate(&mut f, size)?;
        match base {
            Base::None => {
                let o = oid_of(kind, &d);
                look(kind, &d, o);
                out.push((o, at));
                plain.push(at);
            }
            Base::At(b) => by_at.entry(b).or_default().push(at),
            Base::Id(b) => by_id.entry(b).or_default().push(at),
        }
        at += hn + used;
        if i % 500 == 0 {
            on(i, 2 * n as u64);
        }
    }
    // Von den vollständigen Objekten aus alle Unterschiede auflösen, Zweig für Zweig
    let names: HashMap<u64, Oid> = out.iter().map(|x| (x.1, x.0)).collect();
    let mut done = n as u64;
    for p in plain {
        let id = names[&p];
        if !by_at.contains_key(&p) && !by_id.contains_key(&id) {
            continue;
        }
        f.seek(SeekFrom::Start(p)).map_err(io)?;
        let (kind, size, _, _) = obj_head(&mut f, p)?;
        let root = Arc::new(inflate(&mut f, size)?.0);
        let mut stack: Vec<(u64, Arc<Vec<u8>>)> = Vec::new();
        let mut kids = |at: u64, id: &Oid, d: &Arc<Vec<u8>>, stack: &mut Vec<(u64, Arc<Vec<u8>>)>| {
            for c in by_at.remove(&at).into_iter().flatten().chain(by_id.remove(id).into_iter().flatten()) {
                stack.push((c, d.clone()));
            }
        };
        kids(p, &id, &root, &mut stack);
        while let Some((c, base)) = stack.pop() {
            f.seek(SeekFrom::Start(c)).map_err(io)?;
            let (_, size, _, _) = obj_head(&mut f, c)?;
            let d = Arc::new(delta(&base, &inflate(&mut f, size)?.0)?);
            let o = oid_of(kind, &d);
            look(kind, &d, o);
            out.push((o, c));
            kids(c, &o, &d, &mut stack);
            done += 1;
            if done % 500 == 0 {
                on(done, 2 * n as u64);
            }
        }
    }
    if out.len() != n as usize {
        return Err("Dem Repo fehlen Teile. Erzeuge das Bundle mit --all.".into());
    }
    out.sort_unstable();
    Ok((out, found))
}

fn save_idx(p: &str, idx: &[(Oid, u64)], found: &[(String, Oid)]) -> Result<(), String> {
    let tmp = format!("{p}.tmp");
    let mut f = BufWriter::new(File::create(&tmp).map_err(io)?);
    let t = found.iter().map(|(a, o)| format!("{a}\t{}\n", hex::encode(o))).collect::<String>();
    f.write_all(b"LGI1").and_then(|_| f.write_all(&(t.len() as u32).to_le_bytes())).and_then(|_| f.write_all(t.as_bytes())).map_err(io)?;
    for (o, a) in idx {
        f.write_all(o).and_then(|_| f.write_all(&a.to_le_bytes())).map_err(io)?;
    }
    f.flush().map_err(io)?;
    std::fs::rename(tmp, p).map_err(io)
}

fn load_idx(p: &str) -> Option<(Vec<(Oid, u64)>, Vec<(String, Oid)>)> {
    let b = std::fs::read(p).ok()?;
    let n = u32::from_le_bytes(b.get(4..8)?.try_into().ok()?) as usize;
    let (t, r) = (std::str::from_utf8(b.get(8..8 + n)?).ok()?, b.get(8 + n..)?);
    if &b[..4] != b"LGI1" || r.len() % 28 != 0 || r.is_empty() {
        return None;
    }
    let idx = r.chunks_exact(28).map(|c| (c[..20].try_into().unwrap(), u64::from_le_bytes(c[20..].try_into().unwrap()))).collect();
    Some((idx, t.lines().filter_map(|l| l.split_once('\t').and_then(|(a, o)| Some((a.to_string(), parse_oid(o)?)))).collect()))
}

/// Wo liegt das Bundle? Entweder eine Datei auf dem Node oder ein fertig geladener Stream.
fn locate(sd: &str, file: &str) -> Result<(String, String), String> {
    let _ = std::fs::create_dir_all(DIR);
    if !file.is_empty() {
        let n = crate::upload_run::safe_upload_name(file)?;
        let p = format!("{}/{n}", crate::upload_run::Dirs::default().uploads);
        let m = std::fs::metadata(&p).map_err(|_| "Datei nicht gefunden".to_string())?;
        let t = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_nanos()).unwrap_or(0);
        return Ok((hex::encode(&crate::claim::sha256(format!("{n}|{}|{t}", m.len()).as_bytes())[..16]), p));
    }
    let sd = sd.trim().to_ascii_lowercase();
    if !crate::streams::is_hash(&sd) {
        return Err("Hash muss 96 Hex-Zeichen haben".into());
    }
    let p = format!("{DIR}/{sd}.bundle");
    if !std::path::Path::new(&p).exists() {
        if !crate::streams::info(&sd).map(|i| i.complete()).unwrap_or(false) {
            return Err("Der Quellcode ist noch nicht ganz geladen".into());
        }
        let tmp = format!("{p}.{}.tmp", std::process::id());
        crate::blobex::assemble_sd(&sd, &tmp).map_err(|e| format!("Zusammenbauen fehlgeschlagen: {e}"))?;
        std::fs::rename(&tmp, &p).map_err(io)?;
        tidy(&sd);
    } else if let Ok(f) = File::options().append(true).open(&p) {
        let _ = f.set_modified(std::time::SystemTime::now()); // zuletzt benutzt
    }
    Ok((sd, p))
}

/// Höchstens `KEEP` zusammengesetzte Repos aufheben, die zuletzt benutzten. Der Stream selbst bleibt auf dem Node.
fn tidy(keep: &str) {
    let mut v: Vec<(std::time::SystemTime, String)> = std::fs::read_dir(DIR).into_iter().flatten().flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.file_name().into_string().ok()?))).collect();
    v.sort_by(|a, b| b.cmp(a));
    for ext in [".bundle", ".idx"] {
        for (_, n) in v.iter().filter(|x| x.1.ends_with(ext) && !x.1.starts_with(keep)).skip(KEEP) {
            let _ = std::fs::remove_file(format!("{DIR}/{n}"));
        }
    }
}

/// Repo öffnen. `Ok(None)`: Das Verzeichnis wird gerade gebaut, siehe `building`.
fn open(sd: &str, file: &str) -> Result<Option<Arc<Repo>>, String> {
    let (key, path) = locate(sd, file)?;
    let now = crate::stats::now();
    if let Some(x) = OPEN.lock().unwrap_or_else(|e| e.into_inner()).as_mut().filter(|x| x.0 == key) {
        x.2 = now;
        return Ok(Some(x.1.clone()));
    }
    let head = read_head(&path)?;
    let ip = format!("{DIR}/{key}.idx");
    if let Some((idx, found)) = load_idx(&ip) {
        let r = Arc::new(Repo { path, head, idx, found });
        let first = OPEN.lock().unwrap_or_else(|e| e.into_inner()).replace((key, r.clone(), now)).is_none();
        if first {
            // Nach 5 Minuten Ruhe aus dem Arbeitsspeicher nehmen
            crate::thr::spawn(|| loop {
                std::thread::sleep(Duration::from_secs(60));
                let mut g = OPEN.lock().unwrap_or_else(|e| e.into_inner());
                if g.as_ref().map(|x| x.2 + 300 < crate::stats::now()).unwrap_or(true) {
                    *g = None;
                    return;
                }
            });
        }
        return Ok(Some(r));
    }
    let mut g = BUILD.lock().unwrap_or_else(|e| e.into_inner());
    match g.as_ref() {
        Some(b) if b.key == key && !b.err.is_empty() => {
            let e = b.err.clone();
            *g = None;
            return Err(e);
        }
        Some(b) if b.err.is_empty() && b.key == key => return Ok(None),
        Some(b) if b.err.is_empty() => return Err("Der Node liest gerade ein anderes Repo ein. Versuche es gleich noch einmal.".into()),
        _ => {}
    }
    *g = Some(Build { key: key.clone(), ..Build::default() });
    drop(g);
    crate::thr::spawn(move || {
        let set = |f: &dyn Fn(&mut Build)| {
            if let Some(b) = BUILD.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                f(b)
            }
        };
        let r = std::panic::catch_unwind(|| index(&path, &head, &mut |a, b| set(&|x| (x.done, x.total) = (a, b)))).unwrap_or_else(|_| Err("Unerwarteter Fehler".into())).and_then(|(i, f)| save_idx(&ip, &i, &f));
        match r {
            Ok(()) => *BUILD.lock().unwrap_or_else(|e| e.into_inner()) = None,
            Err(e) => set(&|x| x.err = e.clone()),
        }
    });
    Ok(None)
}

fn building() -> String {
    let b = BUILD.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default();
    format!("{{\"ok\":true,\"building\":true,\"done\":{},\"total\":{}}}", b.done, b.total)
}

impl Repo {
    fn at(&self, o: &Oid) -> Option<u64> {
        self.idx.binary_search_by(|x| x.0.cmp(o)).ok().map(|i| self.idx[i].1)
    }
    fn obj(&self, o: &Oid) -> Result<(u8, Vec<u8>), String> {
        let mut at = self.at(o).ok_or("Objekt fehlt im Repo")?;
        let mut f = BufReader::new(File::open(&self.path).map_err(io)?);
        let mut ds: Vec<Vec<u8>> = Vec::new();
        loop {
            f.seek(SeekFrom::Start(at)).map_err(io)?;
            let (kind, size, base, _) = obj_head(&mut f, at)?;
            let d = inflate(&mut f, size)?.0;
            at = match base {
                Base::None => {
                    let mut b = d;
                    while let Some(x) = ds.pop() {
                        b = delta(&b, &x)?;
                    }
                    return Ok((kind, b));
                }
                Base::At(a) => a,
                Base::Id(i) => self.at(&i).ok_or("Objekt fehlt im Repo")?,
            };
            ds.push(d);
            if ds.len() > 5000 {
                return Err("Pack beschädigt".into());
            }
        }
    }
    /// Zweig, Marke oder Kennung zum Commit auflösen.
    fn commit(&self, r: &str) -> Result<Oid, String> {
        let mut o = if r.is_empty() {
            self.head.main().map(|x| x.1)
        } else {
            self.head.refs.iter().find(|x| x.0 == r).map(|x| x.1).or_else(|| parse_oid(r))
        }
        .ok_or("Diesen Zweig gibt es nicht")?;
        for _ in 0..5 {
            let (k, d) = self.obj(&o)?;
            match k {
                1 => return Ok(o),
                4 => o = field(&d, "object").and_then(|x| parse_oid(&x)).ok_or("Marke nicht lesbar")?,
                _ => break,
            }
        }
        Err("Diese Marke zeigt auf keinen Stand".into())
    }
    fn info(&self, o: &Oid) -> Result<Commit, String> {
        let (k, d) = self.obj(o)?;
        if k != 1 {
            return Err("Kein Commit".into());
        }
        Ok(Commit::parse(&d))
    }
    fn tree(&self, o: &Oid) -> Result<Vec<(bool, u32, String, Oid)>, String> {
        let (k, d) = self.obj(o)?;
        let (mut v, mut i) = (Vec::new(), 0);
        if k != 2 {
            return Err("Kein Ordner".into());
        }
        while i < d.len() {
            let e = i + d[i..].iter().position(|b| *b == 0).ok_or("Pack beschädigt")?;
            let l = String::from_utf8_lossy(&d[i..e]).into_owned();
            let (m, n) = l.split_once(' ').ok_or("Pack beschädigt")?;
            let o: Oid = d.get(e + 1..e + 21).ok_or("Pack beschädigt")?.try_into().unwrap();
            let m = u32::from_str_radix(m, 8).unwrap_or(0);
            v.push((m & 0o170000 == 0o040000, m, n.to_string(), o));
            i = e + 21;
        }
        Ok(v)
    }
    /// Objekt unter einem Pfad: (Ordner?, Name)
    fn find(&self, c: &Oid, path: &str) -> Result<(bool, Oid), String> {
        let mut cur = (true, self.info(c)?.tree);
        for p in path.split('/').filter(|p| !p.is_empty()) {
            if !cur.0 {
                return Err("Pfad nicht gefunden".into());
            }
            cur = self.tree(&cur.1)?.into_iter().find(|e| e.2 == p).map(|e| (e.0, e.3)).ok_or("Pfad nicht gefunden")?;
        }
        Ok(cur)
    }
}

fn field(d: &[u8], k: &str) -> Option<String> {
    let t = String::from_utf8_lossy(d);
    let r = t.split("\n\n").next()?.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(' ').map(String::from));
    r
}

#[derive(Default)]
struct Commit {
    tree: Oid,
    parents: Vec<Oid>,
    author: String,
    time: u64,
    subject: String,
    body: String,
}

impl Commit {
    fn parse(d: &[u8]) -> Commit {
        let t = String::from_utf8_lossy(d);
        let (h, msg) = t.split_once("\n\n").unwrap_or((&t, ""));
        let mut c = Commit::default();
        for l in h.lines() {
            match l.split_once(' ') {
                Some(("tree", x)) => c.tree = parse_oid(x).unwrap_or_default(),
                Some(("parent", x)) => c.parents.extend(parse_oid(x)),
                // Nur der Name. Die Mail-Adresse steht im Repo, muss aber nicht auf der Seite stehen.
                Some(("author", x)) => c.author = x.split(" <").next().unwrap_or("").chars().take(80).collect(),
                Some(("committer", x)) => c.time = x.rsplit("> ").next().and_then(|y| y.split(' ').next()).and_then(|y| y.parse().ok()).unwrap_or(0),
                _ => {}
            }
        }
        let (s, b) = msg.trim().split_once('\n').unwrap_or((msg.trim(), ""));
        c.subject = s.chars().take(200).collect();
        c.body = b.trim().chars().take(4000).collect();
        c
    }
    fn json(&self, o: &Oid) -> String {
        format!("{{\"id\":\"{}\",\"author\":{},\"time\":{},\"subject\":{},\"body\":{}}}", hex::encode(o), q(&self.author), self.time, q(&self.subject), q(&self.body))
    }
}

// ------------------------------------------------------------------ Abfragen der Oberfläche
/// `what`: info, tree, blob, log
pub fn ask(what: &str, sd: &str, file: &str, r: &str, path: &str, skip: usize) -> Result<String, String> {
    let Some(g) = open(sd, file)? else { return Ok(building()) };
    if what == "info" {
        let c = g.commit("")?;
        let refs: Vec<String> = g.head.refs.iter().rev().take(300).map(|x| q(&x.0)).collect();
        let found: Vec<String> = g.found.iter().map(|x| format!("{{\"kind\":{},\"id\":\"{}\"}}", q(&x.0), hex::encode(x.1))).collect();
        let main = g.head.main().map(|x| x.0.clone()).unwrap_or_default();
        return Ok(format!("{{\"ok\":true,\"main\":{},\"refs\":[{}],\"nrefs\":{},\"objects\":{},\"size\":{},\"head\":{},\"found\":[{}]}}", q(&main), refs.join(","), g.head.refs.len(), g.idx.len(), g.head.size, g.info(&c)?.json(&c), found.join(",")));
    }
    let c = g.commit(r)?;
    match what {
        "tree" => {
            let (dir, o) = g.find(&c, path)?;
            if !dir {
                return Err("Kein Ordner".into());
            }
            let mut v = g.tree(&o)?;
            v.sort_by(|a, b| b.0.cmp(&a.0).then(a.2.to_lowercase().cmp(&b.2.to_lowercase())));
            let e: Vec<String> = v.iter().take(3000).map(|e| format!("{{\"name\":{},\"dir\":{},\"link\":{}}}", q(&e.2), e.0, matches!(e.1 & 0o170000, 0o120000 | 0o160000))).collect();
            Ok(format!("{{\"ok\":true,\"commit\":{},\"entries\":[{}]}}", g.info(&c)?.json(&c), e.join(",")))
        }
        "blob" => {
            let (dir, o) = g.find(&c, path)?;
            let (k, d) = g.obj(&o)?;
            if dir || k != 3 {
                return Err("Keine Datei".into());
            }
            let text = std::str::from_utf8(&d).ok().filter(|t| t.len() <= 2 << 20 && !t.contains('\0'));
            Ok(format!("{{\"ok\":true,\"size\":{},\"text\":{}}}", d.len(), text.map(q).unwrap_or("null".into())))
        }
        "log" => {
            let (mut heap, mut seen, mut out, mut n) = (BinaryHeap::new(), HashSet::new(), Vec::new(), 0usize);
            heap.push((g.info(&c)?.time, c));
            seen.insert(c);
            while let Some((_, o)) = heap.pop() {
                let i = g.info(&o)?;
                for p in &i.parents {
                    if seen.insert(*p) {
                        if let Ok(x) = g.info(p) {
                            heap.push((x.time, *p));
                        }
                    }
                }
                n += 1;
                if n > skip {
                    out.push(i.json(&o));
                }
                if out.len() >= 40 || n > 20_000 {
                    break;
                }
            }
            Ok(format!("{{\"ok\":true,\"more\":{},\"items\":[{}]}}", !heap.is_empty(), out.join(",")))
        }
        _ => Err("Unbekannte Anfrage".into()),
    }
}

/// Eine Datei aus dem Repo, unverändert.
pub fn raw(sd: &str, file: &str, r: &str, path: &str) -> Result<Vec<u8>, String> {
    let g = open(sd, file)?.ok_or("Das Repo wird noch eingelesen")?;
    let (dir, o) = g.find(&g.commit(r)?, path)?;
    if dir {
        return Err("Keine Datei".into());
    }
    g.obj(&o).map(|x| x.1)
}

// ------------------------------------------------------------------ git clone
const NAMES: &str = "git/names.tsv";
static NLOCK: Mutex<()> = Mutex::new(());

fn part(s: &str) -> String {
    let t = crate::publish::slug(s);
    if t.is_empty() { hex::encode(&crate::claim::sha256(s.as_bytes())[..6]) } else { t }
}

/// Kurze Adresse merken: `/git/<kanal>/<projekt>`. Bei einer neueren Fassung zeigt dieselbe Adresse auf sie, so klappt `git pull`.
pub fn name(channel: &str, cid: &str, project: &str, sd: &str) -> Result<String, String> {
    if !crate::streams::is_hash(sd) || !crate::subs::is_hex40(cid) || project.trim().is_empty() {
        return Err("Angaben fehlen".into());
    }
    let _g = NLOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = std::fs::create_dir_all(DIR);
    let mut v: Vec<Vec<String>> = std::fs::read_to_string(NAMES).unwrap_or_default().lines().map(|l| l.split('\t').map(String::from).collect()).filter(|r: &Vec<String>| r.len() == 3).collect();
    let mut ch = part(channel);
    // Zwei Kanäle können gleich heißen: Der zweite bekommt seine Kennung dazu
    if v.iter().any(|r| r[0].split('/').next() == Some(&ch) && r[1] != cid) {
        ch = format!("{ch}-{}", &cid[..6]);
    }
    let n = format!("{ch}/{}", part(project));
    v.retain(|r| r[0] != n);
    v.push(vec![n.clone(), cid.to_string(), sd.to_ascii_lowercase()]);
    let k = v.len().saturating_sub(500);
    let t: String = v[k..].iter().map(|r| r.join("\t") + "\n").collect();
    std::fs::write(format!("{NAMES}.tmp"), t).and_then(|_| std::fs::rename(format!("{NAMES}.tmp"), NAMES)).map_err(io)?;
    Ok(format!("{{\"ok\":true,\"path\":{}}}", q(&format!("/git/{n}"))))
}

/// "/git/kanal/projekt[.git]/rest" -> (SD-Hash, rest)
fn route(path: &str) -> Option<(String, String)> {
    let mut p = path.strip_prefix("/git/")?.splitn(3, '/');
    let n = format!("{}/{}", p.next()?, p.next()?.trim_end_matches(".git"));
    let rest = p.next()?.to_string();
    let _g = NLOCK.lock().unwrap_or_else(|e| e.into_inner());
    let sd = std::fs::read_to_string(NAMES).ok()?.lines().find_map(|l| l.strip_prefix(&n)?.strip_prefix('\t')?.split('\t').nth(1).map(String::from))?;
    Some((sd, rest))
}

fn answer(s: &mut impl Write, code: &str, ctype: &str, len: u64) -> std::io::Result<()> {
    write!(s, "HTTP/1.1 {code}\r\nContent-Type: {ctype}\r\nContent-Length: {len}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n")
}

/// Anfragen von `git`. `body` ist die (entpackte) Anfrage.
pub fn serve(s: &mut impl Write, method: &str, path: &str, body: &[u8]) {
    let bare = path.split('?').next().unwrap_or("");
    let fail = |s: &mut _, code: &str, t: &str| {
        let _ = answer(s, code, "text/plain; charset=utf-8", t.len() as u64).and_then(|_| Write::write_all(s, t.as_bytes()));
    };
    let Some((sd, rest)) = route(bare) else { return fail(s, "404 Not Found", "Repo nicht gefunden. Oeffne zuerst den Code auf der Projektseite.\n") };
    let (file, head) = match locate(&sd, "").and_then(|(_, p)| read_head(&p).map(|h| (p, h))) {
        Ok(x) => x,
        Err(e) => return fail(s, "404 Not Found", &format!("{e}\n")),
    };
    match (method, rest.as_str()) {
        ("GET", "info/refs") if path.contains("service=git-upload-pack") => {
            let main = head.main().cloned();
            let mut b = pkt("# service=git-upload-pack\n") + "0000";
            let caps = format!("\0ofs-delta no-progress object-format=sha1{} agent=lbry-node", main.as_ref().map(|m| format!(" symref=HEAD:{}", m.0)).unwrap_or_default());
            let mut first = Some(caps);
            for (o, r) in main.iter().map(|m| (m.1, "HEAD")).chain(head.refs.iter().map(|r| (r.1, r.0.as_str()))) {
                b.push_str(&pkt(&format!("{} {r}{}\n", hex::encode(o), first.take().unwrap_or_default())));
            }
            b.push_str("0000");
            let _ = answer(s, "200 OK", "application/x-git-upload-pack-advertisement", b.len() as u64).and_then(|_| s.write_all(b.as_bytes()));
        }
        ("GET", "info/refs") => fail(s, "403 Forbidden", "Hier geht nur Lesen (git clone, git pull)\n"),
        ("POST", "git-upload-pack") => {
            if pkts(body).iter().flatten().any(|l| l.starts_with(b"deepen")) {
                let t = pkt("ERR Shallow clones are not supported here, use git clone without --depth\n");
                let _ = answer(s, "200 OK", "application/x-git-upload-pack-result", t.len() as u64).and_then(|_| s.write_all(t.as_bytes()));
                return;
            }
            // Solange git noch aufzählt, was es hat, heißt die Antwort "nichts gemeinsam". Mit "done" kommt das ganze Pack.
            let done = pkts(body).iter().flatten().any(|l| l.starts_with(b"done"));
            let len = if done { head.size - head.pack } else { 0 };
            let ok = answer(s, "200 OK", "application/x-git-upload-pack-result", 8 + len).and_then(|_| s.write_all(b"0008NAK\n"));
            if done && ok.is_ok() {
                if let Ok(mut f) = File::open(&file) {
                    if f.seek(SeekFrom::Start(head.pack)).is_ok() {
                        let _ = std::io::copy(&mut f.take(len), s);
                    }
                }
            }
        }
        _ => fail(s, "404 Not Found", "Nicht gefunden\n"),
    }
}

/// `git` packt größere Anfragen mit gzip.
pub fn unzip(b: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    match flate2::read::GzDecoder::new(b).take(16 << 20).read_to_end(&mut v) {
        Ok(_) => v,
        Err(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha1_und_namen() {
        let h = |b: &[u8]| {
            let mut s = Sha1::new();
            b.chunks(7).for_each(|c| s.update(c));
            hex::encode(s.finish())
        };
        assert_eq!(h(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(h(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(h(&[b'a'; 1000]), "291e9a6c66994949b57ba5e650361e98fc36b1ba");
        assert_eq!(hex::encode(oid_of(3, b"hello\n")), "ce013625030ba8dba906f756967f9e9ca394464a");
        assert_eq!((day(0), day(1_797_984_000)), ("19700101".into(), "20261223".into()));
    }

    #[test]
    fn unterschiede_anwenden() {
        // 5 Byte ab Stelle 6 kopieren, dann "!!" einfügen
        assert_eq!(delta(b"hallo welt.", &[11, 7, 0x91, 6, 5, 2, b'!', b'!']).unwrap(), b"welt.!!");
        for bad in [&[10u8, 5, 0x91, 0, 5][..], &[11, 5, 0x91, 9, 5], &[11, 5, 0], &[11, 5, 3, b'a'], &[11], &[]] {
            assert!(delta(b"hallo welt.", bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn schluessel_erkennen() {
        let k = format!("x\n-----BEGIN RSA PRIVATE KEY-----\n{}\n", "Ab3+/".repeat(20));
        assert_eq!(secret(k.as_bytes()), Some("privater Schlüssel"));
        assert_eq!(secret(format!("t = \"ghp_{}\"", "a1".repeat(18)).as_bytes()), Some("GitHub-Zugang"));
        for ok in ["suche nach -----BEGIN RSA PRIVATE KEY----- im Text", "ghp_kurz", "-----BEGIN PUBLIC KEY-----\nabc", ""] {
            assert_eq!(secret(ok.as_bytes()), None, "{ok}");
        }
    }

    #[test]
    fn zeilen_und_zweige() {
        let o = "ab".repeat(20);
        let t = pkt("# service=git-upload-pack\n") + "0000" + &pkt(&format!("{o} HEAD\0multi_ack symref=HEAD:refs/heads/dev x\n")) + &pkt(&format!("{o} refs/heads/dev\n")) + &pkt(&format!("{o} refs/pull/1/head\n")) + &pkt(&format!("{o} refs/tags/v1\n")) + &pkt(&format!("{o} refs/tags/v1^{{}}\n")) + "0000";
        let (r, h) = refs_of(t.as_bytes()).unwrap();
        assert_eq!((r.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), h.as_deref()), (vec!["refs/heads/dev", "refs/tags/v1"], Some("refs/heads/dev")));
        assert!(bundle_head(&r, h.as_deref()).starts_with(&format!("# v2 git bundle\n{o} HEAD\n{o} refs/heads/dev\n")));
        assert!(!ref_ok("refs/heads/a b") && !ref_ok("refs/heads/../x") && !ref_ok("refs/notes/x"));
        assert_eq!(pkts(b"zzzz").len() + pkts(b"00ffab").len(), 0);
    }
}
