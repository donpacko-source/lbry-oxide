//! Streams aus den lokalen SD-Blobs: Titel, Größe, Fortschritt. Nur lesend.

use crate::blobex::{decode_sd, SdBlob, SdBlobEntry};
use crate::stats::json_str;
use std::io::Read;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct Info {
    pub sd_hash: String,
    pub title: String,
    pub size: u64,
    pub have: usize,
    pub total: usize,
}

impl Info {
    pub fn complete(&self) -> bool {
        self.total > 0 && self.have == self.total
    }
}

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if s.is_empty() || s.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    for i in (0..s.len()).step_by(2) {
        out.push(u8::from_str_radix(s.get(i..i + 2)?, 16).ok()?);
    }
    Some(out)
}

/// LBRY speichert Namen als Hex. Ist es keins, wird der Text selbst genommen.
fn decode_name(s: &str) -> String {
    let s = s.trim();
    match from_hex(s).and_then(|b| String::from_utf8(b).ok()) {
        Some(t) if !t.trim().is_empty() => t,
        _ => s.to_string(),
    }
}

pub fn title(sd: &SdBlob) -> String {
    let n = if sd.suggested_file_name.trim().is_empty() { &sd.stream_name } else { &sd.suggested_file_name };
    decode_name(n)
}

/// Dateiname für die fertige Ausgabe: lesbar, ohne Pfadzeichen.
pub fn file_name(sd: &SdBlob, sd_hash: &str) -> String {
    let t = title(sd);
    let clean: String = t
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '.' || c == '-' || c == '_' || c == ' ' { c } else { '_' })
        .collect();
    let clean = clean.trim().trim_start_matches('.').to_string();
    if clean.is_empty() {
        format!("stream-{}", &sd_hash[..16.min(sd_hash.len())])
    } else {
        clean
    }
}

pub fn is_hash(s: &str) -> bool {
    s.len() == 96 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub fn read_sd(hash: &str) -> Option<SdBlob> {
    if !is_hash(hash) {
        return None;
    }
    let mut f = crate::shelf::open(hash).ok()?;
    let mut first = [0u8; 1];
    if f.read(&mut first).ok()? != 1 || first[0] != b'{' {
        return None;
    }
    let mut rest = Vec::new();
    f.take(crate::mkstream::SD_MAX as u64).read_to_end(&mut rest).ok()?;
    let mut raw = vec![b'{'];
    raw.extend_from_slice(&rest);
    let sd = decode_sd(&raw).ok()?;
    if sd.stream_hash.trim().is_empty() {
        return None;
    }
    Some(sd)
}

type H48 = [u8; 48];

/// Kurzform eines Blob-Hashes: seine ersten 8 Byte.
pub fn k64(h: &H48) -> u64 {
    u64::from_be_bytes([h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]])
}

/// Was der Node sich zu jedem Video merkt. SD-Blobs ändern sich nie (Name = Hash), deshalb liest er jede Datei dafür nur einmal.
/// Von den Daten-Blobs stehen hier nur die Kurzformen: Mit ganzen Hashes und Längen waren es 56 statt 8 Byte je Blob, bei 180 000
/// Blobs 10 MB. Wer die ganzen Hashes braucht, fragt `blobs_of`.
pub struct Meta {
    pub title: String,
    pub size: u64,
    pub total: usize,
    pub keys: Box<[u64]>,
    /// Zuletzt vollständig gesehen: oben die Nummer der Liste (`GENERATION`), unten die Sekunde (0 = nie).
    whole: AtomicU64,
}

impl Meta {
    fn of(sd: &SdBlob) -> Meta {
        let (mut size, mut total, mut keys) = (0, 0, Vec::new());
        for e in data_blobs(sd) {
            size += e.length;
            total += 1; // auch Einträge ohne gültigen Hash zählen mit, zu ihnen kann es nie eine Datei geben
            keys.extend(h48(e.blob_hash.trim()).map(|h| k64(&h)));
        }
        Meta { title: title(sd), size, total, keys: keys.into(), whole: AtomicU64::new(0) }
    }

    fn still_whole(&self, gen: u64) -> bool {
        let w = self.whole.load(Ordering::Relaxed);
        w as u32 != 0 && (w >> 32) as u32 == gen as u32 && seconds().saturating_sub(w as u32) < COMPLETE_TTL.as_secs() as u32
    }

    fn note(&self, gen: u64, whole: bool) {
        self.whole.store(if whole { gen << 32 | seconds() as u64 } else { 0 }, Ordering::Relaxed);
    }
}

/// Sekunden seit dem ersten Aufruf, von 1 an.
fn seconds() -> u32 {
    static T: OnceLock<Instant> = OnceLock::new();
    T.get_or_init(Instant::now).elapsed().as_secs() as u32 + 1
}

/// Die Daten-Blobs einer Beschreibung, ohne die Endmarke.
fn data_blobs(sd: &SdBlob) -> impl Iterator<Item = &SdBlobEntry> {
    sd.blobs.iter().filter(|e| e.length != 0 && !e.blob_hash.trim().is_empty())
}

/// Die ganzen Hashes der Daten-Blobs, frisch aus der Beschreibung.
pub fn blobs_of(hash: &str) -> Option<Vec<H48>> {
    Some(data_blobs(&read_sd(hash)?).filter_map(|e| h48(e.blob_hash.trim())).collect())
}

/// 96 Hex-Zeichen (klein) -> 48 Byte.
pub fn h48(s: &str) -> Option<[u8; 48]> {
    if !is_hash(s) {
        return None;
    }
    let b = s.as_bytes();
    let v = |c: u8| if c <= b'9' { c - b'0' } else { c - b'a' + 10 };
    let mut o = [0u8; 48];
    for i in 0..48 {
        o[i] = v(b[2 * i]) << 4 | v(b[2 * i + 1]);
    }
    Some(o)
}

/// 48 Byte -> 96 Hex-Zeichen (klein).
pub fn hex48(h: &[u8; 48]) -> String {
    const D: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(96);
    for x in h {
        s.push(D[(x >> 4) as usize] as char);
        s.push(D[(x & 15) as usize] as char);
    }
    s
}

#[derive(Default)]
struct Metas {
    map: HashMap<H48, Arc<Meta>>,
    /// Summe der Kurzformen
    blobs: usize,
}

static METAS: Mutex<Option<Metas>> = Mutex::new(None);
/// Grenzen, zusammen höchstens rund 50 MB. Ist eine erreicht, fliegt die Hälfte raus, nicht alles auf einmal: Sonst läse jeder Durchlauf bei sehr
/// vielen Streams wieder jede SD-Datei neu.
const META_MAX_ENTRIES: usize = 4_000_000;
const META_MAX_STREAMS: usize = 60_000;

pub fn meta(hash: &str) -> Option<Arc<Meta>> {
    let key = h48(hash)?;
    if let Some(m) = METAS.lock().ok()?.as_ref().and_then(|c| c.map.get(&key)) {
        return Some(m.clone());
    }
    let m = Arc::new(Meta::of(&read_sd(hash)?));
    if let Ok(mut g) = METAS.lock() {
        let c = g.get_or_insert_with(Default::default);
        if c.blobs + m.keys.len() > META_MAX_ENTRIES || c.map.len() >= META_MAX_STREAMS {
            let mut half = false;
            c.map.retain(|_, _| {
                half = !half;
                half
            });
            c.blobs = c.map.values().map(|x| x.keys.len()).sum();
        }
        c.blobs += m.keys.len();
        if let Some(old) = c.map.insert(key, m.clone()) {
            c.blobs -= old.keys.len();
        }
    }
    Some(m)
}

/// Gelöscht: nichts mehr merken.
fn meta_forget(hash: &str) {
    if let (Some(key), Ok(mut g)) = (h48(hash), METAS.lock()) {
        if let Some(c) = g.as_mut() {
            c.blobs -= c.map.remove(&key).map_or(0, |m| m.keys.len());
        }
    }
}

/// Genau nachgesehen: liest die Beschreibung und prüft jede Datei.
pub fn info(hash: &str) -> Option<Info> {
    let sd = read_sd(hash)?;
    let mut i = Info { sd_hash: hash.to_string(), title: title(&sd), size: 0, have: 0, total: 0 };
    for e in data_blobs(&sd) {
        let h = e.blob_hash.trim();
        i.total += 1;
        i.size += e.length;
        i.have += (is_hash(h) && crate::shelf::exists(h)) as usize;
    }
    Some(i)
}

/// Zustand jedes Daten-Blobs eines Streams in Reihenfolge: `1` da, `p` lädt gerade, `f` fehlgeschlagen, `0` fehlt.
pub fn blobmap(hash: &str) -> Option<String> {
    if let Ok(g) = MAPS.lock() {
        if let Some((t, m)) = g.as_ref().and_then(|m| m.get(hash)) {
            if t.elapsed() < MAP_TTL {
                return Some(m.clone());
            }
        }
    }
    let m = blobmap_uncached(hash)?;
    if let Ok(mut g) = MAPS.lock() {
        let c = g.get_or_insert_with(Default::default);
        if c.len() >= 32 {
            c.clear();
        }
        c.insert(hash.to_string(), (Instant::now(), m.clone()));
    }
    Some(m)
}

/// Wie `blobmap`, aber ohne Zwischenspeicher (für den Live-Kanal).
pub struct LiveMap {
    pub sd: String,
    hashes: Vec<String>,
    have: Vec<bool>,
}

impl LiveMap {
    pub fn open(hash: &str) -> Option<LiveMap> {
        let sd = read_sd(hash)?;
        let mut e: Vec<_> = sd.blobs.iter().filter(|e| e.length != 0 && !e.blob_hash.trim().is_empty()).collect();
        e.sort_by_key(|e| e.blob_num);
        let hashes: Vec<String> = e.iter().map(|e| e.blob_hash.trim().to_string()).collect();
        Some(LiveMap { sd: hash.to_string(), have: vec![false; hashes.len()], hashes })
    }

    /// Nur was noch fehlte, wird auf der Platte nachgesehen (vorher bei jedem Bild alle Blobs, viermal pro Sekunde).
    pub fn map(&mut self) -> String {
        let failed = crate::blobtrack::failed_map();
        let running = crate::blobtrack::running_list();
        let mut out = String::with_capacity(self.hashes.len());
        for (h, have) in self.hashes.iter().zip(self.have.iter_mut()) {
            if !*have {
                *have = crate::shelf::exists(h);
            }
            out.push(crate::blobtrack::state_char(*have, h, &running, &failed));
        }
        out
    }
}

fn blobmap_uncached(hash: &str) -> Option<String> {
    let sd = read_sd(hash)?;
    let mut entries: Vec<_> = sd.blobs.iter().filter(|e| e.length != 0 && !e.blob_hash.trim().is_empty()).collect();
    entries.sort_by_key(|e| e.blob_num);
    let failed = crate::blobtrack::failed_map();
    let running = crate::blobtrack::running_list();
    Some(
        entries
            .iter()
            .map(|e| {
                let h = e.blob_hash.trim();
                crate::blobtrack::state_char(crate::shelf::exists(h), h, &running, &failed)
            })
            .collect(),
    )
}

/// Dateien, die sicher keine SD-Blobs sind (erstes Byte nicht `{`), gemerkt als 64-Bit-Kürzel des Namens.
/// So muss nicht bei jedem Abruf jede der vielen Daten-Blob-Dateien erneut geöffnet werden.
static NOT_SD: Mutex<Option<HashSet<u64>>> = Mutex::new(None);
static ALL_CACHE: Mutex<Option<(Instant, Arc<Vec<Info>>)>> = Mutex::new(None);
/// Verzeichnis-Durchläufe laufen nie gleichzeitig, sonst findet der zweite die Merkmenge `NOT_SD` leer vor und öffnet alle Dateien neu.
static SCAN_LOCK: Mutex<()> = Mutex::new(());
/// Kürzel gültiger SD-Blobs, gemerkt für `sd_hashes` (SD-Blobs ändern sich nie).
static SD_OK: Mutex<Option<HashSet<u64>>> = Mutex::new(None);
static MAPS: Mutex<Option<HashMap<String, (Instant, String)>>> = Mutex::new(None);
const ALL_TTL: Duration = Duration::from_secs(10);
/// Ändert sich die Änderungszeit des Blob-Ordners nicht, sind keine Blobs hinzugekommen oder weggefallen: dann gilt die letzte Liste
/// (der Durchlauf über 150 000 Dateien kostet rund 1 s CPU). Spätestens nach 5 Minuten wird trotzdem neu gelesen.
const ALL_TTL_UNCHANGED: Duration = Duration::from_secs(300);
/// Änderungszeit des Blob-Ordners und Zeitpunkt des letzten echten Durchlaufs.
static ALL_MTIME: Mutex<Option<(std::time::SystemTime, Instant)>> = Mutex::new(None);

/// Fertige Streams werden bei einem Durchlauf nicht Blob für Blob neu geprüft, sondern höchstens alle 10 Minuten oder wenn
/// `invalidate()` die Liste für ungültig erklärt. Ab 50 000 Blobs reicht dafür ein Blick in den Blob-Index, sonst sind es
/// Dateiabfragen (bei 150 000 Blobs waren das 1,6 s CPU).
const COMPLETE_TTL: Duration = Duration::from_secs(600);
const MAP_TTL: Duration = Duration::from_secs(3);

fn name_key(name: &str) -> u64 {
    u64::from_str_radix(&name[..16], 16).unwrap_or(0)
}

/// `Some(false)`, wenn die Datei nicht mit `{` beginnt.
fn starts_with_brace(name: &str) -> Option<bool> {
    let mut f = crate::shelf::open(name).ok()?;
    // Volle Daten-Blobs verrät schon die Größe. Den Inhalt anzusehen hieße, auf einer Festplatte zu jeder Datei zu fahren
    if f.metadata().ok()?.len() == crate::blobindex::FULL_BLOB {
        return Some(false);
    }
    let mut b = [0u8; 1];
    if f.read(&mut b).ok()? != 1 {
        return None;
    }
    Some(b[0] == b'{')
}

static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Zählt hoch, wenn sich die Stream-Liste geändert hat (Stream fertig, gelöscht). Wer nur gelegentlich neu lesen will, vergleicht damit.
pub fn generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

/// Cache leeren, nach dem Löschen oder wenn ein Stream fertig wurde.
pub fn invalidate() {
    GENERATION.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut g) = ALL_CACHE.lock() {
        *g = None;
    }
    if let Ok(mut g) = MAPS.lock() {
        *g = None;
    }
}

fn info_cached(name: &str, gen: u64) -> Option<Info> {
    let m = meta(name)?;
    let have = if m.still_whole(gen) {
        m.total
    } else {
        let n = match crate::blobindex::count(&m.keys) {
            Some(n) => n,
            None => info(name)?.have,
        };
        m.note(gen, m.total > 0 && n == m.total);
        n
    };
    Some(Info { sd_hash: name.to_string(), title: m.title.clone(), size: m.size, have, total: m.total })
}

/// Liegt das ganze Video hier? Ein angefangenes gilt nicht, sonst böte die Oberfläche es nicht mehr zum Laden an.
pub fn whole(hash: &str) -> bool {
    crate::network::Network::have(hash) && info_cached(hash, generation()).map_or(true, |i| i.complete())
}

/// Ebenso, aber nur, was der Nutzer behalten will: Nur Angesehenes (seen.rs) bietet die Oberfläche weiter zum Laden an.
pub fn mine(hash: &str) -> bool {
    whole(hash) && (!crate::seen::has(hash) || crate::pins::all().contains(hash))
}

fn scan() -> Vec<Info> {
    let gen = GENERATION.load(Ordering::Relaxed);
    // Bei aktivem Blob-Index: SD-Blobs kommen aus dem Index, der Blob-Ordner wird nicht aufgezählt.
    if let Some(sds) = crate::blobindex::sd_list() {
        let mut v: Vec<Info> = sds.iter().filter_map(|(h, _)| info_cached(&hex48(h), gen)).collect();
        v.sort_by_cached_key(|i| i.title.to_lowercase());
        return v;
    }
    // Menge herausnehmen statt kopieren (bei hunderttausenden Blobs wäre jede Kopie spürbar); am Ende wieder hineinlegen.
    let mut skip: HashSet<u64> = NOT_SD.lock().map(|mut g| g.take().unwrap_or_default()).unwrap_or_default();
    let before = skip.len();
    let mut v = Vec::new();
    for e in crate::shelf::entries() {
        if let Some(name) = e.file_name().to_str() {
            if !is_hash(name) {
                continue;
            }
            let k = name_key(name);
            if skip.contains(&k) {
                continue;
            }
            if starts_with_brace(name) == Some(false) {
                skip.insert(k);
                continue;
            }
            if let Some(i) = info_cached(name, gen) {
                v.push(i);
            }
        }
    }
    let _ = before;
    if let Ok(mut g) = NOT_SD.lock() {
        *g = Some(skip);
    }
    v.sort_by_cached_key(|i| i.title.to_lowercase());
    v
}

/// Alle zwei Minuten: hergeben, wonach gerade niemand mehr fragt. Es entsteht beim nächsten Mal von selbst neu.
pub fn tidy() {
    fn old<T>(m: &Mutex<Option<(Instant, T)>>, secs: u64) {
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        if g.as_ref().is_some_and(|x| x.0.elapsed().as_secs() >= secs) {
            *g = None;
        }
    }
    old(&JC, 60);
    old(&ALL_CACHE, 120);
    if crate::blobindex::active() {
        // Mit Index wird der Ordner nicht mehr durchgesehen
        *NOT_SD.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *SD_OK.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// Für die Diagnose: große Mengen im Speicher als `[[Name, Anzahl, geschätzte Bytes], ...]`. Bytes grob (Tabellen-Aufschlag eingerechnet).
/// Eine Menge, die gerade von einem Durchlauf benutzt wird, fehlt in diesem Moment.
pub fn mem_json() -> String {
    let mut rows: Vec<String> = Vec::new();
    if let Ok(g) = METAS.lock() {
        if let Some(m) = g.as_ref() {
            rows.push(format!("[\"streams.meta\",{},{}]", m.map.len(), m.blobs * 8 + m.map.len() * 260));
        }
    }
    if let Ok(g) = NOT_SD.lock() {
        if let Some(s) = g.as_ref() {
            rows.push(format!("[\"streams.nicht_sd\",{},{}]", s.len(), s.len() * 12));
        }
    }
    if let Ok(g) = SD_OK.lock() {
        if let Some(s) = g.as_ref() {
            rows.push(format!("[\"streams.sd_ok\",{},{}]", s.len(), s.len() * 12));
        }
    }
    if let Some((n, b)) = crate::bridge_iroh::mem_stat() {
        rows.push(format!("[\"brücke.hashes\",{n},{b}]"));
    }
    for (name, (n, b)) in [("netz.fremde_eintraege", crate::dht::foreign()), ("suche.transaktionen", crate::hub::held())] {
        if n > 0 {
            rows.push(format!("[\"{name}\",{n},{b}]"));
        }
    }
    format!("[{}]", rows.join(","))
}

/// Ist dieser Blob ein gültiger SD-Blob? Prüft nur diese eine Datei (kein Durchlauf über den Blob-Ordner).
pub fn is_sd(name: &str) -> bool {
    is_hash(name) && starts_with_brace(name) != Some(false) && read_sd(name).is_some()
}

/// Nur die SD-Hashes der Streams, die als gültiger SD-Blob lesbar sind. Dasselbe wie `all()` ohne die Titel und ohne
/// das Zählen der Daten-Blobs (bei hunderttausenden Blobs der teure Teil). Für Stellen, die nur die Hashes brauchen.
pub fn sd_hashes() -> Vec<String> {
    let _one = SCAN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    sd_hashes_locked()
}

fn sd_hashes_locked() -> Vec<String> {
    let mut skip: HashSet<u64> = NOT_SD.lock().map(|mut g| g.take().unwrap_or_default()).unwrap_or_default();
    let mut ok: HashSet<u64> = SD_OK.lock().map(|mut g| g.take().unwrap_or_default()).unwrap_or_default();
    let mut v = Vec::new();
    for e in crate::shelf::entries() {
        if let Some(name) = e.file_name().to_str() {
            if !is_hash(name) {
                continue;
            }
            let k = name_key(name);
            if skip.contains(&k) {
                continue;
            }
            if ok.contains(&k) {
                v.push(name.to_string());
                continue;
            }
            if starts_with_brace(name) == Some(false) {
                skip.insert(k);
                continue;
            }
            if read_sd(name).is_some() {
                ok.insert(k);
                v.push(name.to_string());
            }
        }
    }
    if let Ok(mut g) = NOT_SD.lock() {
        *g = Some(skip);
    }
    if let Ok(mut g) = SD_OK.lock() {
        *g = Some(ok);
    }
    v
}

/// Alle Videos mit ihrem Stand. Alle Leser teilen sich eine Liste: Eine eigene Abschrift wäre bei 3600 Videos fast ein Megabyte in
/// tausenden kleinen Stücken, und das bei jeder Frage.
pub fn all() -> Arc<Vec<Info>> {
    if let Ok(g) = ALL_CACHE.lock() {
        if let Some((t, v)) = g.as_ref() {
            if t.elapsed() < ALL_TTL {
                return v.clone();
            }
        }
    }
    // Nur ein Durchlauf zur Zeit: sonst starten Oberfläche, Zählung und Wächter beim Ablauf des Zwischenspeichers gleichzeitig je einen eigenen.
    let _one = SCAN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mt = crate::shelf::changed();
    let same_dir = match (mt, ALL_MTIME.lock().ok().and_then(|g| *g)) {
        (Some(m), Some((m0, at))) => m == m0 && at.elapsed() < ALL_TTL_UNCHANGED,
        _ => false,
    };
    if let Ok(mut g) = ALL_CACHE.lock() {
        if let Some((t, v)) = g.as_mut() {
            if t.elapsed() < ALL_TTL {
                return v.clone();
            }
            if same_dir {
                *t = Instant::now().checked_sub(ALL_TTL / 2).unwrap_or_else(Instant::now); // nach 5 s wieder prüfen, ob der Ordner sich geändert hat
                return v.clone();
            }
        }
    }
    let v = Arc::new(scan());
    if let Ok(mut g) = ALL_MTIME.lock() {
        *g = mt.map(|m| (m, Instant::now()));
    }
    if let Ok(mut g) = ALL_CACHE.lock() {
        *g = Some((Instant::now(), v.clone()));
    }
    v
}

/// Ergebnis 4 s gemerkt: mehrere offene Oberflächen fragen dauernd und bauten jedes Mal denselben Text neu (2000+ Streams).
static JC: Mutex<Option<(Instant, Arc<String>)>> = Mutex::new(None);

/// Etwas zu einem Video ist anders (gesichert, aufgehoben): den Text neu bauen.
pub fn json_stale() {
    *JC.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

pub fn json() -> Arc<String> {
    if let Ok(g) = JC.lock() {
        if let Some((t, s)) = g.as_ref() {
            if t.elapsed() < Duration::from_secs(4) {
                return s.clone();
            }
        }
    }
    let out = Arc::new(json_build(&all()));
    if let Ok(mut g) = JC.lock() {
        *g = Some((Instant::now(), out.clone()));
    }
    out
}

/// In einem Zug geschrieben: Ein Text je Video und am Ende alles noch einmal zusammengefügt kostete kurz das Dreifache.
fn json_build(list: &[Info]) -> String {
    use std::fmt::Write;
    let noann = crate::subs_run::no_announce();
    let (pins, seen) = (crate::pins::all(), crate::seen::all());
    let mut out = String::with_capacity(list.iter().map(|i| i.title.len() + 220).sum::<usize>() + 2);
    out.push('[');
    for (n, i) in list.iter().enumerate() {
        let pin = pins.contains(&i.sd_hash);
        let _ = write!(
            out,
            "{}{{\"sd\":{},\"title\":{},\"size\":{},\"have\":{},\"total\":{},\"complete\":{},\"offer\":{}{}{}}}",
            if n > 0 { "," } else { "" },
            json_str(&i.sd_hash),
            json_str(&i.title),
            i.size,
            i.have,
            i.total,
            i.complete(),
            !noann.contains(&i.sd_hash.to_ascii_lowercase()),
            if pin { ",\"pin\":true" } else { "" },
            if !pin && seen.contains_key(&i.sd_hash) { ",\"seen\":true" } else { "" }
        );
    }
    out.push(']');
    out.shrink_to_fit();
    out
}

/// Herzschlag: je lokalem Stream, wie oft seine Blobs zuletzt (ca. 1 Stunde) an andere geliefert wurden.
/// Nur Streams mit Auslieferung stehen drin. Ergebnis 20 s gemerkt, die SD-Dateien sind sonst viele.
pub fn pulse_json() -> String {
    static CACHE: Mutex<Option<(Instant, String)>> = Mutex::new(None);
    if let Ok(g) = CACHE.lock() {
        if let Some((t, s)) = g.as_ref() {
            if t.elapsed() < Duration::from_secs(45) {
                return s.clone();
            }
        }
    }
    let mut items: Vec<String> = Vec::new();
    // Umgekehrt gerechnet: erst die wenigen ausgelieferten Blobs (höchstens 6000), dann je Stream nur Vergleiche ohne Textbau und ohne Dateizugriff.
    let rec: HashMap<u64, (u32, u64)> = crate::stats::deliveries_recent().into_iter().filter_map(|(h, c, a)| h48(h.trim()).map(|k| (k64(&k), (c, a)))).collect();
    if !rec.is_empty() {
        for i in all().iter() {
            let (mut n, mut ago) = (0u32, u64::MAX);
            if let Some((c, a)) = h48(&i.sd_hash.to_ascii_lowercase()).and_then(|k| rec.get(&k64(&k))) {
                n += c;
                ago = ago.min(*a);
            }
            if let Some(m) = meta(&i.sd_hash) {
                for k in m.keys.iter() {
                    if let Some((c, a)) = rec.get(k) {
                        n += c;
                        ago = ago.min(*a);
                    }
                }
            }
            if n > 0 {
                items.push(format!("{}:{{\"n\":{},\"ago\":{}}}", json_str(&i.sd_hash), n, ago));
            }
        }
    }
    let out = format!("{{\"ok\":true,\"items\":{{{}}}}}", items.join(","));
    if let Ok(mut g) = CACHE.lock() {
        *g = Some((Instant::now(), out.clone()));
    }
    out
}

/// Löscht einen Stream vollständig: SD-Blob, alle Daten-Blobs und die zusammengebaute Datei in `export/`.
/// Gibt (Anzahl gelöschter Blobs, freigegebene Bytes) zurück.
pub fn delete(sd_hash: &str) -> Result<(usize, u64), String> {
    delete_as(sd_hash, "hand")
}

/// Wie `delete`, mit Grund für das Lösch-Protokoll.
pub fn delete_as(sd_hash: &str, why: &str) -> Result<(usize, u64), String> {
    invalidate();
    let sd_hash = sd_hash.trim().to_ascii_lowercase();
    let sd = read_sd(&sd_hash).ok_or_else(|| "Stream nicht vorhanden".to_string())?;
    crate::network::cancel_stream(&sd_hash, true); // laufenden Download dieses Streams stoppen
    crate::pause::forget(&sd_hash);
    crate::seen::forget(&sd_hash);
    crate::stats::job_drop(&sd_hash);
    meta_forget(&sd_hash);
    let mut n = 0usize;
    let mut bytes = 0u64;
    let mut remove = |hash: &str| {
        if let Some(size) = crate::shelf::remove(hash) {
            crate::blobindex::removed(hash);
            n += 1;
            bytes += size;
        }
    };
    for e in &sd.blobs {
        remove(e.blob_hash.trim());
    }
    remove(&sd_hash);
    crate::dellog::add(why, &sd_hash, n, bytes, &title(&sd));
    // zusammengebaute Ausgabe: export/<8 Zeichen Hash>-<Name>
    let prefix = format!("{}-", &sd_hash[..8]);
    if let Ok(rd) = std::fs::read_dir("export") {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().starts_with(&prefix) {
                if let Ok(m) = e.metadata() {
                    if std::fs::remove_file(e.path()).is_ok() {
                        bytes += m.len();
                    }
                }
            }
        }
    }
    invalidate();
    crate::network::Network::used_invalidate();
    Ok((n, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn h48_roundtrip() {
        let h = "0123456789abcdef".repeat(6);
        assert_eq!(hex48(&h48(&h).unwrap()), h);
        assert!(h48(&h.to_uppercase()).is_none());
        assert!(h48("abc").is_none());
        assert_eq!(h48(&"f".repeat(96)).unwrap(), [255u8; 48]);
    }

    /// Die Liste (Kurzformen, ab der Schwelle aus dem Blob-Index) sagt zu jedem Video dasselbe wie ein genauer Blick in den Ordner,
    /// auch wenn Blobs verschwinden, wiederkommen und Videos gelöscht werden. Wechselt das Arbeitsverzeichnis, siehe unten.
    #[test]
    #[ignore]
    fn liste_wie_genau_nachgesehen() {
        let dir = std::env::temp_dir().join(format!("lbry-listetest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("blobs")).unwrap();
        std::env::set_current_dir(&dir).unwrap();
        let hex = |n: u64| format!("{:016x}{:080x}", n.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15), n);
        // Video 5 ist so lang, dass seine Beschreibung über ein Megabyte groß ist (rund 13 GB)
        let count = |v: u64| if v == 5 { 6_500 } else { v % 7 };
        for v in 0..60u64 {
            let mut b: Vec<String> = (0..count(v)).map(|i| format!("{{\"blob_hash\":\"{}\",\"length\":{},\"blob_num\":{i},\"iv\":\"{:032x}\"}}", hex(v * 10_000 + 1_000 + i), 10 + i, i)).collect();
            if v % 11 == 3 {
                b.push(format!("{{\"blob_hash\":\"kaputt\",\"length\":5,\"blob_num\":{}}}", count(v)));
            }
            b.push(format!("{{\"length\":0,\"blob_num\":{}}}", b.len()));
            let j = format!("{{\"stream_name\":\"Video {v}\",\"stream_type\":\"lbryfile\",\"stream_hash\":\"{}\",\"blobs\":[{}]}}", hex(v), b.join(","));
            assert!(v != 5 || j.len() > 1024 * 1024);
            std::fs::write(format!("blobs/{}", hex(v)), j).unwrap();
            (0..count(v)).filter(|i| v % 5 != 1 || *i != 1).for_each(|i| std::fs::write(format!("blobs/{}", hex(v * 10_000 + 1_000 + i)), b"daten").unwrap());
        }
        let same = |wo: &str, n: usize| {
            invalidate();
            let l = all();
            assert_eq!(l.len(), n, "{wo}");
            for i in l.iter() {
                let g = info(&i.sd_hash).unwrap();
                assert_eq!((&i.title, i.size, i.have, i.total), (&g.title, g.size, g.have, g.total), "{wo}: {}", i.title);
                assert_eq!(blobs_of(&i.sd_hash).unwrap().iter().map(k64).collect::<Vec<_>>()[..], meta(&i.sd_hash).unwrap().keys[..]);
            }
            l.iter().filter(|i| i.complete()).count()
        };
        let whole = same("Ordner", 60);
        assert!(whole > 30 && whole < 60);
        assert_eq!((crate::blobindex::active(), info(&hex(5)).unwrap().total), (false, 6_500));
        std::env::set_var("LBRY_BLOB_INDEX_MIN", "1");
        crate::blobindex::tick();
        (0..200).take_while(|_| crate::blobindex::count(&[]).is_none()).for_each(|_| std::thread::sleep(Duration::from_millis(50)));
        assert!(crate::blobindex::active());
        assert_eq!(same("Index", 60), whole);
        // Ein Blob von Video 12 geht verloren und kommt wieder, Video 13 wird gelöscht, ein neues kommt dazu
        let (lost, gone) = (hex(12 * 10_000 + 1_000), hex(13));
        crate::shelf::remove(&lost).unwrap();
        crate::blobindex::removed(&lost);
        assert_eq!(same("ohne einen Blob", 60), whole - 1);
        std::fs::write(format!("blobs/{lost}"), b"daten").unwrap();
        crate::blobindex::added(&lost, 5);
        assert_eq!(same("wieder da", 60), whole);
        delete(&gone).unwrap();
        assert!(METAS.lock().unwrap().as_ref().is_some_and(|c| !c.map.contains_key(&h48(&gone).unwrap())));
        same("eins gelöscht", 59);
        let (sd, data) = (hex(700), hex(701));
        std::fs::write(format!("blobs/{data}"), b"daten").unwrap();
        crate::blobindex::added(&data, 5);
        let j = format!("{{\"stream_name\":\"neu\",\"stream_type\":\"lbryfile\",\"stream_hash\":\"{}\",\"blobs\":[{{\"blob_hash\":\"{data}\",\"length\":5,\"blob_num\":0}}]}}", hex(702));
        std::fs::write(format!("blobs/{sd}"), &j).unwrap();
        crate::blobindex::added(&sd, j.len() as u64);
        same("eins dazu", 60);
        assert!(mine(&sd) && whole_now(&sd));
        // Aufräumen nimmt nichts weg, was sich nicht wieder herstellt
        tidy();
        assert!(NOT_SD.lock().unwrap().is_none());
        same("nach dem Aufräumen", 60);
        let m = METAS.lock().unwrap();
        let c = m.as_ref().unwrap();
        assert_eq!(c.blobs, c.map.values().map(|x| x.keys.len()).sum::<usize>());
        drop(m);
        // Für die nächste Prüfung im selben Lauf wieder ohne Index
        std::env::remove_var("LBRY_BLOB_INDEX_MIN");
        crate::blobindex::reset();
        invalidate();
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn whole_now(sd: &str) -> bool {
        info_cached(sd, generation()).is_some_and(|i| i.complete())
    }

    /// Prüft, dass `sd_hashes()` genau die SD-Hashes aus `all()` liefert (inklusive kaputter SD-Dateien und Daten-Blobs).
    /// Wechselt das Arbeitsverzeichnis, darum `#[ignore]`: `cargo test --lib streams::tests -- --ignored --test-threads=1`.
    #[test]
    #[ignore]
    fn sd_hashes_equal_all() {
        let dir = std::env::temp_dir().join(format!("lbry-sdtest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("blobs")).unwrap();
        std::env::set_current_dir(&dir).unwrap();
        let hex = |n: u64| format!("{:016x}{:080x}", n.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15), n);
        let mut want = std::collections::BTreeSet::new();
        for i in 0..40u64 {
            let sd = hex(i);
            let data = hex(1000 + i);
            let j = format!(
                "{{\"stream_name\":\"s{i}\",\"stream_type\":\"lbryfile\",\"stream_hash\":\"{}\",\"blobs\":[{{\"blob_hash\":\"{data}\",\"length\":10,\"blob_num\":0}}]}}",
                hex(5000 + i)
            );
            std::fs::write(format!("blobs/{sd}"), j).unwrap();
            std::fs::write(format!("blobs/{data}"), vec![7u8; 10]).unwrap();
            want.insert(sd);
        }
        // kaputte "SD"-Datei (beginnt mit {) und Dateien mit falschem Namen
        std::fs::write(format!("blobs/{}", hex(9000)), b"{kaputt").unwrap();
        std::fs::write("blobs/notes.txt", b"x").unwrap();
        for round in 0..2 {
            let old: std::collections::BTreeSet<String> = all().iter().map(|i| i.sd_hash.clone()).collect();
            let new: std::collections::BTreeSet<String> = sd_hashes().into_iter().collect();
            assert_eq!(old, want, "all() round {round}");
            assert_eq!(new, want, "sd_hashes() round {round}");
            invalidate();
        }
        // ein neuer Stream kommt dazu, einer wird gelöscht
        let sd = hex(77);
        let j = format!("{{\"stream_name\":\"neu\",\"stream_type\":\"lbryfile\",\"stream_hash\":\"{}\",\"blobs\":[]}}", hex(5999));
        std::fs::write(format!("blobs/{sd}"), j).unwrap();
        want.insert(sd);
        let gone = hex(3);
        std::fs::remove_file(format!("blobs/{gone}")).unwrap();
        want.remove(&gone);
        invalidate();
        let new: std::collections::BTreeSet<String> = sd_hashes().into_iter().collect();
        assert_eq!(new, want);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
