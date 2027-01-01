//! Wo die Blobs auf der Platte liegen.
//!
//! Jeder Blob ist eine Datei mit seinem Hash als Namen im Ordner `blobs`. Ein Ordner fasst aber nicht beliebig viele Einträge:
//! ext4 nimmt nach rund 3,8 Millionen Namen dieser Länge keine mehr an, exFAT nach rund 0,9 Millionen, FAT32 nach rund 7.000.
//! Gemeldet wird „kein Platz mehr“, obwohl die Platte noch frei ist. Ist der Ordner voll genug, kommen neue Blobs deshalb in
//! 256 Unterordner (`blobs/00` bis `blobs/ff`, nach den ersten zwei Zeichen des Hashes).
//!
//! Was schon da ist, bleibt liegen: Verschoben wird nichts, gelesen wird an beiden Orten. Alle anderen Teile des Programms gehen
//! über dieses Modul. Wer `blobs/<hash>` von Hand zusammensetzt, übersieht Blobs in Unterordnern (`tests::niemand_am_regal_vorbei`).

use std::fs::{self, DirEntry, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::OnceLock;
use std::time::{Instant, SystemTime};

pub const DIR: &str = "blobs";
const PART: &str = ".part";

/// So viele Blobs bleiben höchstens in einem Ordner, wenn das Dateisystem Namen über ein Verzeichnis findet (ext4, XFS, NTFS …).
const ROOM: u64 = 1_000_000;
/// exFAT und FAT suchen Namen der Reihe nach durch, dort wird es viel früher zäh.
const ROOM_PLAIN: u64 = 5_000;
/// „Keine Unterordner“ gilt nur so viele Sekunden: Ein Laufwerk kann auch später auftauchen.
const RECHECK: u64 = 5;

const UNKNOWN: u64 = u64::MAX;
const COUNTING: u64 = u64::MAX - 1;

static SPLIT: AtomicBool = AtomicBool::new(false);
/// Sekunde (seit Programmstart, plus 1), in der zuletzt nach Unterordnern gesehen wurde
static CHECKED: AtomicU64 = AtomicU64::new(0);
/// Blobs direkt im Ordner `blobs`
static FLAT: AtomicU64 = AtomicU64::new(UNKNOWN);
static LIMIT: AtomicU64 = AtomicU64::new(0);

fn is_split(dir: &Path) -> bool {
    dir.join("00").is_dir()
}

fn split() -> bool {
    static START: OnceLock<Instant> = OnceLock::new();
    if SPLIT.load(Relaxed) {
        return true;
    }
    let now = START.get_or_init(Instant::now).elapsed().as_secs() + 1;
    let last = CHECKED.load(Relaxed);
    if last != 0 && now < last + RECHECK {
        return false;
    }
    let yes = is_split(Path::new(DIR));
    SPLIT.store(yes, Relaxed);
    CHECKED.store(now, Relaxed);
    yes
}

/// Unterordner einführen, alle auf einmal: Solange im Ordner noch Platz ist, gelingt das sicher. `blobs/00` ist zugleich das
/// Kennzeichen, dass es sie gibt.
pub fn mark(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir.join("00"))?;
    for i in 1..256 {
        let _ = fs::create_dir(dir.join(format!("{i:02x}")));
    }
    if dir == Path::new(DIR) {
        SPLIT.store(true, Relaxed);
        log::info!("Der Blob-Ordner ist voll genug, neue Blobs kommen in Unterordner");
    }
    Ok(())
}

/// Nach dem Wechsel auf ein anderes Laufwerk: alles Gemerkte vergessen.
pub fn reset() {
    SPLIT.store(false, Relaxed);
    CHECKED.store(0, Relaxed);
    FLAT.store(UNKNOWN, Relaxed);
    LIMIT.store(0, Relaxed);
}

/// So viele Blobs sollen auf diesem Dateisystem höchstens in einem Ordner liegen.
pub fn room(dir: &Path) -> u64 {
    if let Some(n) = std::env::var("LBRY_BLOB_ROOM").ok().and_then(|v| v.trim().parse().ok()) {
        return n;
    }
    if crate::volumes::searches_names_fast(dir) {
        ROOM
    } else {
        ROOM_PLAIN
    }
}

/// Liegen direkt im Ordner genug? Gezählt wird einmal im Hintergrund, danach mitgeschrieben.
fn crowded() -> bool {
    match FLAT.load(Relaxed) {
        UNKNOWN => {
            if FLAT.compare_exchange(UNKNOWN, COUNTING, Relaxed, Relaxed).is_ok() {
                crate::thr::spawn(|| {
                    let n = fs::read_dir(DIR).map(|d| d.count() as u64).ok();
                    LIMIT.store(room(Path::new(DIR)), Relaxed);
                    FLAT.store(n.unwrap_or(UNKNOWN), Relaxed);
                });
            }
            false
        }
        COUNTING => false,
        n => n >= LIMIT.load(Relaxed),
    }
}

fn count_flat(p: &Path, d: i64) {
    if p.parent() == Some(Path::new(DIR)) {
        let _ = FLAT.fetch_update(Relaxed, Relaxed, |n| (n < COUNTING).then(|| n.saturating_add_signed(d).min(COUNTING - 1)));
    }
}

fn sub_of(dir: &Path, hash: &str) -> PathBuf {
    dir.join(&hash[..2]).join(hash)
}

fn locate(dir: &Path, split: bool, hash: &str) -> PathBuf {
    let hash = hash.trim();
    // Namen kommen auch aus fremden Stream-Beschreibungen: Mit `../` ließe sich sonst nach beliebigen Dateien fragen.
    if !crate::streams::is_hash(hash) {
        return dir.join("-");
    }
    if split {
        let p = sub_of(dir, hash); // hier liegen die neuen
        if p.exists() {
            return p;
        }
    }
    dir.join(hash)
}

/// Wo dieser Blob liegt. Gibt es ihn nicht, führt der Weg ins Leere.
pub fn path(hash: &str) -> PathBuf {
    locate(Path::new(DIR), split(), hash)
}

/// Wie `path`, in einem beliebigen Ordner (Tests, alte Kopien).
pub fn path_in(dir: &str, hash: &str) -> PathBuf {
    if dir == DIR {
        return path(hash);
    }
    let d = Path::new(dir);
    locate(d, is_split(d), hash)
}

pub fn exists(hash: &str) -> bool {
    path(hash).exists()
}

pub fn read(hash: &str) -> io::Result<Vec<u8>> {
    fs::read(path(hash))
}

pub fn open_in(dir: &str, hash: &str) -> io::Result<File> {
    File::open(path_in(dir, hash))
}

pub fn open(hash: &str) -> io::Result<File> {
    open_in(DIR, hash)
}

/// Alle Einträge des Ordners und seiner Unterordner (die Unterordner selbst nicht).
pub struct Entries {
    now: Option<fs::ReadDir>,
    subs: Vec<PathBuf>,
    top: bool,
}

fn is_sub(e: &DirEntry) -> bool {
    let n = e.file_name();
    let n = n.as_encoded_bytes();
    n.len() == 2 && n.iter().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b)) && e.file_type().is_ok_and(|t| t.is_dir())
}

impl Iterator for Entries {
    type Item = DirEntry;
    fn next(&mut self) -> Option<DirEntry> {
        loop {
            match self.now.as_mut().and_then(|d| d.next()) {
                Some(Ok(e)) if self.top && is_sub(&e) => self.subs.push(e.path()),
                Some(Ok(e)) => return Some(e),
                Some(Err(_)) => {}
                None => {
                    self.top = false;
                    self.now = fs::read_dir(self.subs.pop()?).ok();
                }
            }
        }
    }
}

pub fn entries_in(dir: &Path) -> io::Result<Entries> {
    Ok(Entries { now: Some(fs::read_dir(dir)?), subs: Vec::new(), top: true })
}

pub fn entries() -> Entries {
    Entries { now: fs::read_dir(DIR).ok(), subs: Vec::new(), top: true }
}

/// Wann zuletzt ein Blob dazukam oder wegfiel.
pub fn changed() -> Option<SystemTime> {
    let at = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    let d = Path::new(DIR);
    let t = at(d)?;
    if !split() {
        return Some(t);
    }
    Some((0..256).filter_map(|i| at(&d.join(format!("{i:02x}")))).fold(t, |a, b| a.max(b)))
}

/// Füllt eine Zwischendatei neben dem Ziel und benennt sie dann um: Eine halbe Datei liegt nie unter dem Hash.
fn put(to: &Path, fill: &dyn Fn(&Path) -> io::Result<()>) -> io::Result<()> {
    static N: AtomicU64 = AtomicU64::new(0);
    let mut tmp = to.as_os_str().to_owned();
    tmp.push(format!(".{}.part", N.fetch_add(1, Relaxed)));
    let tmp = PathBuf::from(tmp);
    let mut r = fill(&tmp);
    if r.as_ref().is_err_and(|e| e.kind() == io::ErrorKind::NotFound) {
        // Der Unterordner fehlt noch
        r = to.parent().map_or(Ok(()), fs::create_dir_all).and_then(|_| fill(&tmp));
    }
    let r = r.and_then(|_| fs::rename(&tmp, to));
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r
}

/// Voller Ordner und volle Platte melden dasselbe. Ist es die Platte, geht dieselbe Datei auch eine Ebene höher nicht.
fn disk_full(dir: &Path, hash: &str, fill: &dyn Fn(&Path) -> io::Result<()>) -> bool {
    let probe = dir.parent().unwrap_or(dir).join(format!(".{hash}.part"));
    let r = fill(&probe);
    let _ = fs::remove_file(&probe);
    r.is_err_and(|e| matches!(e.kind(), io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded))
}

/// Legt einen Blob in `dir` ab, einen vorhandenen ersetzt er an Ort und Stelle. Nimmt der Ordner nichts mehr an, kommt der Blob in
/// seinen Unterordner. Zurück: ob ab jetzt Unterordner benutzt werden.
pub fn place(dir: &Path, split: bool, hash: &str, fill: &dyn Fn(&Path) -> io::Result<()>) -> io::Result<bool> {
    if !crate::streams::is_hash(hash) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "kein Blob-Name"));
    }
    let (flat, sub) = (dir.join(hash), sub_of(dir, hash));
    if sub.exists() || (split && !flat.exists()) {
        return put(&sub, fill).map(|_| true);
    }
    let new = !flat.exists();
    match put(&flat, fill) {
        Ok(()) => {
            count_flat(&flat, new as i64);
            Ok(split)
        }
        Err(e) if disk_full(dir, hash, fill) => Err(e),
        // Klappt es im Unterordner, lag es am Ordner
        Err(e) => mark(dir).and_then(|_| put(&sub, fill)).map(|_| true).map_err(|_| e),
    }
}

/// Speichert einen Blob. `sync`: erst sicher auf die Platte, dann unter seinem Namen sichtbar.
pub fn store(hash: &str, data: &[u8], sync: bool) -> io::Result<()> {
    let d = Path::new(DIR);
    fs::create_dir_all(d)?;
    let split = split() || (crowded() && mark(d).is_ok());
    place(d, split, hash, &|tmp| {
        fs::write(tmp, data)?;
        if sync {
            File::open(tmp)?.sync_all()?;
        }
        Ok(())
    })
    .map(|_| ())
}

/// Ein Blob, der noch ankommt: eine Zwischendatei neben dem Ziel. Ohne `finish` verschwindet sie wieder.
pub struct Incoming {
    file: Option<File>,
    tmp: PathBuf,
    to: PathBuf,
}

/// Beginnt einen Blob. `None`: Der Ordner nimmt gerade keine neue Datei an, dann hilft nur `store`, das kennt alle Auswege.
pub fn incoming(hash: &str) -> Option<Incoming> {
    static N: AtomicU64 = AtomicU64::new(0);
    if !crate::streams::is_hash(hash) {
        return None;
    }
    let d = Path::new(DIR);
    let to = if split() || (crowded() && mark(d).is_ok()) { sub_of(d, hash) } else { d.join(hash) };
    let mut tmp = to.as_os_str().to_owned();
    tmp.push(format!(".n{}{PART}", N.fetch_add(1, Relaxed)));
    let tmp = PathBuf::from(tmp);
    let file = File::create(&tmp).or_else(|_| fs::create_dir_all(to.parent().unwrap_or(d)).and_then(|_| File::create(&tmp))).ok()?;
    Some(Incoming { file: Some(file), tmp, to })
}

impl Incoming {
    pub fn write(&mut self, b: &[u8]) -> io::Result<()> {
        self.file.as_mut().map_or(Ok(()), |f| io::Write::write_all(f, b))
    }

    /// Alles ist da und geprüft: Ab jetzt liegt der Blob unter seinem Namen.
    pub fn finish(mut self) -> io::Result<()> {
        drop(self.file.take()); // Windows benennt keine offene Datei um
        fs::rename(&self.tmp, &self.to)?;
        count_flat(&self.to, 1);
        Ok(())
    }
}

impl Drop for Incoming {
    fn drop(&mut self) {
        drop(self.file.take());
        let _ = fs::remove_file(&self.tmp); // nach `finish` gibt es sie nicht mehr
    }
}

/// Zwischendatei, die ein Absturz oder ein Stromausfall hinterlassen hat?
pub fn leftover(e: &DirEntry, m: &fs::Metadata) -> bool {
    e.file_name().as_encoded_bytes().ends_with(PART.as_bytes()) && m.modified().ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() > 3600)
}

/// Löscht einen Blob. Zurück: seine Größe, `None`, wenn es ihn nicht gab oder er sich nicht löschen ließ.
pub fn remove(hash: &str) -> Option<u64> {
    let mut size = None;
    for _ in 0..2 {
        // Im seltenen Fall, dass er an beiden Orten liegt, verschwinden beide
        let p = path(hash);
        let Ok(m) = fs::metadata(&p) else { break };
        if !m.is_file() || fs::remove_file(&p).is_err() {
            break;
        }
        count_flat(&p, -1);
        size = Some(m.len());
    }
    size
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lbry-shelf-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn h(n: u64) -> String {
        crate::blob::hash_hex(&n.to_le_bytes())
    }
    fn names(d: &Path) -> Vec<String> {
        let mut v: Vec<String> = entries_in(d).unwrap().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        v.sort();
        v
    }

    #[test]
    fn alte_bleiben_neue_in_unterordner() {
        let d = dir("alt");
        let ds = d.to_str().unwrap();
        let fill = |t: &Path| fs::write(t, b"x");
        assert!(!place(&d, false, &h(1), &fill).unwrap());
        assert!(d.join(h(1)).is_file() && !is_split(&d));
        mark(&d).unwrap();
        assert!(place(&d, true, &h(2), &fill).unwrap());
        assert_eq!(path_in(ds, &h(2)), sub_of(&d, &h(2)));
        assert_eq!(path_in(ds, &h(1)), d.join(h(1)));
        let mut want = vec![h(1), h(2)];
        want.sort();
        assert_eq!(names(&d), want);
        // Ersetzen an Ort und Stelle, kein zweites Exemplar
        for n in [1, 2] {
            place(&d, true, &h(n), &|t| fs::write(t, b"neu")).unwrap();
            assert_eq!(fs::read(path_in(ds, &h(n))).unwrap(), b"neu");
        }
        assert_eq!(names(&d), want);
        assert!(open_in(ds, &h(2)).is_ok() && open_in(ds, &h(3)).is_err());
        let _ = fs::remove_dir_all(&d);
    }

    /// Lehnt der Ordner ab, geht es im Unterordner weiter; geht es auch dort nicht, kommt der erste Fehler zurück.
    #[test]
    fn voller_ordner() {
        let d = dir("voll");
        fs::create_dir_all(d.join(h(1)).join("belegt")).unwrap(); // an dieser Stelle lässt sich nichts ablegen
        assert!(place(&d, false, &h(1), &|t| fs::write(t, b"x")).unwrap());
        assert!(is_split(&d) && sub_of(&d, &h(1)).is_file());
        assert_eq!(path_in(d.to_str().unwrap(), &h(1)), sub_of(&d, &h(1)));
        let e = place(&d, false, &h(2), &|_| Err(io::Error::new(io::ErrorKind::Other, "Platte voll"))).unwrap_err();
        assert_eq!(e.to_string(), "Platte voll");
        assert!(names(&d).iter().all(|n| !n.ends_with(".part")));
        let _ = fs::remove_dir_all(&d);
    }

    /// Ist die Platte voll und nicht der Ordner, bleibt alles, wie es ist.
    #[test]
    fn volle_platte() {
        let d = dir("platte");
        let full = || io::Error::from(io::ErrorKind::StorageFull);
        assert_eq!(place(&d, false, &h(1), &|_| Err(full())).unwrap_err().kind(), io::ErrorKind::StorageFull);
        assert!(!is_split(&d) && names(&d).is_empty());
        // Nur dieser Ordner lehnt ab
        let only = |t: &Path| if t.parent() == Some(&d) { Err(full()) } else { fs::write(t, b"x") };
        assert!(place(&d, false, &h(1), &only).unwrap());
        assert!(is_split(&d) && names(&d) == [h(1)] && !d.with_file_name(format!(".{}.part", h(1))).exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn nur_echte_namen() {
        for bad in ["../../etc/passwd", "", "abc", "notes.txt", &h(1).to_uppercase(), &format!("{}/x", h(1))] {
            assert_eq!(path(bad), Path::new("blobs/-"), "{bad}");
            assert!(place(Path::new("/tmp"), false, bad, &|_| Ok(())).is_err());
        }
        assert!(path(&format!(" {}\n", h(1))).ends_with(h(1)));
    }

    /// Kein anderer Teil des Programms darf den Ordner selbst durchgehen oder Wege darin bauen.
    #[test]
    fn niemand_am_regal_vorbei() {
        fn walk(d: &Path, out: &mut Vec<String>) {
            for e in fs::read_dir(d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("shelf.rs") {
                    let t = fs::read_to_string(&p).unwrap();
                    let code = t.split("#[cfg(test)]").next().unwrap_or("");
                    for (i, l) in code.lines().enumerate() {
                        let l = l.trim();
                        if !l.starts_with("//") && !l.starts_with("#[path") && (l.contains("\"blobs/") || l.contains("read_dir(\"blobs\")")) {
                            out.push(format!("{}:{}: {l}", p.display(), i + 1));
                        }
                    }
                }
            }
        }
        let mut out = Vec::new();
        walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut out);
        assert!(out.is_empty(), "am Regal vorbei:\n{}", out.join("\n"));
    }
}
