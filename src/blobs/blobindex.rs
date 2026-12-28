//! Blob-Index: merkt sich, welche Blobs im Ordner `blobs` liegen, damit bei sehr vielen Dateien nicht ständig der ganze
//! Ordner aufgezählt werden muss.
//!
//! Stufe 1 (dieses Modul):
//!  * Der Index entsteht erst ab einer Schwelle (Standard 50 000 Blobs, `LBRY_BLOB_INDEX_MIN`) und baut sich im Hintergrund auf.
//!  * Er liegt im Arbeitsspeicher (20 Byte je Blob plus die wenigen SD-Blobs mit vollem Hash), nicht auf der Platte.
//!  * Schreib- und Löschstellen melden `added` und `removed`. Der Ordner bleibt die Wahrheit: alle 6 Stunden wird neu aufgebaut,
//!    Abweichungen verschwinden dann.
//!  * Eingesetzt wird er bei der Nutzungszählung (`dht::local_usage`), bei der Auswahl der anzukündigenden Blobs und bei der
//!    Aufschlüsselung auf der Seite „Speicher“ (`storage_map`).

use lbry_dht::id::from_hex;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Volle Daten-Blobs sind genau so groß. Ein SD-Blob hat nie diese Größe, diese Dateien müssen also nicht geöffnet werden.
pub const FULL_BLOB: u64 = 2 * 1024 * 1024;
const REBUILD_EVERY: Duration = Duration::from_secs(6 * 3600);
const MERGE_AT: usize = 4096;
const PENDING_MAX: usize = 2_000_000;

type H48 = [u8; 48];

#[derive(Default)]
struct Index {
    /// Kürzel (erste 16 Byte des Hashes), sortiert; `sizes` gleich lang
    keys: Vec<u128>,
    sizes: Vec<u32>,
    /// seit der letzten Verschmelzung hinzugekommen / entfernt (nur Schlüssel aus `keys`)
    add: BTreeMap<u128, u32>,
    rem: HashSet<u128>,
    /// SD-Blobs mit vollem Hash und ihrem Head-Blob
    sd: HashMap<H48, Option<H48>>,
    count: usize,
    bytes: u64,
}

/// Kürzel eines Blobs im Index: die ersten 16 Byte seines Hashes.
pub fn k128(h: &H48) -> u128 {
    let mut a = [0u8; 16];
    a.copy_from_slice(&h[..16]);
    u128::from_be_bytes(a)
}

impl Index {
    fn from_sorted(mut v: Vec<(u128, u32)>, sd: HashMap<H48, Option<H48>>) -> Index {
        v.sort_unstable_by_key(|e| e.0);
        v.dedup_by_key(|e| e.0);
        let bytes = v.iter().map(|e| e.1 as u64).sum();
        let count = v.len();
        let keys = v.iter().map(|e| e.0).collect();
        let sizes = v.iter().map(|e| e.1).collect();
        Index { keys, sizes, add: BTreeMap::new(), rem: HashSet::new(), sd, count, bytes }
    }

    fn contains(&self, k: u128) -> bool {
        if self.rem.contains(&k) {
            return false;
        }
        self.add.contains_key(&k) || self.keys.binary_search(&k).is_ok()
    }

    /// Wie `contains`, nur mit den ersten 8 Byte (`streams::k64`). Eine Verwechslung ist bei Milliarden Blobs unwahrscheinlich.
    fn contains64(&self, k: u64) -> bool {
        let from = (k as u128) << 64;
        let i = self.keys.partition_point(|x| *x < from);
        self.keys[i..].iter().take_while(|x| (**x >> 64) as u64 == k).any(|x| !self.rem.contains(x)) || self.add.range(from..=from | u64::MAX as u128).next().is_some()
    }

    /// Gibt `true` zurück, wenn der Blob neu war.
    fn add_blob(&mut self, k: u128, size: u32) -> bool {
        if self.contains(k) {
            return false;
        }
        if self.rem.remove(&k) {
            // war im Grundbestand und wurde zwischendurch entfernt: wieder da
            if let Ok(i) = self.keys.binary_search(&k) {
                self.bytes += self.sizes[i] as u64;
            }
        } else {
            self.add.insert(k, size);
            self.bytes += size as u64;
        }
        self.count += 1;
        true
    }

    /// Gibt `true` zurück, wenn der Blob vorhanden war.
    fn remove_blob(&mut self, k: u128) -> bool {
        if let Some(s) = self.add.remove(&k) {
            self.bytes = self.bytes.saturating_sub(s as u64);
            self.count = self.count.saturating_sub(1);
            return true;
        }
        if self.rem.contains(&k) {
            return false;
        }
        if let Ok(i) = self.keys.binary_search(&k) {
            self.rem.insert(k);
            self.bytes = self.bytes.saturating_sub(self.sizes[i] as u64);
            self.count = self.count.saturating_sub(1);
            return true;
        }
        false
    }

    fn pending(&self) -> usize {
        self.add.len() + self.rem.len()
    }

    /// Die nächsten `n` Blobs nach dem Kürzel `after`, in der Reihenfolge der Kürzel.
    fn slice(&mut self, after: Option<u128>, n: usize, out: &mut Vec<(u128, u32)>) {
        self.merge();
        let a = after.map_or(0, |k| self.keys.partition_point(|x| *x <= k));
        let b = (a + n).min(self.keys.len());
        out.extend(self.keys[a..b].iter().copied().zip(self.sizes[a..b].iter().copied()));
    }

    /// Hinzugefügtes und Entferntes in die sortierten Felder einarbeiten.
    fn merge(&mut self) {
        if self.pending() == 0 {
            return;
        }
        let extra: Vec<(u128, u32)> = std::mem::take(&mut self.add).into_iter().collect();
        let mut keys = Vec::with_capacity(self.keys.len() + extra.len());
        let mut sizes = Vec::with_capacity(self.keys.len() + extra.len());
        let (mut i, mut j) = (0usize, 0usize);
        while i < self.keys.len() || j < extra.len() {
            let take_base = j >= extra.len() || (i < self.keys.len() && self.keys[i] <= extra[j].0);
            if take_base {
                if !self.rem.contains(&self.keys[i]) {
                    keys.push(self.keys[i]);
                    sizes.push(self.sizes[i]);
                }
                i += 1;
            } else {
                keys.push(extra[j].0);
                sizes.push(extra[j].1);
                j += 1;
            }
        }
        self.keys = keys;
        self.sizes = sizes;
        self.rem.clear();
    }
}

/// 64-Bit-Prüfsumme (FNV-1a) für die Datei: erkennt abgebrochene oder beschädigte Dateien, kein Schutz gegen Absicht.
struct Fnv(u64);
impl Fnv {
    fn new() -> Fnv {
        Fnv(0xcbf29ce484222325)
    }
    fn update(&mut self, b: &[u8]) {
        for x in b {
            self.0 = (self.0 ^ *x as u64).wrapping_mul(0x100000001b3);
        }
    }
}

struct HashWriter<W: Write> {
    inner: W,
    h: Fnv,
}
impl<W: Write> HashWriter<W> {
    fn put(&mut self, b: &[u8]) -> std::io::Result<()> {
        self.h.update(b);
        self.inner.write_all(b)
    }
}

/// Schreibt den (bereits verschmolzenen) Index.
fn write_index<W: Write>(idx: &Index, w: W) -> std::io::Result<()> {
    let mut hw = HashWriter { inner: std::io::BufWriter::with_capacity(1 << 20, w), h: Fnv::new() };
    hw.put(MAGIC)?;
    hw.put(&(idx.keys.len() as u64).to_le_bytes())?;
    for k in &idx.keys {
        hw.put(&k.to_le_bytes())?;
    }
    for sz in &idx.sizes {
        hw.put(&sz.to_le_bytes())?;
    }
    hw.put(&(idx.sd.len() as u64).to_le_bytes())?;
    for (h, head) in &idx.sd {
        hw.put(h)?;
        match head {
            Some(hd) => {
                hw.put(&[1])?;
                hw.put(hd)?;
            }
            None => {
                hw.put(&[0])?;
                hw.put(&[0u8; 48])?;
            }
        }
    }
    let sum = hw.h.0;
    hw.inner.write_all(&sum.to_le_bytes())?;
    hw.inner.flush()
}

/// Liest einen Index aus Bytes; `None` bei falschem Aufbau, Abbruch oder falscher Prüfsumme.
fn read_index(b: &[u8]) -> Option<Index> {
    if b.len() < 8 + 8 + 8 + 8 || &b[..8] != MAGIC {
        return None;
    }
    let (body, tail) = b.split_at(b.len() - 8);
    let mut f = Fnv::new();
    f.update(body);
    if f.0 != u64::from_le_bytes(tail.try_into().ok()?) {
        return None;
    }
    let mut pos = 8usize;
    let take = |pos: &mut usize, n: usize| -> Option<&[u8]> {
        let s = body.get(*pos..pos.checked_add(n)?)?;
        *pos += n;
        Some(s)
    };
    let n = u64::from_le_bytes(take(&mut pos, 8)?.try_into().ok()?) as usize;
    if n > (body.len() - pos) / 20 {
        return None;
    }
    let mut keys = Vec::with_capacity(n);
    for _ in 0..n {
        keys.push(u128::from_le_bytes(take(&mut pos, 16)?.try_into().ok()?));
    }
    let mut sizes = Vec::with_capacity(n);
    for _ in 0..n {
        sizes.push(u32::from_le_bytes(take(&mut pos, 4)?.try_into().ok()?));
    }
    if !keys.windows(2).all(|w| w[0] < w[1]) {
        return None;
    }
    let m = u64::from_le_bytes(take(&mut pos, 8)?.try_into().ok()?) as usize;
    if m > (body.len() - pos) / 97 {
        return None;
    }
    let mut sd = HashMap::with_capacity(m);
    for _ in 0..m {
        let h: H48 = take(&mut pos, 48)?.try_into().ok()?;
        let has = take(&mut pos, 1)?[0];
        let hd: H48 = take(&mut pos, 48)?.try_into().ok()?;
        sd.insert(h, if has == 1 { Some(hd) } else { None });
    }
    if pos != body.len() {
        return None;
    }
    let bytes = sizes.iter().map(|s| *s as u64).sum();
    Some(Index { count: keys.len(), bytes, keys, sizes, add: BTreeMap::new(), rem: HashSet::new(), sd })
}

/// Speichert den Index (erst in eine Nebendatei, dann umbenennen: nie eine halbe Datei unter dem richtigen Namen).
fn save_snapshot() {
    let tmp = format!("{FILE}.tmp");
    let res = {
        let mut g = IDX.lock().unwrap_or_else(|e| e.into_inner());
        let Some(i) = g.as_mut() else { return };
        i.merge();
        DIRTY.store(false, Ordering::Relaxed);
        std::fs::File::create(&tmp).and_then(|f| write_index(i, f))
    };
    match res.and_then(|_| std::fs::rename(&tmp, FILE)) {
        Ok(_) => *LAST_SAVE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now()),
        Err(e) => {
            DIRTY.store(true, Ordering::Relaxed);
            let _ = std::fs::remove_file(&tmp);
            log::warn!("Blob-Index nicht gespeichert: {e}");
        }
    }
}

/// Gespeicherten Index laden (einmal pro Start, nur wenn er zur Schwelle passt). Gehört an den Anfang des Programms: Wer vorher nach den
/// Videos fragt, liest den ganzen Ordner und öffnet jede Datei. Bei 180 000 Blobs stand die Liste so nach 7 statt 0,3 s, auf einer Festplatte
/// dauerte es weit länger.
pub fn try_load() {
    if LOAD_TRIED.swap(true, Ordering::SeqCst) {
        return;
    }
    let mut buf = Vec::new();
    let Ok(mut f) = std::fs::File::open(FILE) else { return };
    if f.read_to_end(&mut buf).is_err() {
        return;
    }
    let Some(idx) = read_index(&buf) else {
        log::warn!("Blob-Index: gespeicherte Datei unbrauchbar, wird neu aufgebaut");
        return;
    };
    drop(buf);
    if idx.count < min_blobs() {
        return; // Schwelle wurde angehoben: wieder ohne Index arbeiten
    }
    let n = idx.count;
    *IDX.lock().unwrap_or_else(|e| e.into_inner()) = Some(idx);
    ACTIVE.store(true, Ordering::SeqCst);
    // Alter so setzen, dass der Abgleich gegen den Ordner nach 20 Minuten läuft
    let t = Instant::now().checked_sub(REBUILD_EVERY - RECONCILE_AFTER_LOAD).unwrap_or_else(Instant::now);
    *BUILT_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(t);
    *REAL_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    log::info!("Blob-Index aus Datei geladen: {n} Blobs, Abgleich in {} min", RECONCILE_AFTER_LOAD.as_secs() / 60);
}

static IDX: Mutex<Option<Index>> = Mutex::new(None);
static ACTIVE: AtomicBool = AtomicBool::new(false);
static BUILDING: AtomicBool = AtomicBool::new(false);
static BUILT_AT: Mutex<Option<Instant>> = Mutex::new(None);
/// Wann der Stand wirklich entstand (Aufbau oder Laden), für die Anzeige; `BUILT_AT` steuert nur den Abgleich.
static REAL_AT: Mutex<Option<Instant>> = Mutex::new(None);
/// Ereignisse, die während eines Aufbaus eintreffen (true = hinzugefügt); danach in Reihenfolge eingespielt.
static PENDING: Mutex<Vec<(bool, String, u64)>> = Mutex::new(Vec::new());
static LAST_CHECK: Mutex<Option<Instant>> = Mutex::new(None);
static DIRTY: AtomicBool = AtomicBool::new(false);
static LOAD_TRIED: AtomicBool = AtomicBool::new(false);
static LAST_SAVE: Mutex<Option<Instant>> = Mutex::new(None);
const FILE: &str = "blob_index.bin";
const MAGIC: &[u8; 8] = b"LBRYBIX1";
/// Nach dem Laden einer gespeicherten Datei wird nach dieser Zeit gegen den Ordner abgeglichen.
const RECONCILE_AFTER_LOAD: Duration = Duration::from_secs(20 * 60);
const SAVE_EVERY: Duration = Duration::from_secs(10 * 60);

/// Ab so vielen Blobs entsteht der Index (Umgebungsvariable `LBRY_BLOB_INDEX_MIN`, Standard 50 000, etwa 100 GB).
pub fn min_blobs() -> usize {
    if let Some(n) = crate::settings::get_u64("blob_index_min") {
        return n as usize;
    }
    std::env::var("LBRY_BLOB_INDEX_MIN").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(50_000)
}

pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// Der erste Aufbau läuft noch. Solange lohnt es nicht, den Ordner auf dem alten Weg durchzugehen.
pub fn building_first() -> bool {
    BUILDING.load(Ordering::Relaxed) && !active()
}

/// (Anzahl, Bytes) aus dem Index, oder `None`, solange er nicht aktiv ist.
pub fn usage() -> Option<(usize, u64)> {
    if !active() {
        return None;
    }
    let g = IDX.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref().map(|i| (i.count, i.bytes))
}

/// Haben wir diesen Blob (nach Kürzel)? `None`, solange der Index nicht aktiv ist.
pub fn contains_hash(h: &H48) -> Option<bool> {
    if !active() {
        return None;
    }
    let g = IDX.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref().map(|i| i.contains(k128(h)))
}

/// Wie viele dieser Blobs (Kurzform `streams::k64`) da sind. `None`, solange der Index nicht aktiv ist oder gerade neu entsteht:
/// Dann stehen die letzten Änderungen noch nicht darin.
pub fn count(keys: &[u64]) -> Option<usize> {
    if !active() || BUILDING.load(Ordering::Relaxed) {
        return None;
    }
    let g = IDX.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref().map(|i| keys.iter().filter(|k| i.contains64(**k)).count())
}

/// Alle Blobs der Reihe nach mit Kürzel und Größe. Geht stückweise vor, dazwischen ist der Index für andere frei.
/// `false`: Er ist nicht (mehr) aktiv, was bis dahin kam, ist unvollständig.
pub fn each(mut f: impl FnMut(u128, u32)) -> bool {
    each_step(1 << 16, &mut f)
}

fn each_step(step: usize, f: &mut dyn FnMut(u128, u32)) -> bool {
    let mut last: Option<u128> = None;
    let mut part: Vec<(u128, u32)> = Vec::new();
    loop {
        part.clear();
        {
            let mut g = IDX.lock().unwrap_or_else(|e| e.into_inner());
            let Some(i) = g.as_mut().filter(|_| active()) else { return false };
            i.slice(last, step, &mut part);
        }
        let Some(&(k, _)) = part.last() else { return true };
        last = Some(k);
        part.iter().for_each(|(k, size)| f(*k, *size));
    }
}

/// Alle SD-Blobs mit ihrem Head-Blob.
pub fn sd_list() -> Option<Vec<(H48, Option<H48>)>> {
    if !active() {
        return None;
    }
    let g = IDX.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref().map(|i| i.sd.iter().map(|(h, hd)| (*h, *hd)).collect())
}

/// Head-Blob eines SD-Blobs (nur wenn der Index aktiv ist und den SD-Blob kennt).
pub fn sd_head(h: &H48) -> Option<H48> {
    if !active() {
        return None;
    }
    let g = IDX.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref().and_then(|i| i.sd.get(h).copied().flatten())
}

/// Für die Diagnose: [aktiv, im Aufbau, Anzahl, Bytes, SD-Blobs, Alter in s, offene Änderungen]
pub fn stat_json() -> String {
    let building = BUILDING.load(Ordering::Relaxed) as u8;
    let age = REAL_AT.lock().unwrap_or_else(|e| e.into_inner()).map(|t| t.elapsed().as_secs() as i64).unwrap_or(-1);
    let g = IDX.lock().unwrap_or_else(|e| e.into_inner());
    match g.as_ref() {
        Some(i) if active() => format!("[1,{building},{},{},{},{age},{},{}]", i.count, i.bytes, i.sd.len(), i.pending(), min_blobs()),
        _ => format!("[0,{building},0,0,0,{age},0,{}]", min_blobs()),
    }
}

fn parse(hash: &str) -> Option<H48> {
    let h = hash.trim();
    if h.len() != 96 {
        return None;
    }
    from_hex::<48>(h)
}

/// Ein Blob wurde in den Ordner geschrieben.
pub fn added(hash: &str, size: u64) {
    if BUILDING.load(Ordering::Relaxed) {
        if let Ok(mut p) = PENDING.lock() {
            if p.len() < PENDING_MAX {
                p.push((true, hash.to_string(), size));
            }
        }
        return;
    }
    if !active() {
        return;
    }
    apply_add(hash, size);
}

/// Ein Blob wurde aus dem Ordner gelöscht.
pub fn removed(hash: &str) {
    if BUILDING.load(Ordering::Relaxed) {
        if let Ok(mut p) = PENDING.lock() {
            if p.len() < PENDING_MAX {
                p.push((false, hash.to_string(), 0));
            }
        }
        return;
    }
    if !active() {
        return;
    }
    apply_remove(hash);
}

fn apply_add(hash: &str, size: u64) {
    let Some(h) = parse(hash) else { return };
    // Einordnung (SD oder nicht) außerhalb der Sperre: Datei öffnen kostet
    let kind = if size != FULL_BLOB && size <= crate::mkstream::SD_MAX as u64 { crate::dht::classify_in("blobs", &h) } else { None };
    let mut g = IDX.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = g.as_mut() {
        i.add_blob(k128(&h), size.min(u32::MAX as u64) as u32);
        DIRTY.store(true, Ordering::Relaxed);
        if let Some(head) = kind {
            i.sd.insert(h, head);
        }
        if i.pending() > MERGE_AT {
            i.merge();
        }
    }
}

fn apply_remove(hash: &str) {
    let Some(h) = parse(hash) else { return };
    let mut g = IDX.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = g.as_mut() {
        i.remove_blob(k128(&h));
        DIRTY.store(true, Ordering::Relaxed);
        i.sd.remove(&h);
        if i.pending() > MERGE_AT {
            i.merge();
        }
    }
}

/// Index verwerfen (zum Beispiel nach dem Umstellen des Blob-Ordners); er baut sich bei Bedarf neu auf.
pub fn reset() {
    ACTIVE.store(false, Ordering::Relaxed);
    *IDX.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *BUILT_AT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *REAL_AT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *LAST_CHECK.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let _ = std::fs::remove_file(FILE);
}

/// Ordner einmal durchlaufen. Nur Dateien, deren Name ein 96-stelliger Hash ist (keine `.part`-Dateien).
fn scan_dir(dir: &Path) -> Index {
    let mut v: Vec<(u128, u32)> = Vec::new();
    let mut sd: HashMap<H48, Option<H48>> = HashMap::new();
    for e in crate::shelf::entries_in(dir).into_iter().flatten() {
        let Some(name) = e.file_name().to_str().map(|s| s.to_string()) else { continue };
        if name.len() != 96 {
            continue;
        }
        let Some(h) = from_hex::<48>(&name) else { continue };
        let Ok(m) = e.metadata() else { continue };
        if !m.is_file() {
            continue;
        }
        let size = m.len();
        v.push((k128(&h), size.min(u32::MAX as u64) as u32));
        if size != FULL_BLOB && size <= crate::mkstream::SD_MAX as u64 {
            if let Some(head) = crate::dht::classify_in(&dir.to_string_lossy(), &h) {
                sd.insert(h, head);
            }
        }
    }
    Index::from_sorted(v, sd)
}

fn start_build() {
    if BUILDING.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Ok(mut p) = PENDING.lock() {
        p.clear();
    }
    crate::thr::spawn(|| {
        let t = Instant::now();
        let idx = scan_dir(Path::new("blobs"));
        let (n, b) = (idx.count, idx.bytes);
        {
            let mut g = IDX.lock().unwrap_or_else(|e| e.into_inner());
            *g = Some(idx);
        }
        // Was während des Aufbaus geschrieben oder gelöscht wurde, jetzt der Reihe nach einspielen
        // (Wiederholungen schaden nicht: Hinzufügen und Entfernen sind unempfindlich gegen doppelte Meldungen).
        ACTIVE.store(true, Ordering::SeqCst);
        BUILDING.store(false, Ordering::SeqCst);
        let ev: Vec<(bool, String, u64)> = PENDING.lock().map(|mut p| std::mem::take(&mut *p)).unwrap_or_default();
        for (add, h, size) in ev {
            if add {
                apply_add(&h, size);
            } else {
                apply_remove(&h);
            }
        }
        *BUILT_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        *REAL_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        log::info!("Blob-Index aufgebaut: {n} Blobs, {b} Bytes, {:.1} s", t.elapsed().as_secs_f64());
        save_snapshot();
    });
}

/// Regelmäßig aufrufen (die Ankündigungsschleife tut es alle 30 s). Startet den Aufbau, sobald die Schwelle erreicht ist,
/// baut alle 6 Stunden neu auf und arbeitet Änderungen ein.
pub fn tick() {
    if BUILDING.load(Ordering::Relaxed) {
        return;
    }
    if !active() {
        try_load();
    }
    if active() {
        let due = DIRTY.load(Ordering::Relaxed) && LAST_SAVE.lock().unwrap_or_else(|e| e.into_inner()).map(|t| t.elapsed() > SAVE_EVERY).unwrap_or(true);
        if due {
            crate::thr::spawn(save_snapshot);
        }
    }
    if active() {
        let old = BUILT_AT.lock().unwrap_or_else(|e| e.into_inner()).map(|t| t.elapsed() > REBUILD_EVERY).unwrap_or(false);
        if old {
            // neu aufbauen; der alte Index bleibt bis dahin in Benutzung
            start_rebuild();
        } else if let Some(i) = IDX.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            if i.pending() > 0 {
                i.merge();
            }
        }
        return;
    }
    // Schwelle prüfen, höchstens alle 5 Minuten (die Zählung selbst ist zwischengespeichert)
    {
        let mut lc = LAST_CHECK.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(*lc, Some(t) if t.elapsed() < Duration::from_secs(300)) {
            return;
        }
        *lc = Some(Instant::now());
    }
    let (n, _) = crate::dht::local_usage();
    if n >= min_blobs() {
        log::info!("Blob-Index: {n} Blobs, Schwelle {} erreicht, baue auf", min_blobs());
        start_build();
    }
}

/// Neuaufbau bei laufendem Index: wie `start_build`, aber der Index bleibt aktiv und wird erst am Ende ausgetauscht.
/// Auf Wunsch (Knopf in den Einstellungen): sofort neu abgleichen. Ist der Index noch inaktiv, wird die Schwellenprüfung angestoßen.
pub fn rescan_now() -> bool {
    if BUILDING.load(Ordering::Relaxed) {
        return false;
    }
    if active() {
        start_rebuild();
    } else {
        *LAST_CHECK.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    true
}

fn start_rebuild() {
    if BUILDING.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Ok(mut p) = PENDING.lock() {
        p.clear();
    }
    crate::thr::spawn(|| {
        let t = Instant::now();
        let idx = scan_dir(Path::new("blobs"));
        let (n, b) = (idx.count, idx.bytes);
        *IDX.lock().unwrap_or_else(|e| e.into_inner()) = Some(idx);
        BUILDING.store(false, Ordering::SeqCst);
        let ev: Vec<(bool, String, u64)> = PENDING.lock().map(|mut p| std::mem::take(&mut *p)).unwrap_or_default();
        for (add, h, size) in ev {
            if add {
                apply_add(&h, size);
            } else {
                apply_remove(&h);
            }
        }
        *BUILT_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        *REAL_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        log::info!("Blob-Index neu abgeglichen: {n} Blobs, {b} Bytes, {:.1} s", t.elapsed().as_secs_f64());
        save_snapshot();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hx(n: u8) -> String {
        format!("{:02x}", n).repeat(48)
    }

    #[test]
    fn hinzufuegen_entfernen_ist_unempfindlich_gegen_doppelte_meldungen() {
        let mut i = Index::from_sorted(vec![(10, 100), (20, 200), (30, 300)], HashMap::new());
        assert_eq!((i.count, i.bytes), (3, 600));
        assert!(!i.add_blob(20, 200)); // schon da
        assert!(i.add_blob(25, 50));
        assert!(!i.add_blob(25, 50));
        assert_eq!((i.count, i.bytes), (4, 650));
        assert!(i.contains(25) && i.contains(10));
        assert!(i.remove_blob(20));
        assert!(!i.remove_blob(20));
        assert!(!i.contains(20));
        assert_eq!((i.count, i.bytes), (3, 450));
        // entfernt und wieder hinzugefügt
        assert!(i.add_blob(20, 200));
        assert!(i.contains(20));
        assert_eq!((i.count, i.bytes), (4, 650));
        // ein Hinzugefügtes wieder entfernen
        assert!(i.remove_blob(25));
        assert!(!i.contains(25));
        assert_eq!((i.count, i.bytes), (3, 600));
        // unbekanntes Entfernen ändert nichts
        assert!(!i.remove_blob(99));
        assert_eq!((i.count, i.bytes), (3, 600));
    }

    /// Stückweise durchgehen liefert jeden Blob genau einmal, auch mit offenen Änderungen und an den Grenzen der Stücke.
    #[test]
    fn stueckweise_durchgehen_trifft_jeden_blob_einmal() {
        let mut i = Index::from_sorted((0..10u128).map(|k| (k * 10, k as u32 + 1)).collect(), HashMap::new());
        i.add_blob(55, 7);
        i.add_blob(200, 8);
        i.remove_blob(0);
        i.remove_blob(30);
        let want: Vec<(u128, u32)> = vec![(10, 2), (20, 3), (40, 5), (50, 6), (55, 7), (60, 7), (70, 8), (80, 9), (90, 10), (200, 8)];
        for step in [1, 2, 3, 5, 10, 11, 1000] {
            let (mut got, mut last) = (Vec::new(), None);
            loop {
                let n = got.len();
                i.slice(last, step, &mut got);
                assert!(got.len() - n <= step);
                if got.len() == n {
                    break;
                }
                last = got.last().map(|x| x.0);
            }
            assert_eq!(got, want, "Schritt {step}");
        }
        assert_eq!((i.count as u64, i.bytes), (want.len() as u64, want.iter().map(|x| x.1 as u64).sum()));
    }

    #[test]
    fn verschmelzen_haelt_den_bestand() {
        let mut i = Index::from_sorted((0..100u128).map(|k| (k * 2, 10)).collect(), HashMap::new());
        for k in 0..30u128 {
            i.add_blob(k * 2 + 1, 5);
        }
        for k in 0..10u128 {
            i.remove_blob(k * 4);
        }
        let (c, b) = (i.count, i.bytes);
        i.merge();
        assert_eq!(i.pending(), 0);
        assert_eq!((i.count, i.bytes), (c, b));
        assert_eq!(i.keys.len(), c);
        assert!(i.keys.windows(2).all(|w| w[0] < w[1]));
        assert!(i.contains(1) && i.contains(2) && !i.contains(0) && !i.contains(4) && i.contains(6));
        let sum: u64 = i.sizes.iter().map(|s| *s as u64).sum();
        assert_eq!(sum, b);
    }

    #[test]
    fn ordner_aufbau_findet_blobs_und_sd() {
        let dir = std::env::temp_dir().join(format!("lbry-bi-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let data = b"datenblob".to_vec();
        let dh = crate::blob::hash_hex(&data);
        std::fs::write(dir.join(&dh), &data).unwrap();
        let head = crate::blob::hash_hex(b"kopf");
        let sd = format!("{{\"stream_hash\":\"x\",\"blobs\":[{{\"blob_hash\":\"{head}\",\"blob_num\":0}}]}}");
        let sh = crate::blob::hash_hex(sd.as_bytes());
        std::fs::write(dir.join(&sh), sd.as_bytes()).unwrap();
        std::fs::write(dir.join(&head), b"kopf").unwrap();
        std::fs::write(dir.join(format!("{dh}.1.part")), b"halb").unwrap(); // wird ignoriert
        std::fs::write(dir.join("notes.txt"), b"x").unwrap(); // wird ignoriert
        let idx = scan_dir(&dir);
        assert_eq!(idx.count, 3);
        assert_eq!(idx.bytes, (data.len() + sd.len() + 4) as u64);
        assert_eq!(idx.sd.len(), 1);
        let shb: H48 = from_hex::<48>(&sh).unwrap();
        let hb: H48 = from_hex::<48>(&head).unwrap();
        assert_eq!(idx.sd.get(&shb), Some(&Some(hb)));
        assert!(idx.contains(k128(&hb)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn hash_kuerzel_aus_hex() {
        assert!(parse("zz").is_none());
        assert!(parse(&hx(1)).is_some());
        assert_eq!(k128(&parse(&hx(1)).unwrap()), u128::from_be_bytes([1u8; 16]));
    }

    #[test]
    fn speichern_und_laden_rundlauf_und_beschaedigung() {
        let mut sd = HashMap::new();
        sd.insert([1u8; 48], Some([2u8; 48]));
        sd.insert([3u8; 48], None);
        let mut idx = Index::from_sorted((0..1000u128).map(|k| (k * 3, (k % 97) as u32 + 1)).collect(), sd);
        idx.add_blob(1, 7);
        idx.remove_blob(3);
        idx.merge();
        let mut buf = Vec::new();
        write_index(&idx, &mut buf).unwrap();
        let back = read_index(&buf).expect("lesbar");
        assert_eq!((back.count, back.bytes), (idx.count, idx.bytes));
        assert_eq!(back.keys, idx.keys);
        assert_eq!(back.sizes, idx.sizes);
        assert_eq!(back.sd.get(&[1u8; 48]), Some(&Some([2u8; 48])));
        assert_eq!(back.sd.get(&[3u8; 48]), Some(&None));
        // beschädigt: ein Byte verändert, abgeschnitten, falsche Kennung, leer
        let mut bad = buf.clone();
        bad[40] ^= 1;
        assert!(read_index(&bad).is_none());
        assert!(read_index(&buf[..buf.len() - 9]).is_none());
        let mut wrong = buf.clone();
        wrong[0] = b'X';
        assert!(read_index(&wrong).is_none());
        assert!(read_index(&[]).is_none());
        // leerer Index
        let mut e = Vec::new();
        write_index(&Index::default(), &mut e).unwrap();
        assert_eq!(read_index(&e).map(|i| i.count), Some(0));
    }
}
