//! Bestandsprüfung: liest nach und nach alle gespeicherten Blobs und vergleicht ihren Inhalt mit dem Namen (Name = SHA-384).
//! So fallen Schäden auf, die eine Festplatte still macht oder die ein Stromausfall hinterlässt (leere, halbe Dateien).
//!
//!  * Ein Durchgang verteilt sich über `scrub_days` Tage (0 = aus). „Jetzt prüfen“ läuft schneller, höchstens die halbe Zeit.
//!  * Ein Schaden gilt erst nach dem zweiten Lesen. Danach steht der Blob in `scrub_bad.tsv` und zählt für den Node als fehlend.
//!  * Die Datei bleibt liegen, bis ein geprüfter Ersatz da ist. Erst der tauscht sie aus (siehe `Network::save_blob`).
//!  * Viele Schäden kurz hintereinander sprechen für ein sterbendes Laufwerk: dann hält die Prüfung an und schreibt nichts mehr.
//!
//! Der Ordner wird in Scheiben nach dem Anfang des Hashes gelesen, im Speicher liegt immer nur eine kurze Liste daraus (`part`).

use crate::stats::json_str;
use crate::streams::{h48, hex48};
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicUsize, Ordering};
use std::sync::{Mutex, RwLock};
use std::time::{Duration, Instant};

type H48 = [u8; 48];

const STATE_FILE: &str = "scrub.tsv";
const BAD_FILE: &str = "scrub_bad.tsv";
const DAY: u64 = 86_400;
/// So viele Hashes sollen höchstens etwa auf eine Scheibe kommen.
const PER_SLICE: usize = 40_000;
const MIN_RATE: f64 = 512.0 * 1024.0;
/// Frisch geschriebene Dateien nicht anfassen, sie könnten noch unvollständig sein.
const FRESH: Duration = Duration::from_secs(600);
/// So viele Schäden unter 1000 geprüften Blobs: anhalten.
const HALT_AT: u64 = 20;
const FIXED_MAX: usize = 100;

#[derive(Clone, Default, Debug, PartialEq)]
struct State {
    /// Beginn des laufenden Durchgangs, 0 = keiner
    started: u64,
    slices: u32,
    slice: u32,
    last: String,
    total: u64,
    total_bytes: u64,
    checked: u64,
    bytes: u64,
    found: u64,
    /// beim ersten Lesen falsch, beim zweiten richtig
    flaky: u64,
    /// Beginn und Ende des letzten vollständigen Durchgangs
    prev_started: u64,
    prev_done: u64,
    prev_checked: u64,
    prev_found: u64,
    halted: bool,
}

#[derive(Clone, Default, Debug, PartialEq)]
struct Bad {
    found: u64,
    /// false = falscher Inhalt, true = nicht lesbar
    io: bool,
    sd: String,
    title: String,
    size: u64,
    tries: u32,
    next: u64,
    /// Zeitpunkt der Reparatur, 0 = noch offen
    fixed: u64,
}

static ST: Mutex<Option<State>> = Mutex::new(None);
static BAD: Mutex<Option<HashMap<String, Bad>>> = Mutex::new(None);
/// Offene Schäden für die schnelle Abfrage in `is_bad`.
static OPEN: RwLock<Option<HashSet<H48>>> = RwLock::new(None);
static OPEN_N: AtomicUsize = AtomicUsize::new(0);
static SUSPECT: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
static FAST: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
static REPAIRING: AtomicBool = AtomicBool::new(false);
static PORT: AtomicU16 = AtomicU16::new(0);

fn now() -> u64 {
    crate::blobtrack::now()
}

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(|| std::fs::read_to_string(STATE_FILE).map(|t| parse_state(&t)).unwrap_or_default()))
}

fn with_bad<T>(f: impl FnOnce(&mut HashMap<String, Bad>) -> T) -> T {
    let mut g = BAD.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(|| std::fs::read_to_string(BAD_FILE).map(|t| parse_bad(&t)).unwrap_or_default()))
}

fn state_text(s: &State) -> String {
    let mut o = String::new();
    for (k, v) in [
        ("started", s.started),
        ("slices", s.slices as u64),
        ("slice", s.slice as u64),
        ("total", s.total),
        ("total_bytes", s.total_bytes),
        ("checked", s.checked),
        ("bytes", s.bytes),
        ("found", s.found),
        ("flaky", s.flaky),
        ("prev_started", s.prev_started),
        ("prev_done", s.prev_done),
        ("prev_checked", s.prev_checked),
        ("prev_found", s.prev_found),
        ("halted", s.halted as u64),
    ] {
        o.push_str(&format!("{k}\t{v}\n"));
    }
    o.push_str(&format!("last\t{}\n", s.last));
    o
}

fn parse_state(t: &str) -> State {
    let mut s = State::default();
    for l in t.lines() {
        let Some((k, v)) = l.split_once('\t') else { continue };
        let n = v.parse::<u64>().unwrap_or(0);
        match k {
            "started" => s.started = n,
            "slices" => s.slices = n.min(256) as u32,
            "slice" => s.slice = n.min(256) as u32,
            "total" => s.total = n,
            "total_bytes" => s.total_bytes = n,
            "checked" => s.checked = n,
            "bytes" => s.bytes = n,
            "found" => s.found = n,
            "flaky" => s.flaky = n,
            "prev_started" => s.prev_started = n,
            "prev_done" => s.prev_done = n,
            "prev_checked" => s.prev_checked = n,
            "prev_found" => s.prev_found = n,
            "halted" => s.halted = n == 1,
            "last" if h48(v).is_some() => s.last = v.to_string(),
            _ => {}
        }
    }
    s
}

fn clean(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).take(120).collect()
}

fn bad_text(m: &HashMap<String, Bad>) -> String {
    let mut v: Vec<(&String, &Bad)> = m.iter().collect();
    v.sort_by(|a, b| a.0.cmp(b.0));
    v.iter()
        .map(|(h, b)| format!("{h}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n", b.found, b.io as u8, b.sd, b.size, b.tries, b.next, b.fixed, clean(&b.title)))
        .collect()
}

fn parse_bad(t: &str) -> HashMap<String, Bad> {
    let mut m = HashMap::new();
    for l in t.lines() {
        let p: Vec<&str> = l.splitn(9, '\t').collect();
        if p.len() != 9 || h48(p[0]).is_none() {
            continue;
        }
        let n = |i: usize| p[i].parse::<u64>().unwrap_or(0);
        let sd = if h48(p[3]).is_some() { p[3].to_string() } else { String::new() };
        m.insert(
            p[0].to_string(),
            Bad { found: n(1), io: p[2] == "1", sd, size: n(4), tries: n(5).min(1000) as u32, next: n(6), fixed: n(7), title: p[8].to_string() },
        );
    }
    m
}

fn write_atomic(file: &str, text: &str) {
    let tmp = format!("{file}.tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, file);
    }
}

fn save_state() {
    let t = with(|s| state_text(s));
    write_atomic(STATE_FILE, &t);
}

/// Liste der Schäden ändern, speichern und die schnelle Abfrage nachziehen.
fn change_bad(f: impl FnOnce(&mut HashMap<String, Bad>)) {
    let mut g = BAD.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(|| std::fs::read_to_string(BAD_FILE).map(|t| parse_bad(&t)).unwrap_or_default());
    f(m);
    // erledigte Einträge nicht endlos aufheben
    let mut done: Vec<(u64, String)> = m.iter().filter(|(_, b)| b.fixed > 0).map(|(h, b)| (b.fixed, h.clone())).collect();
    if done.len() > FIXED_MAX {
        done.sort();
        for (_, h) in &done[..done.len() - FIXED_MAX] {
            m.remove(h);
        }
    }
    let open: HashSet<H48> = m.iter().filter(|(_, b)| b.fixed == 0).filter_map(|(h, _)| h48(h)).collect();
    write_atomic(BAD_FILE, &bad_text(m));
    let mut o = OPEN.write().unwrap_or_else(|e| e.into_inner());
    OPEN_N.store(open.len(), Ordering::Release);
    *o = Some(open);
}

/// Ist dieser Blob als beschädigt bekannt? Dann gilt er für den Node als nicht vorhanden. Ohne Schäden nur ein Zählervergleich.
pub fn is_bad(hash: &str) -> bool {
    if OPEN_N.load(Ordering::Acquire) == 0 {
        return false;
    }
    let Some(h) = h48(hash) else { return false };
    OPEN.read().unwrap_or_else(|e| e.into_inner()).as_ref().map(|s| s.contains(&h)).unwrap_or(false)
}

/// Ein geprüfter Ersatz liegt jetzt an der Stelle der defekten Datei.
pub fn repaired(hash: &str) {
    let t = now();
    // War es die Beschreibung eines Videos, ist jetzt auch dessen Titel wieder lesbar.
    let sd = crate::streams::read_sd(hash).map(|s| crate::streams::title(&s));
    if sd.is_some() {
        crate::streams::invalidate();
    }
    change_bad(|m| {
        if let Some(b) = m.get_mut(hash) {
            b.fixed = t;
            if let Some(title) = sd {
                b.sd = hash.to_string();
                b.title = clean(&title);
            }
        }
    });
    println!("Bestandsprüfung: Blob {}.. ersetzt", &hash[..hash.len().min(12)]);
}

/// Beim Ausliefern passte der Inhalt nicht zum Namen: vorziehen.
pub fn suspect(hash: &str) {
    if days() == 0 || h48(hash).is_none() || is_bad(hash) {
        return;
    }
    if let Ok(mut q) = SUSPECT.lock() {
        if q.len() < 1000 && !q.iter().any(|h| h == hash) {
            q.push_back(hash.to_string());
        }
    }
}

pub fn days() -> u64 {
    if crate::settings::viewer() {
        return 0; // reiner Zuschauer: Blobs liegen nur kurz
    }
    crate::settings::get_u64("scrub_days").unwrap_or(DEFAULT_DAYS)
}

pub const DEFAULT_DAYS: u64 = if cfg!(target_os = "android") { 0 } else { 90 };

#[derive(Debug, PartialEq, Clone, Copy)]
enum Look {
    Good(u64),
    Wrong(u64),
    Unreadable,
    /// gelöscht, frisch geschrieben oder gerade nicht zu beurteilen
    Skip,
}

/// Den Seitencache für diese Datei verwerfen: So kommt der Inhalt wirklich von der Platte, und die Prüfung verdrängt nichts anderes.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn drop_cache(f: &std::fs::File) {
    use std::os::fd::AsRawFd;
    extern "C" {
        fn posix_fadvise(fd: i32, off: i64, len: i64, advice: i32) -> i32;
    }
    const DONTNEED: i32 = 4;
    // SAFETY: gültiger Dateideskriptor für die Dauer des Aufrufs, es wird kein Speicher übergeben.
    unsafe {
        posix_fadvise(f.as_raw_fd(), 0, 0, DONTNEED);
    }
}
#[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
fn drop_cache(_: &std::fs::File) {}

fn look(path: &str, want: &H48, buf: &mut [u8]) -> Look {
    use sha2::{Digest, Sha384};
    let err = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied => Look::Skip,
        _ => Look::Unreadable,
    };
    let mut f = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) => return err(e),
    };
    if let Ok(m) = f.metadata() {
        if m.modified().ok().and_then(|t| t.elapsed().ok()).map(|a| a < FRESH).unwrap_or(false) {
            return Look::Skip;
        }
    }
    drop_cache(&f);
    let mut h = Sha384::new();
    let mut n = 0u64;
    loop {
        match f.read(buf) {
            Ok(0) => break,
            Ok(k) => {
                h.update(&buf[..k]);
                n += k as u64;
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return err(e),
        }
    }
    drop_cache(&f);
    if h.finalize()[..] == want[..] {
        Look::Good(n)
    } else {
        Look::Wrong(n)
    }
}

fn path_of(h: &H48) -> String {
    crate::shelf::path(&hex48(h)).to_string_lossy().into_owned()
}

/// Zweimal lesen, bevor etwas als Schaden gilt. (Ergebnis, war das erste Lesen falsch?)
fn look_twice(h: &H48, buf: &mut [u8]) -> (Look, bool) {
    let p = path_of(h);
    let a = look(&p, h, buf);
    if !matches!(a, Look::Wrong(_) | Look::Unreadable) {
        return (a, false);
    }
    std::thread::sleep(Duration::from_millis(500));
    (look(&p, h, buf), true)
}

fn slice_of(first: u8, slices: u32) -> u32 {
    first as u32 * slices.clamp(1, 256) / 256
}

fn slices_for(count: usize) -> u32 {
    (count / PER_SLICE + 1).min(256) as u32
}

/// Hat die Bestandsprüfung diese Datei gelesen, seit sie unverändert hier liegt (`since`, Unix-Sekunden)? Dann rechnet die Auslieferung
/// nicht noch einmal nach. Geprüft wird in der Reihenfolge der Hashes, deshalb reicht der Stand des Durchgangs, eine Liste braucht es nicht.
pub fn covered(hash: &str, since: u64) -> bool {
    days() > 0 && h48(hash).is_some_and(|h| with(|s| covers(s, &h, since)))
}

fn covers(s: &State, h: &H48, since: u64) -> bool {
    let slice = slice_of(h[0], s.slices);
    let passed = slice < s.slice || slice == s.slice && h48(&s.last).is_some_and(|l| *h <= l);
    // Was beim Lesen noch frisch war, hat die Prüfung übersprungen
    let old = since + FRESH.as_secs();
    !s.halted && (s.started > old && passed || s.prev_done > 0 && s.prev_started > old)
}

/// So viele Hashes auf einmal: genug, dass der Ordner in einem Durchgang höchstens 256-mal gelesen wird (oder klein genug ist).
fn part(total: u64) -> usize {
    (total as usize / 256).clamp(4_096, 65_536)
}

/// Die nächsten `n` Hashes einer Scheibe nach `last`, sortiert.
fn list_part(dir: &str, slices: u32, slice: u32, last: Option<&H48>, n: usize) -> Option<Vec<H48>> {
    let all = crate::shelf::entries_in(std::path::Path::new(dir)).ok()?.filter_map(|e| h48(e.file_name().to_str()?));
    let mut heap: BinaryHeap<H48> = BinaryHeap::with_capacity(n + 1); // oben der größte
    for h in all.filter(|h| slice_of(h[0], slices) == slice && last.is_none_or(|l| h > l)) {
        if heap.len() < n || heap.peek().is_some_and(|big| h < *big) {
            heap.push(h);
        }
        if heap.len() > n {
            heap.pop();
        }
    }
    Some(heap.into_sorted_vec())
}

/// Titel und SD-Hash des Videos, zu dem ein Blob gehört. Leer = lose oder selbst die Beschreibung.
fn parent_of(hash: &str) -> (String, String) {
    if let Some(sd) = crate::streams::read_sd(hash) {
        return (hash.to_string(), crate::streams::title(&sd)); // die Beschreibung selbst, noch lesbar
    }
    let sds: Vec<String> = match crate::blobindex::sd_list() {
        Some(l) => l.iter().map(|(h, _)| hex48(h)).collect(),
        None => crate::streams::sd_hashes(),
    };
    for s in sds {
        if let Some(sd) = crate::streams::read_sd(&s) {
            if sd.blobs.iter().any(|e| e.blob_hash.trim() == hash) {
                let t = crate::streams::title(&sd);
                return (s, t);
            }
        }
    }
    (String::new(), String::new())
}

fn mark(h: &H48, io: bool, size: u64) {
    let hash = hex48(h);
    let (sd, title) = parent_of(&hash);
    println!("Bestandsprüfung: Blob {}.. {} ({})", &hash[..12], if io { "nicht lesbar" } else { "beschädigt" }, if title.is_empty() { "ohne Video" } else { &title });
    let t = now();
    change_bad(|m| {
        m.insert(hash, Bad { found: t, io, sd, title: clean(&title), size, ..Bad::default() });
    });
}

/// Pause nach dem n-ten Fehlversuch in Tagen.
fn wait_days(tries: u32) -> u64 {
    match tries {
        0 | 1 => 1,
        2 => 3,
        3 => 7,
        _ => 30,
    }
}

/// Ist der Bestand gerade zu beurteilen?
pub fn ready() -> bool {
    // Fehlt das Laufwerk oder zieht der Bestand gerade um, sagt ein Lesefehler nichts aus.
    crate::shelf::entries().next().is_some() && !crate::volumes::job_running()
}

/// Ein Video ganz lesen. Was nicht stimmt, geht an die laufende Prüfung: Sie liest es noch einmal, vermerkt den Schaden und behebt ihn.
/// `step` erfährt nach jedem Stück Größe und Dauer und sagt, ob es weitergeht.
/// Zurück kommt, wie viele Stücke auffielen oder fehlen. `None`: abgebrochen.
pub fn check_stream(sd_hash: &str, mut step: impl FnMut(u64, Duration) -> bool) -> Option<usize> {
    let mut hashes = vec![sd_hash.to_string()];
    match crate::streams::read_sd(sd_hash) {
        Some(sd) => hashes.extend(sd.blobs.iter().map(|b| b.blob_hash.trim().to_string()).filter(|h| !h.is_empty())),
        None if ready() => {} // die Beschreibung selbst ist beschädigt
        None => return None,
    }
    let mut buf = vec![0u8; 128 * 1024];
    let mut hits = (hashes.len() == 1) as usize;
    for h in hashes.iter().filter_map(|h| h48(h)) {
        let t0 = Instant::now();
        let (r, there) = (look(&path_of(&h), &h, &mut buf), std::path::Path::new(&path_of(&h)).exists());
        let size = match r {
            Look::Good(n) => n,
            Look::Skip if there => 0, // eben erst geschrieben, also eben erst geprüft
            _ if !ready() => return None,
            _ => {
                suspect(&hex48(&h));
                hits += (hashes.len() > 1) as usize;
                0
            }
        };
        if !step(size, t0.elapsed()) {
            return None;
        }
    }
    Some(hits)
}

/// Höchstens einen fälligen Schaden beheben.
fn repair_one(buf: &mut [u8]) -> bool {
    let t = now();
    let due = with_bad(|m| m.iter().filter(|(_, b)| b.fixed == 0 && b.next <= t).min_by_key(|(_, b)| (b.tries, b.found)).map(|(h, b)| (h.clone(), b.sd.clone())));
    let Some((hash, sd)) = due else { return false };
    let Some(h) = h48(&hash) else { return false };
    // Datei weg (Video gelöscht) oder inzwischen wieder in Ordnung: Eintrag streichen
    let p = path_of(&h);
    if !std::path::Path::new(&p).exists() || matches!(look(&p, &h, buf), Look::Good(_)) {
        change_bad(|m| {
            m.remove(&hash);
        });
        return true;
    }
    REPAIRING.store(true, Ordering::Relaxed);
    let ok = crate::network::refetch_blob(PORT.load(Ordering::Relaxed), &sd, &hash);
    REPAIRING.store(false, Ordering::Relaxed);
    if !ok {
        change_bad(|m| {
            if let Some(b) = m.get_mut(&hash) {
                b.tries += 1;
                b.next = now() + wait_days(b.tries) * DAY;
            }
        });
    }
    true
}

fn begin() {
    let n = crate::shelf::entries().filter(|e| e.file_name().to_str().and_then(h48).is_some()).count();
    let bytes = crate::network::Network::used_bytes();
    with(|s| {
        *s = State {
            started: now(),
            slices: slices_for(n),
            total: n as u64,
            total_bytes: bytes,
            prev_started: s.prev_started,
            prev_done: s.prev_done,
            prev_checked: s.prev_checked,
            prev_found: s.prev_found,
            ..State::default()
        }
    });
    save_state();
}

fn finish() {
    with(|s| {
        s.prev_started = s.started;
        s.prev_done = now();
        s.prev_checked = s.checked;
        s.prev_found = s.found;
        s.started = 0;
        s.last.clear();
        println!("Bestandsprüfung: fertig, {} Blobs geprüft, {} beschädigt", s.checked, s.found);
    });
    FAST.store(false, Ordering::Relaxed);
    save_state();
}

/// Bytes je Sekunde, damit ein Durchgang in 70 % der Zeit fertig ist (Reserve für ausgeschaltete Stunden).
fn rate(total_bytes: u64, days: u64) -> f64 {
    (total_bytes as f64 / (days.max(1) * DAY) as f64 / 0.7).max(MIN_RATE)
}

fn sleep_unless_changed(d: Duration, fast: bool) {
    let end = Instant::now() + d;
    while Instant::now() < end && !STOP.load(Ordering::Relaxed) && FAST.load(Ordering::Relaxed) == fast {
        std::thread::sleep((end - Instant::now()).min(Duration::from_millis(500)));
    }
}

/// Eine Scheibe prüfen. `false` = unterbrochen, beim nächsten Mal geht es an derselben Stelle weiter.
fn run_slice(buf: &mut [u8], window: &mut (u64, u64)) -> bool {
    loop {
        let s = with(|s| s.clone());
        let Some(list) = list_part("blobs", s.slices, s.slice, h48(&s.last).as_ref(), part(s.total)) else { return false };
        if list.is_empty() {
            return true;
        }
        if !run_part(list, &s, buf, window) {
            return false;
        }
    }
}

fn run_part(list: Vec<H48>, s: &State, buf: &mut [u8], window: &mut (u64, u64)) -> bool {
    let mut saved = Instant::now();
    for h in list {
        if STOP.load(Ordering::Relaxed) || (days() == 0 && !FAST.load(Ordering::Relaxed)) {
            save_state();
            return false;
        }
        let t0 = Instant::now();
        let hash = hex48(&h);
        let mut size = 0;
        if !is_bad(&hash) {
            let (r, first_wrong) = look_twice(&h, buf);
            let mut hit = false;
            match r {
                Look::Good(n) => {
                    size = n;
                    if first_wrong {
                        with(|s| s.flaky += 1);
                    }
                }
                Look::Skip => {
                    if !std::path::Path::new(&path_of(&h)).exists() && !ready() {
                        save_state();
                        return false; // Laufwerk weg, nicht nur diese eine Datei gelöscht
                    }
                }
                Look::Wrong(_) | Look::Unreadable => {
                    if !ready() {
                        save_state();
                        return false; // Laufwerk weg: kein Schaden, später an derselben Stelle weiter
                    }
                    hit = true;
                    mark(&h, r == Look::Unreadable, if let Look::Wrong(n) = r { n } else { 0 });
                }
            }
            window.0 += 1;
            window.1 += hit as u64;
            with(|s| {
                s.checked += (r != Look::Skip) as u64;
                s.bytes += size;
                s.found += hit as u64;
            });
            if window.1 >= HALT_AT {
                with(|s| {
                    s.halted = true;
                    s.last = hash;
                });
                FAST.store(false, Ordering::Relaxed);
                save_state();
                println!("Bestandsprüfung: angehalten, {} Schäden unter {} Blobs. Laufwerk prüfen.", window.1, window.0);
                *window = (0, 0);
                return false;
            }
            if window.0 >= 1000 {
                *window = (0, 0);
            }
            // Einzelne Schäden gleich beheben. Häufen sie sich, erst weiterprüfen: vielleicht stirbt das Laufwerk.
            if hit && window.1 < 3 {
                repair_one(buf);
            }
        }
        with(|s| s.last = hash);
        if saved.elapsed() > Duration::from_secs(60) {
            save_state();
            saved = Instant::now();
        }
        let fast = FAST.load(Ordering::Relaxed);
        let used = t0.elapsed();
        let pause = if fast {
            used.min(Duration::from_secs(1))
        } else {
            Duration::from_secs_f64((size as f64 / rate(s.total_bytes, days())).min(3600.0)).saturating_sub(used)
        };
        sleep_unless_changed(pause, fast);
    }
    true
}

pub fn start(port: u16) {
    PORT.store(port, Ordering::Relaxed);
    change_bad(|_| {}); // offene Schäden aus der Datei übernehmen
    crate::thr::spawn(|| {
        let mut buf = vec![0u8; 128 * 1024];
        let mut window = (0u64, 0u64);
        let boot = Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(1));
            if STOP.swap(false, Ordering::Relaxed) {
                FAST.store(false, Ordering::Relaxed);
            }
            let fast = FAST.load(Ordering::Relaxed);
            let d = days();
            if with(|s| s.halted) || (!fast && (d == 0 || boot.elapsed() < Duration::from_secs(900))) {
                std::thread::sleep(Duration::from_secs(1));
                continue;
            }
            if !ready() {
                std::thread::sleep(Duration::from_secs(5));
                continue;
            }
            // Verdacht aus dem laufenden Betrieb zuerst
            if let Some(h) = SUSPECT.lock().ok().and_then(|mut q| q.pop_front()).as_deref().and_then(h48) {
                let r = look_twice(&h, &mut buf).0;
                if matches!(r, Look::Wrong(_) | Look::Unreadable) && ready() {
                    mark(&h, r == Look::Unreadable, if let Look::Wrong(n) = r { n } else { 0 });
                }
                continue;
            }
            if repair_one(&mut buf) {
                continue;
            }
            let s = with(|s| s.clone());
            if s.started == 0 {
                if !fast && s.prev_started > 0 && now() < s.prev_started + d * DAY {
                    std::thread::sleep(Duration::from_secs(1));
                    continue;
                }
                begin();
            } else if s.slice >= s.slices {
                finish();
            } else if run_slice(&mut buf, &mut window) {
                with(|s| {
                    s.slice += 1;
                    s.last.clear();
                });
                save_state();
            }
        }
    });
}

/// Auftrag aus der Oberfläche: `start` (jetzt, schnell; hebt auch das Anhalten auf), `stop`, `retry` (offene Schäden sofort neu versuchen).
pub fn act(what: &str) -> Result<(), String> {
    match what {
        "start" => {
            with(|s| s.halted = false);
            save_state();
            STOP.store(false, Ordering::Relaxed);
            FAST.store(true, Ordering::Relaxed);
            Ok(())
        }
        "stop" => {
            STOP.store(true, Ordering::Relaxed);
            Ok(())
        }
        "retry" => {
            change_bad(|m| m.values_mut().filter(|b| b.fixed == 0).for_each(|b| b.next = 0));
            Ok(())
        }
        _ => Err("Unbekannter Auftrag".into()),
    }
}

pub fn json() -> String {
    let s = with(|s| s.clone());
    let (open, fixed, rows) = with_bad(|m| {
        let mut v: Vec<(&String, &Bad)> = m.iter().collect();
        v.sort_by_key(|(h, b)| (b.fixed > 0, std::cmp::Reverse(b.fixed.max(b.found)), h.to_string()));
        let open = v.iter().filter(|x| x.1.fixed == 0).count();
        let rows: Vec<String> = v
            .iter()
            .take(100)
            .map(|(h, b)| {
                format!(
                    "{{\"h\":\"{h}\",\"sd\":\"{}\",\"title\":{},\"io\":{},\"size\":{},\"found\":{},\"tries\":{},\"next\":{},\"fixed\":{}}}",
                    b.sd,
                    json_str(&b.title),
                    b.io,
                    b.size,
                    b.found,
                    b.tries,
                    b.next,
                    b.fixed
                )
            })
            .collect();
        (open, v.len() - open, rows.join(","))
    });
    let d = days();
    let next = if d == 0 || s.started > 0 || s.prev_started == 0 { 0 } else { s.prev_started + d * DAY };
    format!(
        "{{\"ok\":true,\"days\":{d},\"viewer\":{},\"fast\":{},\"halted\":{},\"repairing\":{},\"started\":{},\"total\":{},\"total_bytes\":{},\"checked\":{},\"bytes\":{},\"found\":{},\"flaky\":{},\"prev_done\":{},\"prev_checked\":{},\"prev_found\":{},\"next\":{next},\"open\":{open},\"fixed\":{fixed},\"items\":[{rows}]}}",
        crate::settings::viewer(),
        FAST.load(Ordering::Relaxed) && !STOP.load(Ordering::Relaxed),
        s.halted,
        REPAIRING.load(Ordering::Relaxed),
        s.started,
        s.total,
        s.total_bytes,
        s.checked,
        s.bytes,
        s.found,
        s.flaky,
        s.prev_done,
        s.prev_checked,
        s.prev_found
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stand_und_liste_ueberleben_das_speichern() {
        let s = State { started: 5, slices: 8, slice: 3, last: "ab".repeat(48), total: 9, total_bytes: 10, checked: 4, bytes: 7, found: 1, flaky: 2, prev_started: 1, prev_done: 2, prev_checked: 3, prev_found: 4, halted: true };
        assert_eq!(parse_state(&state_text(&s)), s);
        assert_eq!(parse_state("last\t../x\nkaputt"), State::default());
        let mut m = HashMap::new();
        m.insert("cd".repeat(48), Bad { found: 1, io: true, sd: "ef".repeat(48), title: "Ein Titel".into(), size: 2, tries: 3, next: 4, fixed: 5 });
        m.insert("aa".repeat(48), Bad { found: 1, ..Bad::default() });
        assert_eq!(parse_bad(&bad_text(&m)), m);
        assert!(parse_bad("x\t1\t0\t\t0\t0\t0\t0\t").is_empty());
    }

    #[test]
    fn was_der_durchgang_gelesen_hat_gilt_als_geprueft() {
        let h = |a: u8, b: u8| -> H48 { std::array::from_fn(|i| if i == 0 { a } else { b }) };
        // Zweiter Durchgang seit 20.000, vier Scheiben, in der zweiten (0x40 bis 0x7f) bis 0x50 0x07…
        let s = State { started: 20_000, slices: 4, slice: 1, last: hex48(&h(0x50, 7)), prev_started: 10_000, prev_done: 15_000, ..State::default() };
        for (a, b, since, want, why) in [
            (0x10, 0, 18_000, true, "vorige Scheibe"),
            (0x50, 7, 18_000, true, "zuletzt gelesen"),
            (0x50, 8, 18_000, false, "noch nicht dran, nach dem ersten Durchgang gekommen"),
            (0x50, 8, 9_000, true, "noch nicht dran, aber im ersten Durchgang gelesen"),
            (0x10, 0, 20_000, false, "erst nach Beginn des Durchgangs gekommen"),
            (0x10, 0, 19_500, false, "beim Lesen vielleicht noch frisch und deshalb übersprungen"),
        ] {
            assert_eq!(covers(&s, &h(a, b), since), want, "{why}");
        }
        assert!(!covers(&State { halted: true, ..s.clone() }, &h(0x10, 0), 900), "angehalten, vielleicht stirbt das Laufwerk");
        assert!(!covers(&State::default(), &h(0, 0), 0), "nie gelaufen");
        // Durchgang fertig, der nächste hat noch nicht begonnen
        assert!(covers(&State { prev_started: 10_000, prev_done: 15_000, ..State::default() }, &h(0xff, 0), 9_000));
        assert!(!covers(&State { started: 20_000, slices: 1, ..State::default() }, &h(0, 0), 10), "gerade erst begonnen, nichts gelesen");
    }

    #[test]
    fn scheiben_decken_alles_genau_einmal_ab() {
        for n in [1u32, 2, 3, 7, 64, 255, 256] {
            let v: Vec<u32> = (0..=255u8).map(|b| slice_of(b, n)).collect();
            assert!(v.windows(2).all(|w| w[1] == w[0] || w[1] == w[0] + 1), "{n}");
            assert_eq!((v[0], v[255]), (0, n - 1), "{n}");
        }
        assert_eq!((slices_for(0), slices_for(300_000), slices_for(20_000_000)), (1, 8, 256));
    }

    /// Stück für Stück kommt jeder Blob genau einmal und der Reihe nach dran, egal wie groß die Stücke sind.
    #[test]
    fn liste_in_teilen() {
        let dir = std::env::temp_dir().join(format!("lbry-scrubteil-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut all: Vec<H48> = (0..300u32).map(|i| std::array::from_fn(|k| (i.wrapping_mul(2_654_435_761) >> (8 * (k % 4))) as u8 ^ k as u8)).collect();
        all.iter().for_each(|h| std::fs::write(dir.join(hex48(h)), b"x").unwrap());
        std::fs::write(dir.join("notizen.txt"), b"x").unwrap();
        all.sort_unstable();
        all.dedup();
        let d = dir.to_str().unwrap();
        for (slices, n) in [(1, 7), (1, 300), (5, 1), (5, 64), (256, 10)] {
            let mut got: Vec<H48> = Vec::new();
            for slice in 0..slices {
                let mut last: Option<H48> = None;
                loop {
                    let l = list_part(d, slices, slice, last.as_ref(), n).unwrap();
                    assert!(l.len() <= n);
                    let Some(x) = l.last() else { break };
                    last = Some(*x);
                    got.extend(l);
                }
            }
            assert_eq!(got, all, "{slices} {n}");
        }
        assert!(list_part("/gibt/es/nicht", 1, 0, None, 5).is_none());
        assert_eq!((part(0), part(180_000), part(15_000_000), part(90_000_000)), (4_096, 4_096, 58_593, 65_536));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn schaden_wird_erkannt() {
        use sha2::{Digest, Sha384};
        let dir = std::env::temp_dir().join(format!("lbry-scrub-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let old = std::time::SystemTime::now() - Duration::from_secs(3600);
        let mut buf = vec![0u8; 1000];
        let data = vec![7u8; 5000];
        let mut want = [0u8; 48];
        want.copy_from_slice(&Sha384::digest(&data));
        let p = dir.join("b");
        let ps = p.to_str().unwrap();
        let put = |d: &[u8]| {
            std::fs::write(&p, d).unwrap();
            std::fs::File::options().write(true).open(&p).unwrap().set_modified(old).unwrap();
        };
        put(&data);
        assert_eq!(look(ps, &want, &mut buf), Look::Good(5000));
        let mut one_bit = data.clone();
        one_bit[3000] ^= 1;
        put(&one_bit);
        assert_eq!(look(ps, &want, &mut buf), Look::Wrong(5000));
        put(b"");
        assert_eq!(look(ps, &want, &mut buf), Look::Wrong(0));
        std::fs::write(&p, b"halb").unwrap(); // gerade erst geschrieben
        assert_eq!(look(ps, &want, &mut buf), Look::Skip);
        std::fs::remove_file(&p).unwrap();
        assert_eq!(look(ps, &want, &mut buf), Look::Skip);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tempo() {
        // 20 TB in 90 Tagen: rund 3,7 MB/s, kleiner Bestand: Mindesttempo
        let r = rate(20_000_000_000_000, 90) / 1e6;
        assert!((3.6..3.8).contains(&r), "{r}");
        assert_eq!(rate(1_000_000, 90), MIN_RATE);
    }
}
