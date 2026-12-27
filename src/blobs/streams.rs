//! Streams aus den lokalen SD-Blobs: Titel, Größe, Fortschritt. Nur lesend.

use crate::blobex::{decode_sd, SdBlob};
use crate::stats::json_str;
use std::io::Read;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;
use std::sync::Mutex;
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
    f.take(1024 * 1024).read_to_end(&mut rest).ok()?;
    let mut raw = vec![b'{'];
    raw.extend_from_slice(&rest);
    let sd = decode_sd(&raw).ok()?;
    if sd.stream_hash.trim().is_empty() {
        return None;
    }
    Some(sd)
}

/// Unveränderliche Angaben eines Streams (Titel, Daten-Blobs mit Länge). SD-Blobs ändern sich nie (Name = Hash),
/// deshalb wird jede Datei nur einmal gelesen und entschlüsselt; danach kostet eine Abfrage nur noch das Zählen der Blob-Dateien.
pub struct Meta {
    pub title: String,
    /// Daten-Blobs als rohe 48 Byte (SHA-384) mit Länge. Als Text wären es etwa dreimal so viele Bytes im Speicher.
    pub blobs: Vec<([u8; 48], u64)>,
    /// Einträge, deren Hash kein gültiger SHA-384-Hex ist: nur gezählt (es kann dazu keine Datei geben).
    pub bad: usize,
    pub bad_size: u64,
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

static METAS: Mutex<Option<HashMap<String, std::sync::Arc<Meta>>>> = Mutex::new(None);
static META_ENTRIES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const META_MAX_ENTRIES: usize = 1_000_000;
const META_MAX_STREAMS: usize = 30_000;

pub fn meta(hash: &str) -> Option<std::sync::Arc<Meta>> {
    if let Ok(g) = METAS.lock() {
        if let Some(m) = g.as_ref().and_then(|m| m.get(hash)) {
            return Some(m.clone());
        }
    }
    let sd = read_sd(hash)?;
    let mut blobs = Vec::new();
    let (mut bad, mut bad_size) = (0usize, 0u64);
    for e in sd.blobs.iter().filter(|e| e.length != 0 && !e.blob_hash.trim().is_empty()) {
        match h48(e.blob_hash.trim()) {
            Some(h) => blobs.push((h, e.length)),
            None => {
                bad += 1;
                bad_size += e.length;
            }
        }
    }
    blobs.shrink_to_fit();
    let m = std::sync::Arc::new(Meta { title: title(&sd), blobs, bad, bad_size });
    if let Ok(mut g) = METAS.lock() {
        let c = g.get_or_insert_with(Default::default);
        // Grenze nach Blob-Einträgen (rund 56 Byte je Eintrag, also etwa 56 MB) und Streams. Ist sie erreicht, fliegt die Hälfte raus,
        // nicht alles auf einmal: sonst liest jeder Durchlauf bei sehr vielen Streams wieder jede SD-Datei neu.
        let add = m.blobs.len();
        if META_ENTRIES.load(Ordering::Relaxed) + add > META_MAX_ENTRIES || c.len() >= META_MAX_STREAMS {
            let drop: Vec<String> = c.keys().take(c.len() / 2 + 1).cloned().collect();
            let mut freed = 0usize;
            for k in drop {
                if let Some(x) = c.remove(&k) {
                    freed += x.blobs.len();
                }
            }
            META_ENTRIES.fetch_sub(freed.min(META_ENTRIES.load(Ordering::Relaxed)), Ordering::Relaxed);
        }
        if c.insert(hash.to_string(), m.clone()).is_none() {
            META_ENTRIES.fetch_add(add, Ordering::Relaxed);
        }
    }
    Some(m)
}

pub fn info(hash: &str) -> Option<Info> {
    let m = meta(hash)?;
    let mut total = m.bad;
    let mut have = 0;
    let mut size = m.bad_size;
    for (h, len) in &m.blobs {
        total += 1;
        size += *len;
        if crate::shelf::exists(&hex48(h)) {
            have += 1;
        }
    }
    Some(Info { sd_hash: hash.to_string(), title: m.title.clone(), size, have, total })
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
static ALL_CACHE: Mutex<Option<(Instant, Vec<Info>)>> = Mutex::new(None);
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

/// Fertige Streams werden bei einem Durchlauf nicht Blob für Blob neu geprüft (das waren über 150 000 Dateiabfragen,
/// rund 1,6 s CPU je Abruf), sondern höchstens alle 10 Minuten oder wenn `invalidate()` die Liste für ungültig erklärt.
const COMPLETE_TTL: Duration = Duration::from_secs(600);
static COMPLETE_CACHE: Mutex<Option<HashMap<String, (Instant, u64, Info)>>> = Mutex::new(None);
const MAP_TTL: Duration = Duration::from_secs(3);

fn name_key(name: &str) -> u64 {
    u64::from_str_radix(&name[..16], 16).unwrap_or(0)
}

/// `Some(false)`, wenn die Datei nicht mit `{` beginnt.
fn starts_with_brace(name: &str) -> Option<bool> {
    let mut f = crate::shelf::open(name).ok()?;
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
    if let Ok(g) = COMPLETE_CACHE.lock() {
        if let Some((t, gn, i)) = g.as_ref().and_then(|m| m.get(name)) {
            if *gn == gen && t.elapsed() < COMPLETE_TTL {
                return Some(i.clone());
            }
        }
    }
    let i = info(name)?;
    if i.complete() {
        if let Ok(mut g) = COMPLETE_CACHE.lock() {
            g.get_or_insert_with(HashMap::new).insert(name.to_string(), (Instant::now(), gen, i.clone()));
        }
    } else if let Ok(mut g) = COMPLETE_CACHE.lock() {
        if let Some(m) = g.as_mut() {
            m.remove(name);
        }
    }
    Some(i)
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
        v.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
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
    v.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    v
}

/// Für die Diagnose: große Mengen im Speicher als `[[Name, Anzahl, geschätzte Bytes], ...]`. Bytes grob (Tabellen-Aufschlag eingerechnet).
/// Eine Menge, die gerade von einem Durchlauf benutzt wird, fehlt in diesem Moment.
pub fn mem_json() -> String {
    let mut rows: Vec<String> = Vec::new();
    if let Ok(g) = METAS.lock() {
        if let Some(m) = g.as_ref() {
            let blobs: usize = m.values().map(|x| x.blobs.len()).sum();
            rows.push(format!("[\"streams.meta\",{},{}]", m.len(), blobs * 56 + m.len() * 250));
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

pub fn all() -> Vec<Info> {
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
    let v = scan();
    if let Ok(mut g) = ALL_MTIME.lock() {
        *g = mt.map(|m| (m, Instant::now()));
    }
    if let Ok(mut g) = ALL_CACHE.lock() {
        *g = Some((Instant::now(), v.clone()));
    }
    v
}

/// Ergebnis 4 s gemerkt: mehrere offene Oberflächen fragen dauernd und bauten jedes Mal denselben Text neu (2000+ Streams).
static JC: Mutex<Option<(Instant, String)>> = Mutex::new(None);

/// Etwas zu einem Video ist anders (gesichert, aufgehoben): den Text neu bauen.
pub fn json_stale() {
    *JC.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

pub fn json() -> String {
    if let Ok(g) = JC.lock() {
        if let Some((t, s)) = g.as_ref() {
            if t.elapsed() < Duration::from_secs(4) {
                return s.clone();
            }
        }
    }
    let out = json_build();
    if let Ok(mut g) = JC.lock() {
        *g = Some((Instant::now(), out.clone()));
    }
    out
}

fn json_build() -> String {
    let noann = crate::subs_run::no_announce();
    let (pins, seen) = (crate::pins::all(), crate::seen::all());
    let items: Vec<String> = all()
        .iter()
        .map(|i| {
            format!(
                "{{\"sd\":{},\"title\":{},\"size\":{},\"have\":{},\"total\":{},\"complete\":{},\"offer\":{}{}{}}}",
                json_str(&i.sd_hash),
                json_str(&i.title),
                i.size,
                i.have,
                i.total,
                i.complete(),
                !noann.contains(&i.sd_hash.to_ascii_lowercase()),
                if pins.contains(&i.sd_hash) { ",\"pin\":true" } else { "" },
                if seen.contains_key(&i.sd_hash) && !pins.contains(&i.sd_hash) { ",\"seen\":true" } else { "" }
            )
        })
        .collect();
    format!("[{}]", items.join(","))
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
    let rec: HashMap<[u8; 48], (u32, u64)> = crate::stats::deliveries_recent().into_iter().filter_map(|(h, c, a)| h48(h.trim()).map(|k| (k, (c, a)))).collect();
    if !rec.is_empty() {
        for i in all().iter() {
            let (mut n, mut ago) = (0u32, u64::MAX);
            if let Some((c, a)) = h48(&i.sd_hash.to_ascii_lowercase()).and_then(|k| rec.get(&k)) {
                n += c;
                ago = ago.min(*a);
            }
            if let Some(m) = meta(&i.sd_hash) {
                for (h, _) in &m.blobs {
                    if let Some((c, a)) = rec.get(h) {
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
    crate::network::cancel_stream(&sd_hash); // laufenden Download dieses Streams stoppen
    crate::seen::forget(&sd_hash);
    crate::stats::job_drop(&sd_hash);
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
            let old: std::collections::BTreeSet<String> = all().into_iter().map(|i| i.sd_hash).collect();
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
