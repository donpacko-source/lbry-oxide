//! Eigene Uploads vorbereiten: Datei aus `uploads/` in verschlüsselte Blobs zerlegen (nach `blobs/`),
//! SD-Blob schreiben. Danach hat der Node den Stream vollständig, bietet ihn an und kann ihn ausliefern.
//! Ein Claim (Veröffentlichung in der Blockchain) wird hier noch NICHT erzeugt.

use crate::mkstream;
use crate::stats::json_str;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub struct Dirs {
    pub uploads: String,
    pub blobs: String,
    pub list: String, // my_streams.txt
}

impl Dirs {
    pub fn default() -> Dirs {
        Dirs { uploads: "uploads".into(), blobs: "blobs".into(), list: "my_streams.txt".into() }
    }
}

#[derive(Clone)]
pub struct Job {
    pub name: String,
    pub state: String, // "läuft" | "fertig" | "Fehler"
    pub total: u64,
    pub done: Arc<AtomicU64>,
    pub sd_hash: String,
    pub blobs: usize,
    pub error: String,
    /// Anzahl Teile (1 = ein einziger Stream)
    pub parts: usize,
}

static JOBS: OnceLock<Mutex<Vec<Job>>> = OnceLock::new();

fn jobs() -> std::sync::MutexGuard<'static, Vec<Job>> {
    JOBS.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|e| e.into_inner())
}

/// Dateiname für den Ablageort: nur der Name, nichts mit Pfad, nichts Verstecktes.
pub fn safe_upload_name(raw: &str) -> Result<String, String> {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = base.chars().filter(|c| !c.is_control() && !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*')).collect();
    let cleaned = cleaned.trim().trim_start_matches('.').trim().to_string();
    if cleaned.is_empty() || cleaned.len() > 200 {
        return Err("Dateiname ungültig".into());
    }
    Ok(cleaned)
}

/// Freien Namen finden (name, name-2, name-3 …), damit nichts überschrieben wird.
pub fn free_name(dir: &str, name: &str) -> String {
    if !Path::new(&format!("{dir}/{name}")).exists() && !Path::new(&format!("{dir}/{name}.part")).exists() {
        return name.to_string();
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    for n in 2..1000 {
        let c = format!("{stem}-{n}{ext}");
        if !Path::new(&format!("{dir}/{c}")).exists() && !Path::new(&format!("{dir}/{c}.part")).exists() {
            return c;
        }
    }
    format!("{stem}-{}{ext}", std::process::id())
}

const GIB: u64 = 1024 * 1024 * 1024;

/// Größte Datei, die der Node annimmt (Einstellung `upload_max_gb`, sonst Umgebungsvariable, sonst 200 GB). Größere Dateien als eine Teilgröße werden geteilt.
pub fn max_upload_bytes() -> u64 {
    let gb = crate::settings::get("upload_max_gb")
        .and_then(|v| v.parse::<u64>().ok())
        .or_else(|| std::env::var("LBRY_UPLOAD_MAX_GB").ok().and_then(|v| v.parse::<u64>().ok()))
        .unwrap_or(200);
    gb.clamp(1, 5000) * GIB
}

/// Größe eines Teils (Einstellung `upload_part_gb`, Standard 20 GB, nie über dem, was ein Stream fassen kann).
pub fn part_bytes() -> u64 {
    let gb = crate::settings::get("upload_part_gb").and_then(|v| v.parse::<u64>().ok()).unwrap_or(20).max(1);
    (gb * GIB).min(mkstream::MAX_PART_BYTES)
}

pub fn list_files(d: &Dirs) -> Vec<(String, u64)> {
    let mut v = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&d.uploads) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.ends_with(".part") || n.starts_with('.') {
                continue;
            }
            if let Ok(m) = e.metadata() {
                if m.is_file() {
                    v.push((n, m.len()));
                }
            }
        }
    }
    v.sort();
    v
}

pub fn delete_file(d: &Dirs, name: &str) -> Result<(), String> {
    let n = safe_upload_name(name)?;
    if jobs().iter().any(|j| j.name == n && j.state == "läuft") {
        return Err("Die Datei wird gerade verarbeitet".into());
    }
    std::fs::remove_file(format!("{}/{n}", d.uploads)).map_err(|e| format!("Löschen: {e}"))
}

struct Counting<R> {
    inner: R,
    done: Arc<AtomicU64>,
}

impl<R: Read> Read for Counting<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.done.fetch_add(n as u64, Ordering::Relaxed);
        Ok(n)
    }
}

fn write_blob(dir: &str, hash: &str, data: &[u8]) -> Result<bool, String> {
    if crate::shelf::path_in(dir, hash).exists() {
        return Ok(false); // schon da
    }
    let full = |e: std::io::Error| format!("Blob schreiben (Platte voll?): {e}");
    if dir == crate::shelf::DIR {
        crate::shelf::store(hash, data, false).map_err(full)?;
        crate::blobindex::added(hash, data.len() as u64);
    } else {
        std::fs::create_dir_all(dir).map_err(|e| format!("Blob-Ordner: {e}"))?;
        crate::shelf::place(Path::new(dir), false, hash, &|t| std::fs::write(t, data)).map_err(full)?;
    }
    Ok(true)
}

/// Nach einem Fehler: die gerade geschriebenen Blobs wieder löschen.
fn drop_blobs(dir: &str, created: Vec<String>) {
    for h in created {
        if dir == crate::shelf::DIR {
            crate::shelf::remove(&h);
            crate::blobindex::removed(&h);
        } else {
            let _ = std::fs::remove_file(crate::shelf::path_in(dir, &h));
        }
    }
}

/// Baut den Stream (blockiert). Bei Fehler werden die neu geschriebenen Blobs wieder gelöscht.
pub fn build_file(d: &Dirs, name: &str, done: Arc<AtomicU64>) -> Result<mkstream::Stream, String> {
    let n = safe_upload_name(name)?;
    let path = format!("{}/{n}", d.uploads);
    let f = std::fs::File::open(&path).map_err(|e| format!("Datei öffnen: {e}"))?;
    let mut reader = Counting { inner: f, done };
    let mut created: Vec<String> = Vec::new();
    let blobs = d.blobs.clone();
    let res = mkstream::build(&n, &mut reader, mkstream::random_key()?, &mut mkstream::random_iv, &mut |h, b| {
        if write_blob(&blobs, h, b)? {
            created.push(h.to_string());
        }
        Ok(())
    });
    match res {
        Ok(s) => {
            let line = format!(
                "{}\t{}\t{}\t{}\t{}\t{}\n",
                s.sd_hash,
                n,
                s.size,
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|x| x.as_secs()).unwrap_or(0),
                s.file_hash,
                crate::publish::media_type(&n).0
            );
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&d.list) {
                use std::io::Write;
                let _ = f.write_all(line.as_bytes());
            }
            Ok(s)
        }
        Err(e) => {
            drop_blobs(&d.blobs, created);
            Err(e)
        }
    }
}

struct Hashing<R> {
    inner: R,
    h: crate::lbrykeys::Sha384,
}

impl<R: Read> Read for Hashing<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.h.update(&buf[..n]);
        Ok(n)
    }
}

fn parts_file(d: &Dirs) -> String {
    format!("{}.parts", d.list)
}

/// Titelvorschlag und Beschreibungsvorschlag je Teil-Stream (nach SD-Hash), aus der Datei `<liste>.parts`.
/// Zeile: sd_hash, Dateiname, Nummer, Anzahl, Gesamtgröße, SHA-384 der ganzen Datei.
fn parts_info(d: &Dirs) -> std::collections::HashMap<String, (String, String)> {
    let mut m = std::collections::HashMap::new();
    for l in std::fs::read_to_string(parts_file(d)).unwrap_or_default().lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() != 6 {
            continue;
        }
        let (Ok(i), Ok(n), Ok(total)) = (f[2].parse::<usize>(), f[3].parse::<usize>(), f[4].parse::<u64>()) else { continue };
        m.insert(f[0].to_string(), (format!("{} (Teil {i} von {n})", f[1]), mkstream::part_hint(f[1], i, n, total, f[5])));
    }
    m
}

/// Baut aus der Datei einen oder mehrere Streams. Passt die Datei in einen Stream (höchstens `part_bytes`), ist das genau `build_file`.
/// Sonst wird sie in gleich große Teile geschnitten (`name.001`, `name.002` …), jeder Teil ist ein eigener, vollständiger Stream.
/// Bei einem Fehler werden alle neu geschriebenen Blobs wieder gelöscht und nichts in die Liste eingetragen.
pub fn build_parts(d: &Dirs, name: &str, done: Arc<AtomicU64>, part_bytes: u64) -> Result<Vec<mkstream::Stream>, String> {
    let n = safe_upload_name(name)?;
    let path = format!("{}/{n}", d.uploads);
    let total = std::fs::metadata(&path).map_err(|e| format!("Datei öffnen: {e}"))?.len();
    let plan = mkstream::plan_parts(total, part_bytes);
    if plan.len() <= 1 {
        return build_file(d, name, done).map(|s| vec![s]);
    }
    let f = std::fs::File::open(&path).map_err(|e| format!("Datei öffnen: {e}"))?;
    let mut reader = Hashing { inner: Counting { inner: f, done }, h: crate::lbrykeys::Sha384::new() };
    let count = plan.len();
    let mut created: Vec<String> = Vec::new();
    let mut streams: Vec<mkstream::Stream> = Vec::new();
    let blobs = d.blobs.clone();
    for (i, len) in plan.iter().enumerate() {
        let pname = mkstream::part_name(&n, i + 1, count);
        let res = mkstream::random_key().and_then(|key| {
            let mut part = reader.by_ref().take(*len);
            mkstream::build(&pname, &mut part, key, &mut mkstream::random_iv, &mut |h, b| {
                if write_blob(&blobs, h, b)? {
                    created.push(h.to_string());
                }
                Ok(())
            })
        });
        match res {
            Ok(s) if s.size == *len => streams.push(s),
            Ok(_) => {
                drop_blobs(&d.blobs, created);
                return Err("Die Datei hat sich beim Lesen verändert (Größe stimmt nicht mehr)".into());
            }
            Err(e) => {
                drop_blobs(&d.blobs, created);
                return Err(e);
            }
        }
    }
    let whole = crate::claim::to_hex(&reader.h.finish());
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|x| x.as_secs()).unwrap_or(0);
    let (mut list, mut manifest) = (String::new(), String::new());
    for (i, s) in streams.iter().enumerate() {
        let pname = mkstream::part_name(&n, i + 1, count);
        list.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\n", s.sd_hash, pname, s.size, now, s.file_hash, crate::publish::media_type(&pname).0));
        manifest.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\n", s.sd_hash, n, i + 1, count, total, whole));
    }
    use std::io::Write;
    for (path, text) in [(&d.list, &list), (&parts_file(d), &manifest)] {
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).map_err(|e| format!("Liste schreiben: {e}"))?;
        f.write_all(text.as_bytes()).map_err(|e| format!("Liste schreiben: {e}"))?;
    }
    crate::network::Network::used_invalidate(); // neue Blobs mitzählen
    Ok(streams)
}

/// Startet die Verarbeitung im Hintergrund. Es läuft höchstens eine gleichzeitig.
pub fn prepare(name: &str, delete_source: bool) -> Result<(), String> {
    let d = Dirs::default();
    let n = safe_upload_name(name)?;
    let size = std::fs::metadata(format!("{}/{n}", d.uploads)).map_err(|_| "Datei nicht gefunden".to_string())?.len();
    if size == 0 {
        return Err("Die Datei ist leer".into());
    }
    let done = Arc::new(AtomicU64::new(0));
    {
        let mut j = jobs();
        if j.iter().any(|x| x.state == "läuft") {
            return Err("Es läuft schon eine Vorbereitung, bitte warten".into());
        }
        j.push(Job { name: n.clone(), state: "läuft".into(), total: size, done: done.clone(), sd_hash: String::new(), blobs: 0, error: String::new(), parts: 1 });
        let len = j.len();
        if len > 20 {
            j.drain(..len - 20);
        }
    }
    crate::thr::spawn(move || {
        let r = build_parts(&d, &n, done, part_bytes());
        let mut j = jobs();
        if let Some(job) = j.iter_mut().rev().find(|x| x.name == n && x.state == "läuft") {
            match r {
                Ok(ss) => {
                    job.state = "fertig".into();
                    job.sd_hash = ss[0].sd_hash.clone();
                    job.blobs = ss.iter().map(|s| s.blobs).sum();
                    job.parts = ss.len();
                    println!("upload: {} -> {} ({} Teile, {} Blobs, {} Byte)", n, ss[0].sd_hash, ss.len(), job.blobs, ss.iter().map(|s| s.size).sum::<u64>());
                    if delete_source {
                        let _ = std::fs::remove_file(format!("{}/{n}", d.uploads));
                    }
                }
                Err(e) => {
                    job.state = "Fehler".into();
                    job.error = e.clone();
                    println!("upload: {n} fehlgeschlagen: {e}");
                }
            }
        }
    });
    Ok(())
}

/// Ergebnis der jüngsten Vorbereitung dieser Datei: noch keins, SD-Hash oder Fehler.
pub(crate) fn job_result(name: &str) -> Option<Result<String, String>> {
    let j = jobs();
    let Some(x) = j.iter().rev().find(|x| x.name == name) else { return Some(Err("Vorbereitung verloren gegangen".into())) };
    match x.state.as_str() {
        "läuft" => None,
        "fertig" => Some(Ok(x.sd_hash.clone())),
        _ => Some(Err(x.error.clone())),
    }
}

/// Die Vorbereitung, die gerade läuft: Dateiname und Prozent.
pub(crate) fn running() -> Option<(String, u64)> {
    jobs().iter().rev().find(|x| x.state == "läuft").map(|x| (x.name.clone(), if x.total > 0 { 100 * x.done.load(Ordering::Relaxed) / x.total } else { 0 }))
}

/// SD-Hashes aller Streams, die auf diesem Node entstanden sind, auch der noch nicht veröffentlichten.
pub fn prepared() -> Vec<String> {
    let t = std::fs::read_to_string(Dirs::default().list).unwrap_or_default();
    t.lines().filter_map(|l| l.split('\t').next()).filter(|h| crate::streams::is_hash(h)).map(String::from).collect()
}

/// SD-Hash eines schon vorbereiteten Streams nach Dateiname.
pub(crate) fn sd_by_name(name: &str) -> Option<String> {
    let t = std::fs::read_to_string(Dirs::default().list).ok()?;
    t.lines().rev().map(|l| l.split('\t').collect::<Vec<_>>()).find(|f| f.len() == 6 && f[1] == name).map(|f| f[0].to_string())
}

/// Verwirft einen vorbereiteten Stream, der noch nicht veröffentlicht ist: Blobs löschen und Eintrag entfernen.
pub fn discard(sd_hash: &str) -> Result<(), String> {
    let sd = sd_hash.trim().to_ascii_lowercase();
    let list = Dirs::default().list;
    let text = std::fs::read_to_string(&list).unwrap_or_default();
    let is = |l: &str| l.split('\t').next() == Some(sd.as_str());
    if !crate::streams::is_hash(&sd) || !text.lines().any(is) {
        return Err("Dieser Stream steht nicht in deiner Liste".into());
    }
    if crate::wallet_run::published_sd_hashes().iter().any(|h| h.eq_ignore_ascii_case(&sd)) {
        return Err("Dieser Stream ist schon veröffentlicht und wird hier nicht gelöscht".into());
    }
    if let Err(e) = crate::streams::delete(&sd) {
        if crate::streams::read_sd(&sd).is_some() {
            return Err(e); // Blobs noch da: Eintrag behalten
        }
    }
    let rest: String = text.lines().filter(|l| !is(l)).map(|l| format!("{l}\n")).collect();
    let tmp = format!("{list}.tmp");
    std::fs::write(&tmp, rest).and_then(|_| std::fs::rename(&tmp, &list)).map_err(|e| format!("Liste schreiben: {e}"))
}

pub fn json() -> String {
    let d = Dirs::default();
    let files: Vec<String> = list_files(&d).iter().map(|(n, s)| {
        let t = std::fs::metadata(format!("{}/{n}", d.uploads)).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|x| x.as_secs()).unwrap_or(0);
        format!("{{\"name\":{},\"size\":{},\"time\":{t}}}", json_str(n), s)
    }).collect();
    let js: Vec<String> = jobs()
        .iter()
        .rev()
        .map(|j| {
            format!(
                "{{\"name\":{},\"state\":{},\"total\":{},\"done\":{},\"sd_hash\":{},\"blobs\":{},\"error\":{},\"parts\":{}}}",
                json_str(&j.name),
                json_str(&j.state),
                j.total,
                j.done.load(Ordering::Relaxed),
                json_str(&j.sd_hash),
                j.blobs,
                json_str(&j.error),
                j.parts
            )
        })
        .collect();
    let parts = parts_info(&d);
    let published: std::collections::HashSet<String> = crate::wallet_run::published_sd_hashes().into_iter().collect();
    let queued: std::collections::HashSet<String> = crate::ytsync::sds().into_iter().collect();
    let mine: Vec<String> = std::fs::read_to_string(&d.list)
        .unwrap_or_default()
        .lines()
        .rev()
        .take(50)
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f.len() == 4 || f.len() == 6).then(|| {
                let (ptitle, hint) = parts.get(f[0]).cloned().unwrap_or_default();
                format!("{{\"sd_hash\":{},\"name\":{},\"size\":{},\"time\":{},\"publishable\":{},\"pub\":{},\"queued\":{},\"ptitle\":{},\"hint\":{}}}", json_str(f[0]), json_str(f[1]), f[2].parse::<u64>().unwrap_or(0), f[3].parse::<u64>().unwrap_or(0), f.len() == 6, published.contains(&f[0].to_ascii_lowercase()), queued.contains(&f[0].to_ascii_lowercase()), json_str(&ptitle), json_str(&hint))
            })
        })
        .collect();
    format!("{{\"ok\":true,\"max_bytes\":{},\"files\":[{}],\"jobs\":[{}],\"mine\":[{}]}}", max_upload_bytes(), files.join(","), js.join(","), mine.join(","))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn tmpdirs(tag: &str) -> Dirs {
        let base = std::env::temp_dir().join(format!("upl-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("uploads")).unwrap();
        Dirs { uploads: base.join("uploads").to_string_lossy().into(), blobs: base.join("blobs").to_string_lossy().into(), list: base.join("my.txt").to_string_lossy().into() }
    }

    #[test]
    fn namen_sicher() {
        assert_eq!(safe_upload_name("../../etc/passwd").unwrap(), "passwd");
        assert_eq!(safe_upload_name("C:\\x\\clip.mp4").unwrap(), "clip.mp4");
        assert_eq!(safe_upload_name(".hidden.mp4").unwrap(), "hidden.mp4");
        assert!(safe_upload_name("").is_err());
        assert!(safe_upload_name("...").is_err());
        assert!(safe_upload_name("a/").is_err());
        assert_eq!(safe_upload_name("a:b?.mp4").unwrap(), "ab.mp4");
        let d = tmpdirs("n");
        std::fs::write(format!("{}/a.mp4", d.uploads), b"x").unwrap();
        assert_eq!(free_name(&d.uploads, "a.mp4"), "a-2.mp4");
        assert_eq!(free_name(&d.uploads, "b.mp4"), "b.mp4");
    }

    #[test]
    fn datei_wird_zu_stream_und_ist_wieder_lesbar() {
        let d = tmpdirs("b");
        let data = crate::mkstream::tests::pattern(5_000_000);
        std::fs::write(format!("{}/Film.mp4", d.uploads), &data).unwrap();
        let done = Arc::new(AtomicU64::new(0));
        let s = build_file(&d, "Film.mp4", done.clone()).unwrap();
        assert_eq!(s.blobs, 3); // 2 097 151 + 2 097 151 + Rest
        assert_eq!(done.load(Ordering::Relaxed), 5_000_000);
        // SD-Blob und alle Daten-Blobs liegen vollständig unter ihrem Hash
        let sd = std::fs::read(format!("{}/{}", d.blobs, s.sd_hash)).unwrap();
        assert_eq!(crate::claim::to_hex(&crate::lbrykeys::sha384(&sd)), s.sd_hash);
        for h in &s.blob_hashes {
            let b = std::fs::read(format!("{}/{h}", d.blobs)).unwrap();
            assert_eq!(&crate::claim::to_hex(&crate::lbrykeys::sha384(&b)), h);
            assert!(b.len() <= 2 * 1024 * 1024 && b.len() % 16 == 0);
        }
        // Eintrag in der Liste
        let l = std::fs::read_to_string(&d.list).unwrap();
        assert!(l.starts_with(&s.sd_hash) && l.contains("Film.mp4") && l.contains("5000000"));
        // fehlende / leere Datei
        assert!(build_file(&d, "gibtsnicht.mp4", Arc::new(AtomicU64::new(0))).is_err());
        std::fs::write(format!("{}/leer.bin", d.uploads), b"").unwrap();
        assert!(build_file(&d, "leer.bin", Arc::new(AtomicU64::new(0))).unwrap_err().contains("leer"));
        // Löschen
        delete_file(&d, "Film.mp4").unwrap();
        assert!(list_files(&d).iter().all(|(n, _)| n != "Film.mp4"));
    }

    #[test]
    fn grosse_datei_wird_in_teile_geschnitten() {
        let d = tmpdirs("p");
        let data = crate::mkstream::tests::pattern(9_000_000); // 4 Blobs + Rest
        std::fs::write(format!("{}/Modell.gguf", d.uploads), &data).unwrap();
        let blob = crate::mkstream::PLAIN_MAX as u64;
        // Teile zu je 2 Blobs
        let done = Arc::new(AtomicU64::new(0));
        let ss = build_parts(&d, "Modell.gguf", done.clone(), 2 * blob).unwrap();
        let sizes: Vec<u64> = ss.iter().map(|s| s.size).collect();
        assert_eq!(sizes, vec![2 * blob, 2 * blob, 9_000_000 - 4 * blob]);
        assert_eq!(done.load(Ordering::Relaxed), 9_000_000);
        // Jeder Teil liegt vollständig auf der Platte und hat einen eigenen SD-Blob
        for s in &ss {
            let sd = std::fs::read(format!("{}/{}", d.blobs, s.sd_hash)).unwrap();
            assert_eq!(crate::claim::to_hex(&crate::lbrykeys::sha384(&sd)), s.sd_hash);
            for h in &s.blob_hashes {
                assert!(Path::new(&format!("{}/{h}", d.blobs)).exists());
            }
        }
        assert_eq!(ss.iter().map(|s| s.sd_hash.clone()).collect::<std::collections::HashSet<_>>().len(), 3);
        // Liste und Teile-Verzeichnis
        let l = std::fs::read_to_string(&d.list).unwrap();
        assert!(l.contains("Modell.gguf.001") && l.contains("Modell.gguf.002") && l.contains("Modell.gguf.003"));
        let info = parts_info(&d);
        let (t, hint) = info.get(&ss[1].sd_hash).unwrap();
        assert_eq!(t, "Modell.gguf (Teil 2 von 3)");
        let whole = crate::claim::to_hex(&crate::lbrykeys::sha384(&data));
        assert!(hint.contains("Teil 2 von 3") && hint.contains(&whole) && hint.contains("9000000"), "{hint}");
        assert_eq!(info.get(&ss[0].sd_hash).unwrap().0, "Modell.gguf (Teil 1 von 3)");
        // Teile ergeben wieder die Originaldatei: Datei-Hash jedes Teils stimmt mit dem Ausschnitt überein
        let mut off = 0usize;
        for s in &ss {
            let part = &data[off..off + s.size as usize];
            assert_eq!(s.file_hash, crate::claim::to_hex(&crate::lbrykeys::sha384(part)));
            off += s.size as usize;
        }
        // Passt die Datei in einen Stream, entsteht genau einer, ohne Teile-Eintrag
        let d2 = tmpdirs("p2");
        std::fs::write(format!("{}/klein.bin", d2.uploads), crate::mkstream::tests::pattern(1000)).unwrap();
        let one = build_parts(&d2, "klein.bin", Arc::new(AtomicU64::new(0)), 2 * blob).unwrap();
        assert_eq!(one.len(), 1);
        assert!(!Path::new(&parts_file(&d2)).exists());
        assert!(std::fs::read_to_string(&d2.list).unwrap().contains("klein.bin"));
    }

    #[test]
    fn fehler_beim_teilen_raeumt_alles_auf() {
        let d = tmpdirs("q");
        std::fs::write(format!("{}/x.bin", d.uploads), vec![7u8; 5_000_000]).unwrap();
        std::fs::write(&d.blobs, b"i am a file").unwrap();
        let e = build_parts(&d, "x.bin", Arc::new(AtomicU64::new(0)), 2_000_000).unwrap_err();
        assert!(e.contains("Blob"), "{e}");
        assert!(!Path::new(&d.list).exists() && !Path::new(&parts_file(&d)).exists());
    }

    #[test]
    fn fehler_raeumt_neue_blobs_auf() {
        let d = tmpdirs("c");
        std::fs::write(format!("{}/x.bin", d.uploads), vec![7u8; 3_000_000]).unwrap();
        // Blob-Ordner ist eine Datei -> Schreiben schlägt fehl
        std::fs::write(&d.blobs, b"i am a file").unwrap();
        let e = build_file(&d, "x.bin", Arc::new(AtomicU64::new(0))).unwrap_err();
        assert!(e.contains("Blob"), "{e}");
        assert!(!Path::new(&d.list).exists());
    }

    #[test]
    fn dump_fuer_python() {
        if let Ok(base) = std::env::var("UPLOAD_DUMP") {
            let d = Dirs { uploads: format!("{base}/uploads"), blobs: format!("{base}/blobs"), list: format!("{base}/my.txt") };
            std::fs::create_dir_all(&d.uploads).unwrap();
            std::fs::write(format!("{}/Test Film.mp4", d.uploads), crate::mkstream::tests::pattern(4_300_001)).unwrap();
            let s = build_file(&d, "Test Film.mp4", Arc::new(AtomicU64::new(0))).unwrap();
            std::fs::write(format!("{base}/sd_hash.txt"), &s.sd_hash).unwrap();
        }
    }
}

/// Vorbereiteter Stream zum Veröffentlichen.
pub struct Prepared {
    pub sd_hash: String,
    pub name: String,
    pub size: u64,
    pub file_hash: String,
    pub media_type: String,
}

pub fn find_prepared(sd_hash: &str) -> Result<Prepared, String> {
    let d = Dirs::default();
    let text = std::fs::read_to_string(&d.list).map_err(|_| "Keine vorbereiteten Streams".to_string())?;
    for l in text.lines().rev() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() == 6 && f[0] == sd_hash {
            return Ok(Prepared { sd_hash: f[0].into(), name: f[1].into(), size: f[2].parse().unwrap_or(0), file_hash: f[4].into(), media_type: f[5].into() });
        }
        if f.len() == 4 && f[0] == sd_hash {
            return Err("Dieser Stream wurde mit einer älteren Version vorbereitet (Dateihash fehlt). Bitte Datei neu hochladen und vorbereiten.".into());
        }
    }
    Err("Stream nicht gefunden".into())
}
