//! Zensus der Nodes (offenes Protokoll, siehe docs/TECHNICAL.md, Abschnitt 9; jeder Client kann mitmachen): Jeder Node kann seine Kennzahlen („wie schwer bin ich“) und eine Abdeckungskarte
//! (welche Teile des Bestands hält er) anbieten. Gefunden werden die Nodes über das DHT: Alle melden sich zweimal am Tag
//! (00:00 und 12:00 UTC) unter einem Schlüssel an, der aus Datum und Halbtag berechnet wird. Die Zahlen holt der
//! Suchende direkt beim Node, auf dem normalen Blob-Port, mit einer Sonderanfrage nach einem festen Pseudo-Hash.
//! Clients, die den Zensus nicht kennen, sehen davon nichts. Die Angaben sind nicht geprüft (jeder Node meldet sie selbst); wer es genau
//! wissen will, fordert zusätzlich Stichproben an. Umschalter: Einstellung `census_public` (Standard an, "0" = aus).
//!
//! Abdeckungskarte: 4096 Bytes, eines je Shard (die ersten 12 Bit des SD-Hashs). Jedes Byte ist die Zahl der vollständig
//! gehaltenen Streams dieses Shards, bei 255 gekappt.

use crate::claim::{from_hex, to_hex};
use crate::lbrykeys::sha384;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const SHARDS: usize = 4096;
const MAGIC: &str = "lbry-census 1";
const MAX_REPORT: usize = 64 * 1024;
/// Höchstens so viele Abfragen je IP und Stunde.
const PER_IP_HOUR: u32 = 12;

/// Fester Pseudo-Hash, nach dem gefragt wird. Kein echter Blob: Die Antwort hat denselben Rahmen wie ein Blob,
/// ihr Inhalt ist der Bericht.
pub fn pseudo_hash() -> String {
    to_hex(&sha384(b"lbry-node-census-stats-v1"))
}

/// DHT-Schlüssel für einen Halbtag.
pub fn key_for_slot(slot: &str) -> [u8; 48] {
    crate::dht::meeting_key(&format!("lbry-node-census-v1:{slot}"))
}

/// Tag und Monat aus Tagen seit 1970 (proleptischer gregorianischer Kalender).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Halbtag (UTC) als Text, z. B. "2026-12-04T12". Zwischen 00:00 und 11:59 gilt "T00", danach "T12".
pub fn slot_at(now: u64) -> String {
    let (y, m, d) = civil((now / 86_400) as i64);
    let h = if (now % 86_400) < 43_200 { "00" } else { "12" };
    format!("{y:04}-{m:02}-{d:02}T{h}")
}

pub fn shard_of(sd: &str) -> Option<usize> {
    let h = sd.get(..3)?;
    let n = usize::from_str_radix(h, 16).ok()?;
    (n < SHARDS).then_some(n)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    pub ver: String,
    /// Zeitpunkt der Messung (Sekunden seit 1970)
    pub at: u64,
    /// Laufzeit des Nodes in Sekunden
    pub up: u64,
    pub streams: u64,
    pub complete: u64,
    pub blobs: u64,
    pub bytes: u64,
    pub limit_gb: u64,
    pub cover: Vec<u8>,
}

fn clean_ver(v: &str) -> String {
    v.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')).take(24).collect()
}

impl Report {
    /// Baut den Bericht aus der Streamliste: (SD-Hash, vollständig?).
    pub fn from_streams(streams: &[(String, bool)], ver: &str, at: u64, up: u64, blobs: u64, bytes: u64, limit_gb: u64) -> Report {
        let mut cover = vec![0u8; SHARDS];
        let mut complete = 0u64;
        for (sd, done) in streams {
            if !*done {
                continue;
            }
            complete += 1;
            if let Some(s) = shard_of(sd) {
                cover[s] = cover[s].saturating_add(1);
            }
        }
        Report { ver: clean_ver(ver), at, up, streams: streams.len() as u64, complete, blobs, bytes, limit_gb, cover }
    }

    pub fn to_text(&self) -> String {
        format!(
            "{MAGIC}\nver={}\nat={}\nup={}\nstreams={}\ncomplete={}\nblobs={}\nbytes={}\nlimit_gb={}\ncover={}\n",
            clean_ver(&self.ver),
            self.at,
            self.up,
            self.streams,
            self.complete,
            self.blobs,
            self.bytes,
            self.limit_gb,
            to_hex(&self.cover)
        )
    }

    pub fn parse(bytes: &[u8]) -> Result<Report, String> {
        if bytes.len() > MAX_REPORT {
            return Err("Bericht zu groß".into());
        }
        let text = std::str::from_utf8(bytes).map_err(|_| "Bericht ist kein Text".to_string())?;
        let mut lines = text.lines();
        if lines.next() != Some(MAGIC) {
            return Err("kein Zensus-Bericht (Kennung fehlt)".into());
        }
        let mut r = Report::default();
        let mut have_cover = false;
        for l in lines {
            let Some((k, v)) = l.split_once('=') else { continue };
            let num = || v.parse::<u64>().map_err(|_| format!("Zahl ungültig: {k}"));
            match k {
                "ver" => r.ver = clean_ver(v),
                "at" => r.at = num()?,
                "up" => r.up = num()?,
                "streams" => r.streams = num()?,
                "complete" => r.complete = num()?,
                "blobs" => r.blobs = num()?,
                "bytes" => r.bytes = num()?,
                "limit_gb" => r.limit_gb = num()?,
                "cover" => {
                    if v.len() != SHARDS * 2 {
                        return Err("Abdeckungskarte hat die falsche Länge".into());
                    }
                    r.cover = from_hex(v).map_err(|_| "Abdeckungskarte ungültig".to_string())?;
                    have_cover = true;
                }
                _ => {}
            }
        }
        if !have_cover {
            return Err("Abdeckungskarte fehlt".into());
        }
        if r.complete > r.streams {
            return Err("mehr vollständige als vorhandene Streams".into());
        }
        Ok(r)
    }
}

/// Ein abgefragter Node mit seinem Bericht.
pub struct Found {
    pub addr: String,
    pub report: Report,
}

/// Fasst die Berichte zusammen (JSON). Die Adressen werden hinten gekürzt (letzte Stelle der IP), damit eine
/// weitergegebene Auswertung keine vollständigen Adressen enthält.
pub fn summarize(found: &[Found], now: u64) -> String {
    let mut sum = [0u64; 5]; // streams, complete, blobs, bytes, limit
    let mut nodes_per_shard = vec![0u32; SHARDS];
    let mut streams_per_shard = vec![0u64; SHARDS];
    for f in found {
        let r = &f.report;
        sum[0] += r.streams;
        sum[1] += r.complete;
        sum[2] += r.blobs;
        sum[3] += r.bytes;
        sum[4] += r.limit_gb;
        for (i, c) in r.cover.iter().enumerate().take(SHARDS) {
            if *c > 0 {
                nodes_per_shard[i] += 1;
                streams_per_shard[i] += *c as u64;
            }
        }
    }
    let hist = |lo: u32, hi: u32| nodes_per_shard.iter().filter(|n| **n >= lo && **n <= hi).count();
    let mut order: Vec<&Found> = found.iter().collect();
    order.sort_by(|a, b| b.report.bytes.cmp(&a.report.bytes));
    let mask = |a: &str| match a.rsplit_once('.') {
        Some((h, _)) => format!("{h}.x"),
        None => "?".to_string(),
    };
    let nodes: Vec<String> = order
        .iter()
        .take(200)
        .map(|f| {
            let r = &f.report;
            format!(
                "{{\"addr\":\"{}\",\"ver\":\"{}\",\"age_s\":{},\"up_s\":{},\"streams\":{},\"complete\":{},\"blobs\":{},\"bytes\":{},\"limit_gb\":{}}}",
                mask(&f.addr),
                r.ver,
                now.saturating_sub(r.at),
                r.up,
                r.streams,
                r.complete,
                r.blobs,
                r.bytes,
                r.limit_gb
            )
        })
        .collect();
    let mut bytes: Vec<u64> = found.iter().map(|f| f.report.bytes).collect();
    bytes.sort_unstable();
    let median = if bytes.is_empty() { 0 } else { bytes[bytes.len() / 2] };
    format!(
        "{{\"ok\":true,\"at\":{now},\"nodes\":{},\"streams\":{},\"complete\":{},\"blobs\":{},\"bytes\":{},\"limit_gb\":{},\"median_bytes\":{median},\
\"shards\":{{\"total\":{SHARDS},\"zero\":{},\"one\":{},\"two\":{},\"three_plus\":{}}},\"list\":[{}]}}",
        found.len(),
        sum[0],
        sum[1],
        sum[2],
        sum[3],
        sum[4],
        hist(0, 0),
        hist(1, 1),
        hist(2, 2),
        hist(3, u32::MAX),
        nodes.join(",")
    )
}

/// Die Karte als Zeile je Shard (Hex-Nummer, Zahl der Nodes, Summe der Streams) für Tabellenprogramme.
pub fn shard_table(found: &[Found]) -> String {
    let mut nodes = vec![0u32; SHARDS];
    let mut streams = vec![0u64; SHARDS];
    for f in found {
        for (i, c) in f.report.cover.iter().enumerate().take(SHARDS) {
            if *c > 0 {
                nodes[i] += 1;
                streams[i] += *c as u64;
            }
        }
    }
    let mut out = String::from("shard\tnodes\tstreams\n");
    for i in 0..SHARDS {
        out.push_str(&format!("{i:03x}\t{}\t{}\n", nodes[i], streams[i]));
    }
    out
}

// ------------------------------------------------------------------ Einbindung in den laufenden Node

static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// Zensus-Meldung an? Standard an, Einstellung `census_public` = "0" schaltet ab. Im Zuschauer-Modus und bei ausgeschaltetem Node nie.
pub fn public() -> bool {
    crate::settings::get("census_public").as_deref() != Some("0") && !crate::settings::viewer() && crate::settings::node_on() && !crate::limits::phone()
}

pub fn collect() -> Report {
    let infos = crate::streams::all();
    let items: Vec<(String, bool)> = infos.iter().map(|i| (i.sd_hash.clone(), i.complete())).collect();
    let (blobs, bytes) = crate::dht::local_usage();
    let limit = crate::config::NodeConfig::load("node_config.json").map(|c| c.storage_limit_gb).unwrap_or(0);
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let up = START.get().map(|s| s.elapsed().as_secs()).unwrap_or(0);
    Report::from_streams(&items, concat!("lbry-oxide-", env!("CARGO_PKG_VERSION")), at, up, blobs as u64, bytes, limit)
}

static CACHE: Mutex<Option<(Instant, Vec<u8>)>> = Mutex::new(None);
static HITS: Mutex<Option<HashMap<String, (Instant, u32)>>> = Mutex::new(None);

fn allow(ip: &str) -> bool {
    let mut g = HITS.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    if m.len() > 5000 {
        m.clear();
    }
    let e = m.entry(ip.to_string()).or_insert((Instant::now(), 0));
    if e.0.elapsed() >= Duration::from_secs(3600) {
        *e = (Instant::now(), 0);
    }
    e.1 += 1;
    e.1 <= PER_IP_HOUR
}

/// Antwort auf eine Anfrage nach dem Pseudo-Hash. `None` = nicht öffentlich oder zu viele Anfragen (der Aufrufer meldet „nicht da“).
pub fn answer(ip: &str) -> Option<Vec<u8>> {
    if !public() || !allow(ip) {
        return None;
    }
    let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((t, b)) = g.as_ref() {
        if t.elapsed() < Duration::from_secs(60) {
            return Some(b.clone());
        }
    }
    let b = collect().to_text().into_bytes();
    *g = Some((Instant::now(), b.clone()));
    Some(b)
}

/// Meldet sich stündlich unter dem Schlüssel des laufenden Halbtags an (die Einträge im DHT verfallen nach einiger Zeit).
pub fn start() {
    let _ = START.set(Instant::now());
    crate::thr::spawn(|| {
        let mut last: Option<(String, Instant)> = None;
        loop {
            crate::resources::sleep_aligned(60);
            if !public() {
                continue;
            }
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            let slot = slot_at(now);
            let due = match &last {
                Some((s, t)) => *s != slot || t.elapsed() >= Duration::from_secs(3600),
                None => true,
            };
            if !due {
                continue;
            }
            match crate::dht::census_announce(&slot) {
                Ok(n) => {
                    println!("census: angekündigt unter {slot} ({n} Nodes haben es gespeichert)");
                    last = Some((slot, Instant::now()));
                }
                Err(e) => println!("census: Ankündigung unter {slot} nicht möglich: {e}"),
            }
        }
    });
}

/// Eigene Kennzahlen und Abdeckungskarte für die Anzeige im eigenen Node (nur lokal, unabhängig von `census_public`).
pub fn mine_json() -> String {
    mine_json_of(&collect())
}

pub fn mine_json_of(r: &Report) -> String {
    let held = r.cover.iter().filter(|c| **c > 0).count();
    let max = r.cover.iter().copied().max().unwrap_or(0);
    format!(
        "{{\"ok\":true,\"streams\":{},\"complete\":{},\"blobs\":{},\"bytes\":{},\"limit_gb\":{},\"total\":{SHARDS},\"held\":{held},\"max\":{max},\"cover\":\"{}\"}}",
        r.streams, r.complete, r.blobs, r.bytes, r.limit_gb, to_hex(&r.cover)
    )
}

use std::sync::atomic::{AtomicU64, Ordering};
/// Fortschritt der laufenden Auswertung: Phase (0 aus, 1 sucht im DHT, 2 fragt Nodes ab), Adressen gesamt, abgefragt, Berichte erhalten.
static P_PHASE: AtomicU64 = AtomicU64::new(0);
static P_TOTAL: AtomicU64 = AtomicU64::new(0);
static P_DONE: AtomicU64 = AtomicU64::new(0);
static P_OK: AtomicU64 = AtomicU64::new(0);
/// Nach dieser Zeit werden keine neuen Abfragen mehr begonnen; was bis dahin da ist, wird ausgewertet.
const GATHER_LIMIT: Duration = Duration::from_secs(150);

/// Sucht die Nodes der letzten zwei Halbtage und holt ihre Berichte (bis zu 16 gleichzeitig, höchstens 600 Nodes).
pub fn gather() -> (Vec<Found>, u64) {
    P_PHASE.store(1, Ordering::Relaxed);
    P_TOTAL.store(0, Ordering::Relaxed);
    P_DONE.store(0, Ordering::Relaxed);
    P_OK.store(0, Ordering::Relaxed);
    let started = Instant::now();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut addrs: Vec<String> = Vec::new();
    for slot in [slot_at(now), slot_at(now.saturating_sub(43_200))] {
        for (ip, p) in crate::dht::census_find(&slot) {
            let a = format!("{ip}:{p}");
            if !addrs.contains(&a) {
                addrs.push(a);
            }
        }
    }
    addrs.truncate(600);
    P_TOTAL.store(addrs.len() as u64, Ordering::Relaxed);
    P_PHASE.store(2, Ordering::Relaxed);
    eprintln!("census: {} Adressen gefunden, frage ab …", addrs.len());
    let next = Mutex::new(0usize);
    let out: Mutex<Vec<Found>> = Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..16.min(addrs.len().max(1)) {
            sc.spawn(|| loop {
                let i = {
                    let mut g = next.lock().unwrap_or_else(|e| e.into_inner());
                    let i = *g;
                    *g += 1;
                    i
                };
                let Some(a) = addrs.get(i) else { break };
                if started.elapsed() >= GATHER_LIMIT {
                    eprintln!("census: Zeitgrenze erreicht, werte aus, was da ist");
                    break;
                }
                match crate::network::Network::fetch_census(a).and_then(|b| Report::parse(&b)) {
                    Ok(report) => {
                        P_OK.fetch_add(1, Ordering::Relaxed);
                        out.lock().unwrap_or_else(|e| e.into_inner()).push(Found { addr: a.clone(), report })
                    }
                    Err(e) => eprintln!("census: {a}: {e}"),
                }
                P_DONE.fetch_add(1, Ordering::Relaxed);
            });
        }
    });
    P_PHASE.store(0, Ordering::Relaxed);
    (out.into_inner().unwrap_or_default(), now)
}

static LAST: Mutex<Option<String>> = Mutex::new(None);
static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const LAST_FILE: &str = "census.json";

/// Letzte Auswertung (JSON) mit dem Feld "running".
pub fn last_json() -> String {
    let running = RUNNING.load(std::sync::atomic::Ordering::Relaxed);
    let prog = format!(
        "\"phase\":{},\"total\":{},\"done\":{},\"got\":{}",
        P_PHASE.load(Ordering::Relaxed),
        P_TOTAL.load(Ordering::Relaxed),
        P_DONE.load(Ordering::Relaxed),
        P_OK.load(Ordering::Relaxed)
    );
    let body = LAST
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .or_else(|| std::fs::read_to_string(LAST_FILE).ok())
        .filter(|b| b.starts_with('{'));
    match body {
        Some(b) => format!("{{\"running\":{running},{prog},{}", &b[1..]),
        None => format!("{{\"ok\":true,\"running\":{running},{prog},\"none\":true}}"),
    }
}

/// Startet eine Auswertung im laufenden Node (nutzt dessen DHT). Läuft höchstens eine gleichzeitig.
pub fn run_in_node() -> Result<(), String> {
    if RUNNING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return Err("Es läuft schon eine Auswertung".into());
    }
    crate::thr::spawn(|| {
        // Auch bei einem Fehler im Thread wird die Sperre wieder frei, sonst bliebe die Anzeige für immer bei "läuft".
        let r = std::panic::catch_unwind(|| {
            let (found, now) = gather();
            let json = summarize(&found, now);
            let _ = std::fs::write(LAST_FILE, &json);
            *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some(json);
        });
        if r.is_err() {
            eprintln!("census: Auswertung abgebrochen (Fehler)");
        }
        P_PHASE.store(0, Ordering::Relaxed);
        RUNNING.store(false, std::sync::atomic::Ordering::SeqCst);
    });
    Ok(())
}

/// Befehl `--census [Datei]`: DHT starten, Nodes der letzten zwei Halbtage suchen, Berichte holen, Auswertung ausgeben.
pub fn run(args: &[String]) {
    // Eigener UDP-Port und keine Ankündigung, damit der laufende Node auf demselben Rechner nicht gestört wird.
    // Wichtig: aus einem leeren Ordner starten, sonst würde die Knoten-ID (dht_node_id.txt) des laufenden Nodes geteilt.
    if std::env::var("LBRY_DHT_PORT").is_err() {
        std::env::set_var("LBRY_DHT_PORT", "5599");
    }
    std::env::set_var("LBRY_DHT_ANNOUNCE", "0");
    let port: u16 = 5555;
    crate::thr::spawn(move || crate::dht::run_with_tcp_port(port));
    if !crate::dht::wait_ready(Duration::from_secs(90)) {
        eprintln!("census: DHT hat keine Kontakte gefunden");
        return;
    }
    let (found, now) = gather();
    let json = summarize(&found, now);
    match args.first() {
        Some(path) => {
            if let Err(e) = std::fs::write(path, &json) {
                eprintln!("census: Datei schreiben: {e}");
            } else {
                eprintln!("census: Auswertung in {path}");
                let tsv = format!("{path}.shards.tsv");
                let _ = std::fs::write(&tsv, shard_table(&found));
            }
        }
        None => println!("{json}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halbtage_utc() {
        // 2026-12-04 10:05 Berlin = 09:05 UTC
        assert_eq!(slot_at(1_796_375_100), "2026-12-04T00");
        assert_eq!(slot_at(1_796_375_100 + 3 * 3600), "2026-12-04T12");
        assert_eq!(slot_at(0), "1970-01-01T00");
        assert_eq!(slot_at(43_199), "1970-01-01T00");
        assert_eq!(slot_at(43_200), "1970-01-01T12");
        assert_eq!(slot_at(951_782_400), "2000-02-29T00"); // Schaltjahr
        assert_ne!(key_for_slot("2026-12-04T00"), key_for_slot("2026-12-04T12"));
        assert_eq!(key_for_slot("2026-12-04T00"), key_for_slot("2026-12-04T00"));
        assert_eq!(pseudo_hash().len(), 96);
    }

    #[test]
    fn eigene_anzeige() {
        let s = vec![("000aaa".to_string(), true), ("000bbb".to_string(), true), ("fffccc".to_string(), true), ("123".to_string(), false)];
        let j = mine_json_of(&Report::from_streams(&s, "0.2.0", 1, 1, 3, 10, 400));
        assert!(j.contains("\"held\":2"), "{j}");
        assert!(j.contains("\"max\":2"));
        assert!(j.contains("\"complete\":3"));
        assert!(j.contains("\"total\":4096"));
    }

    #[test]
    fn shards_und_karte() {
        assert_eq!(shard_of("000abc"), Some(0));
        assert_eq!(shard_of("fffabc"), Some(4095));
        assert_eq!(shard_of("12"), None);
        assert_eq!(shard_of("xyz123"), None);
        let s = vec![
            ("0a1".to_string() + &"0".repeat(93), true),
            ("0a1".to_string() + &"1".repeat(93), true),
            ("0a1".to_string() + &"2".repeat(93), false), // unvollständig zählt nicht
            ("fff".to_string() + &"0".repeat(93), true),
        ];
        let r = Report::from_streams(&s, "0.2.0", 100, 50, 7, 9000, 400);
        assert_eq!((r.streams, r.complete), (4, 3));
        assert_eq!(r.cover[0x0a1], 2);
        assert_eq!(r.cover[0xfff], 1);
        assert_eq!(r.cover.iter().map(|c| *c as u32).sum::<u32>(), 3);
        // bei 255 gekappt
        let many: Vec<(String, bool)> = (0..300).map(|i| (format!("0a1{i:093}"), true)).collect();
        assert_eq!(Report::from_streams(&many, "x", 0, 0, 0, 0, 0).cover[0x0a1], 255);
    }

    #[test]
    fn bericht_hin_und_zurueck_und_ungueltiges() {
        let s = vec![("0a1".to_string() + &"0".repeat(93), true)];
        let r = Report::from_streams(&s, "0.2.0-test", 123, 456, 7, 8_000_000_000, 400);
        let t = r.to_text();
        assert!(t.len() < 9000, "{}", t.len());
        assert_eq!(Report::parse(t.as_bytes()).unwrap(), r);
        assert!(Report::parse(b"hallo").is_err());
        assert!(Report::parse(&vec![b'a'; MAX_REPORT + 1]).is_err());
        assert!(Report::parse(format!("{MAGIC}\nstreams=1\n").as_bytes()).unwrap_err().contains("Abdeckungskarte"));
        assert!(Report::parse(format!("{MAGIC}\nbytes=abc\ncover={}\n", "00".repeat(SHARDS)).as_bytes()).is_err());
        assert!(Report::parse(format!("{MAGIC}\ncover=00\n").as_bytes()).is_err());
        assert!(Report::parse(format!("{MAGIC}\nstreams=1\ncomplete=2\ncover={}\n", "00".repeat(SHARDS)).as_bytes()).is_err());
        // Versionstext wird bereinigt
        let bad = format!("{MAGIC}\nver=<b>1.0</b>\ncover={}\n", "00".repeat(SHARDS));
        assert_eq!(Report::parse(bad.as_bytes()).unwrap().ver, "b1.0b");
    }

    #[test]
    fn auswertung() {
        let mk = |sd: &str, bytes: u64| {
            let s = vec![(format!("{sd}{}", "0".repeat(93)), true)];
            Report::from_streams(&s, "0.2.0", 90, 10, 1, bytes, 100)
        };
        let found = vec![
            Found { addr: "1.2.3.4:5555".into(), report: mk("000", 100) },
            Found { addr: "5.6.7.8:5555".into(), report: mk("000", 300) },
            Found { addr: "9.9.9.9:5555".into(), report: mk("001", 200) },
        ];
        let j = summarize(&found, 100);
        assert!(j.contains("\"nodes\":3") && j.contains("\"bytes\":600") && j.contains("\"median_bytes\":200"), "{j}");
        // Shard 000: 2 Nodes, Shard 001: 1 Node, alle anderen 4093 leer
        assert!(j.contains("\"zero\":4094") && j.contains("\"one\":1") && j.contains("\"two\":1") && j.contains("\"three_plus\":0"), "{j}");
        assert!(j.contains("\"addr\":\"5.6.7.x\""), "{j}");
        assert!(j.find("5.6.7.x").unwrap() < j.find("9.9.9.x").unwrap(), "nach Gewicht sortiert");
        let t = shard_table(&found);
        assert!(t.contains("000\t2\t2\n") && t.contains("001\t1\t1\n"));
        assert_eq!(summarize(&[], 5).contains("\"nodes\":0"), true);
    }
}
