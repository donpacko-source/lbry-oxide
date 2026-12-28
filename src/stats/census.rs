//! Zensus der Nodes (offenes Protokoll, siehe docs/TECHNICAL.md, Abschnitt 9; jeder Client kann mitmachen). Wie viele gibt es, was halten sie
//! zusammen, und wie oft ist ein Video dabei?
//!
//! Gefunden werden die Nodes über das DHT, unter zwei Treffpunkten:
//! - Halbtag: Jeder meldet sich stündlich unter einem Schlüssel an, der aus Datum und Halbtag entsteht. Einträge verfallen nach 24 Stunden,
//!   deshalb ergeben drei Halbtage zusammen genau, wer in den letzten 24 Stunden da war.
//! - Stunde (seit 0.8.1): ein Lebenszeichen je Stunde. Zu welcher Minute es fällig ist, steckt in der Kennung des Nodes. So weiß auch der
//!   Suchende, ob es ausgeblieben ist, also wer gerade an ist. Die Schlüssel der letzten 24 Stunden zeigen, wer wann da war.
//!
//! Die Zahlen holt der Suchende beim Node selbst: auf dem gewöhnlichen Blob-Port mit einer Sonderanfrage nach einem festen Pseudo-Hash, oder auf
//! dem direkten Weg (mesh.rs), wenn von außen niemand hereinkommt. Clients, die den Zensus nicht kennen, sehen davon nichts. Die Angaben sind
//! nicht geprüft, jeder Node meldet sie selbst. Umschalter: Einstellung `census_public` (Standard an, "0" = aus).
//!
//! Abdeckungskarte: 4096 Bytes, eines je Shard (die ersten 12 Bit des SD-Hashs). Jedes Byte ist die Zahl der vollständig
//! gehaltenen Streams dieses Shards, bei 255 gekappt.
//!
//! Stichprobe (seit 0.8.1): bis zu 512 Videos je Node, nach einer für alle gleichen Rechnung ausgewählt. Wer dasselbe Video hat, nennt es also
//! auch, und daraus ergibt sich, wie viele Kopien es gibt.

use crate::census_days as days;
use crate::claim::{from_hex, to_hex};
use crate::lbrykeys::sha384;
use lbry_dht::wire::CompactPeer;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::Ipv4Addr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const SHARDS: usize = 4096;
const MAGIC: &str = "lbry-census 1";
const MAX_REPORT: usize = 64 * 1024;
/// Höchstens so viele Abfragen je IP und Stunde.
const PER_IP_HOUR: u32 = 12;
/// So viele Videos nennt die Stichprobe höchstens.
const SAMPLE: usize = 512;
/// Vor dem Hash des Videos, daraus entsteht seine Stelle in der Stichprobe. Darf sich nie ändern, sonst passen die Stichproben nicht zusammen.
const SAMPLE_SALT: &[u8] = b"lbry-oxide census sample v1";
/// Stellen sind 48 Bit lang.
const TOP: u64 = 1 << 48;
/// So viele Stunden liest die Zählung zurück, die laufende eingeschlossen. Ältere Einträge sind im LBRY-Netz verfallen.
const HOURS: u64 = 24;

/// Fester Pseudo-Hash, nach dem gefragt wird. Kein echter Blob: Die Antwort hat denselben Rahmen wie ein Blob,
/// ihr Inhalt ist der Bericht.
pub fn pseudo_hash() -> String {
    to_hex(&sha384(b"lbry-node-census-stats-v1"))
}

/// DHT-Schlüssel für einen Halbtag.
pub fn key_for_slot(slot: &str) -> [u8; 48] {
    crate::dht::meeting_key(&format!("lbry-node-census-v1:{slot}"))
}

/// DHT-Schlüssel für die Lebenszeichen einer Stunde.
fn key_for_hour(hour: &str) -> [u8; 48] {
    crate::dht::meeting_key(&format!("lbry-oxide-alive-v1:{hour}"))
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
    hour_at(now - now % 43_200)
}

/// Stunde (UTC) als Text, z. B. "2026-12-04T09".
fn hour_at(now: u64) -> String {
    let (y, m, d) = civil((now / 86_400) as i64);
    format!("{y:04}-{m:02}-{d:02}T{:02}", now % 86_400 / 3600)
}

/// Minute, zu der das Lebenszeichen dieses Nodes in jeder Stunde fällig ist.
fn minute_of(id: &[u8; 48]) -> u64 {
    u16::from_be_bytes([id[0], id[1]]) as u64 % 60
}

/// Stelle eines Videos in der Stichprobe.
fn place_of(sd: &str) -> Option<u64> {
    let raw = from_hex(sd).ok().filter(|r| r.len() == 48)?;
    let h = sha384(&[SAMPLE_SALT, &raw].concat());
    Some(h[..6].iter().fold(0, |a, b| a << 8 | *b as u64))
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
    /// Anfang der DHT-Kennung (16 Hex-Zeichen). Daran sieht der Suchende, ob unter der Adresse wirklich der steht, den er meint
    pub node: String,
    /// Stichprobe, aufsteigend. `None`: Der Node kennt sie noch nicht
    pub sample: Option<Vec<u64>>,
    /// Was dieser Node an früheren Tagen gezählt hat
    pub days: Vec<days::Day>,
}

fn clean_ver(v: &str) -> String {
    v.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')).take(24).collect()
}

impl Report {
    /// Baut den Bericht aus der Streamliste: (SD-Hash, vollständig?).
    pub fn from_streams(streams: &[(String, bool)], ver: &str, at: u64, up: u64, blobs: u64, bytes: u64, limit_gb: u64) -> Report {
        let mut cover = vec![0u8; SHARDS];
        let mut complete = 0u64;
        // Die kleinsten Stellen, die größte davon liegt obenauf
        let mut sample = std::collections::BinaryHeap::with_capacity(SAMPLE + 1);
        for (sd, done) in streams {
            if !*done {
                continue;
            }
            complete += 1;
            if let Some(s) = shard_of(sd) {
                cover[s] = cover[s].saturating_add(1);
            }
            if let Some(p) = place_of(sd) {
                sample.push(p);
                if sample.len() > SAMPLE {
                    sample.pop();
                }
            }
        }
        Report { ver: clean_ver(ver), at, up, streams: streams.len() as u64, complete, blobs, bytes, limit_gb, cover, sample: Some(sample.into_sorted_vec()), ..Default::default() }
    }

    pub fn to_text(&self) -> String {
        let mut t = format!(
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
        );
        if !self.node.is_empty() {
            t.push_str(&format!("node={}\n", self.node));
        }
        if let Some(s) = &self.sample {
            t.push_str(&format!("sample={}\n", s.iter().map(|p| format!("{p:012x}")).collect::<String>()));
        }
        if !self.days.is_empty() {
            t.push_str(&format!("days={}\n", days::to_line(&self.days)));
        }
        t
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
                "node" if v.len() == 16 && v.bytes().all(|b| b.is_ascii_hexdigit()) => r.node = v.to_ascii_lowercase(),
                "sample" => r.sample = sample_parse(v),
                "days" => r.days = days::from_line(v),
                _ => {}
            }
        }
        if !have_cover {
            return Err("Abdeckungskarte fehlt".into());
        }
        if r.complete > r.streams {
            return Err("mehr vollständige als vorhandene Streams".into());
        }
        // Mehr passt auf kein Gerät. Eine erfundene Zahl machte sonst die ganze Summe wertlos
        if r.bytes > MOST_BYTES || r.streams > MOST_STREAMS {
            return Err("unglaubwürdige Zahlen".into());
        }
        // Eine Stichprobe mit weniger Videos, als sie haben müsste, verfälschte die Kopien
        r.sample = r.sample.take().filter(|s| s.len() as u64 == r.complete.min(SAMPLE as u64));
        Ok(r)
    }
}

const MOST_BYTES: u64 = 20_000_000_000_000_000;
const MOST_STREAMS: u64 = 100_000_000;

/// Zwölf Hex-Zeichen je Video, aufsteigend und ohne Wiederholung.
fn sample_parse(v: &str) -> Option<Vec<u64>> {
    if v.len() % 12 != 0 || v.len() > SAMPLE * 12 || !v.is_ascii() {
        return None;
    }
    let l = (0..v.len()).step_by(12).map(|i| u64::from_str_radix(&v[i..i + 12], 16).ok()).collect::<Option<Vec<_>>>()?;
    l.windows(2).all(|w| w[0] < w[1]).then_some(l)
}

/// Ein Node der Zählung.
pub struct Row {
    /// 'o' offen von außen, 'd' nur auf dem direkten Weg erreichbar, 's' keine Antwort
    pub how: char,
    /// gerade an: hat sein Lebenszeichen gegeben oder eben geantwortet
    pub on: bool,
    pub me: bool,
    /// In welchen Stunden er da war. Bit 0 ist die laufende, Bit 1 die davor
    pub hours: u32,
    pub report: Option<Report>,
}

/// Wie viele Kopien es von den Videos gibt, aus den Stichproben.
#[derive(Debug, Default, PartialEq)]
struct Copies {
    /// Nodes, deren Stichprobe mitzählt
    nodes: usize,
    /// Kopien je Video der Stichprobe, in ihrer (zufälligen) Reihenfolge
    each: Vec<u32>,
}

impl Copies {
    /// Bis zu welcher Stelle eine Stichprobe vollständig ist, sagt ihr letztes Video. Verglichen wird nur, was bei allen vollständig ist.
    fn of(samples: &[&[u64]]) -> Copies {
        let end = samples.iter().filter(|s| s.len() >= SAMPLE).filter_map(|s| s.last().copied()).min().unwrap_or(TOP);
        let mut m: BTreeMap<u64, u32> = BTreeMap::new();
        for p in samples.iter().flat_map(|s| s.iter()).filter(|p| **p <= end) {
            *m.entry(*p).or_default() += 1;
        }
        Copies { nodes: samples.len(), each: m.into_values().collect() }
    }

    /// Anteil der verschiedenen Videos an allen Kopien.
    fn distinct(&self) -> f64 {
        let all: u64 = self.each.iter().map(|n| *n as u64).sum();
        if all == 0 { 1.0 } else { self.each.len() as f64 / all as f64 }
    }

    fn count(&self, f: impl Fn(u32) -> bool) -> usize {
        self.each.iter().filter(|n| f(**n)).count()
    }
}

/// Fasst die Zählung zusammen (JSON). Adressen stehen nicht darin.
pub fn summarize(rows: &[Row], at: u64) -> String {
    let told: Vec<&Report> = rows.iter().filter_map(|r| r.report.as_ref()).collect();
    let sum = |f: fn(&Report) -> u64| told.iter().map(|r| f(r)).sum::<u64>();
    let (complete, bytes) = (sum(|r| r.complete), sum(|r| r.bytes));
    let samples: Vec<&[u64]> = told.iter().filter(|r| r.complete > 0).filter_map(|r| r.sample.as_deref()).collect();
    let c = Copies::of(&samples);
    // Fehlt von einem Node die Stichprobe (vor 0.8.1), weiß niemand, wie viel davon andere auch haben
    let sure = told.iter().all(|r| r.complete == 0 || r.sample.is_some());
    let part = |n: u64| (n as f64 * c.distinct()).round() as u64;
    let how = |k: char| rows.iter().filter(|r| r.how == k).count();
    // Wer nicht antwortet und keine Stunden nennt (vor 0.8.1), wird nur gezählt: Eine Zeile ohne einen einzigen Strich sagt nichts
    let mute = |r: &Row| r.report.is_none() && r.hours == 0;
    let mut order: Vec<&Row> = rows.iter().filter(|r| !mute(r)).collect();
    order.sort_by_key(|r| (!r.me, r.report.is_none(), std::cmp::Reverse(r.report.as_ref().map_or(0, |x| x.bytes)), !r.on, std::cmp::Reverse(r.hours.count_ones())));
    // Die älteste Stunde steht vorn
    let strip = |h: u32| (0..HOURS).rev().map(|i| if h >> i & 1 == 1 { '1' } else { '0' }).collect::<String>();
    let list: Vec<String> = order
        .iter()
        .take(200)
        .map(|r| {
            let t = r.report.as_ref().map_or(String::new(), |x| format!(",\"up\":{},\"videos\":{},\"bytes\":{}", x.up, x.complete, x.bytes));
            format!("{{\"how\":\"{}\",\"on\":{},\"me\":{},\"h\":\"{}\"{t}}}", r.how, r.on, r.me, strip(r.hours))
        })
        .collect();
    let hours: Vec<String> = (0..HOURS).rev().map(|i| rows.iter().filter(|r| r.hours >> i & 1 == 1).count().to_string()).collect();
    format!(
        "{{\"ok\":true,\"v\":2,\"at\":{at},\"seen\":{},\"on\":{},\"open\":{},\"direct\":{},\"silent\":{},\"mute\":{},\"videos\":{},\"copies_all\":{complete},\"bytes\":{bytes},\"bytes_once\":{},\"sure\":{sure},\"about\":{},\
\"copies\":{{\"nodes\":{},\"one\":{},\"two\":{},\"three\":{},\"more\":{}}},\"hours\":[{}],\"list\":[{}]}}",
        rows.len(),
        rows.iter().filter(|r| r.on).count(),
        how('o'),
        how('d'),
        how('s'),
        rows.iter().filter(|r| mute(r)).count(),
        if sure { part(complete) } else { complete },
        if sure { part(bytes) } else { bytes },
        // Hat einer mehr Videos, als in die Stichprobe passen, sind die Zahlen zu den Kopien hochgerechnet
        told.iter().any(|r| r.complete > SAMPLE as u64),
        c.nodes,
        c.count(|n| n == 1),
        c.count(|n| n == 2),
        c.count(|n| n == 3),
        c.count(|n| n > 3),
        hours.join(","),
        list.join(",")
    )
}

/// Die Karte als Zeile je Shard (Hex-Nummer, Zahl der Nodes, Summe der Streams) für Tabellenprogramme.
pub fn shard_table(rows: &[Row]) -> String {
    let mut nodes = vec![0u32; SHARDS];
    let mut streams = vec![0u64; SHARDS];
    for r in rows.iter().filter_map(|r| r.report.as_ref()) {
        for (i, c) in r.cover.iter().enumerate().take(SHARDS) {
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

/// Zensus-Meldung an? Standard an, Einstellung `census_public` = "0" schaltet ab. Wer im LBRY-Netz unsichtbar sein will (auch Zuschauer-Modus,
/// Handy, ausgeschalteter Node), steht auch hier nicht.
pub fn public() -> bool {
    crate::settings::get("census_public").as_deref() != Some("0") && crate::dht::visible()
}

fn unix() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Anfang der DHT-Kennung, wie er im Bericht steht.
fn short_id(id: &[u8; 48]) -> String {
    to_hex(&id[..8])
}

/// Die Videos ohne die, die der Node für sich behält.
fn offered(all: impl Iterator<Item = (String, bool)>, hidden: &HashSet<String>) -> Vec<(String, bool)> {
    all.filter(|(sd, _)| !hidden.contains(&sd.to_ascii_lowercase())).collect()
}

pub fn collect() -> Report {
    // Was der Node niemandem anbietet (nur angesehen, oder auf „nicht anbieten“ gestellt), geht auch hier niemanden etwas an
    let hidden = crate::subs_run::not_offered();
    let items = offered(crate::streams::all().iter().map(|i| (i.sd_hash.clone(), i.complete())), &hidden);
    let (blobs, bytes) = crate::dht::local_usage();
    let limit = crate::config::NodeConfig::load("node_config.json").map(|c| c.storage_limit_gb).unwrap_or(0);
    let up = START.get().map(|s| s.elapsed().as_secs()).unwrap_or(0);
    let mut r = Report::from_streams(&items, concat!("lbry-oxide-", env!("CARGO_PKG_VERSION")), unix(), up, blobs as u64, bytes, limit);
    r.node = crate::dht::own_id().map(|id| short_id(&id)).unwrap_or_default();
    r.days = days::own(unix());
    r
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
        if t.elapsed() < Duration::from_secs(300) {
            return Some(b.clone());
        }
    }
    let b = collect().to_text().into_bytes();
    *g = Some((Instant::now(), b.clone()));
    Some(b)
}

/// So lange nach dem Start zählt der Node noch nicht von selbst, und danach so oft.
const CALM: Duration = Duration::from_secs(12 * 60);
const EVERY: u64 = 6 * 3600;

/// Ist das Lebenszeichen fällig? `last`: die Stunde des letzten.
fn sign_due(last: Option<&str>, now: u64, minute: u64) -> bool {
    match last {
        None => true,
        Some(l) if l == hour_at(now) => false,
        // Nach einer Pause (Gerät im Standby) nicht erst auf die eigene Minute warten
        Some(l) => now % 3600 / 60 >= minute || l != hour_at(now.saturating_sub(3600)),
    }
}

/// Was in welcher Stunde zuletzt gemeldet ist.
#[derive(Default)]
struct Signed {
    /// das gewöhnliche Lebenszeichen
    plain: Option<String>,
    /// der zweite Eintrag mit der iroh-ID, wenn von außen niemand hereinkommt. Oft steht der Weg dafür erst nach einer Weile
    link: Option<(String, ([u8; 32], u16))>,
}

impl Signed {
    fn tick(&mut self, now: u64) {
        let Some(me) = crate::dht::own_id() else { return };
        let (hour, minute) = (hour_at(now), minute_of(&me));
        let key = key_for_hour(&hour);
        if sign_due(self.plain.as_deref(), now, minute) {
            match crate::dht::announce_key(key) {
                Ok(n) if n > 0 => self.plain = Some(hour.clone()),
                Ok(_) => println!("census: Lebenszeichen hat niemand gespeichert, nächster Versuch in einer Minute"),
                Err(e) => println!("census: Lebenszeichen nicht möglich: {e}"),
            }
        }
        let Some(own) = crate::mesh::own() else { return self.link = None };
        let last = self.link.as_ref().filter(|x| x.1 == own).map(|x| x.0.as_str());
        if sign_due(last, now, minute) && crate::dht::announce_as(key, link_id(&own.0, &me), own.1) > 0 {
            self.link = Some((hour, own));
        }
    }
}

/// In welchen Stunden dieser Node dabei war. Seinen eigenen Eintrag zeigt ihm das LBRY-Netz nicht, deshalb merkt er es sich, auch über einen
/// Neustart hinweg.
const OWN_FILE: &str = "census_on.txt";

fn own_parse(t: &str, now: u64) -> Vec<u64> {
    let h = now / 3600;
    let mut v: Vec<u64> = t.lines().filter_map(|l| l.trim().parse().ok()).filter(|x| *x <= h && x + HOURS > h).collect();
    v.sort_unstable();
    v.dedup();
    v
}

fn own_bits(v: &[u64], now: u64) -> u32 {
    v.iter().map(|x| now / 3600 - x).filter(|i| *i < HOURS).fold(0, |m, i| m | 1 << i)
}

fn own_hours(now: u64) -> u32 {
    own_bits(&own_parse(&std::fs::read_to_string(OWN_FILE).unwrap_or_default(), now), now)
}

/// Einmal je Stunde. `last`: die zuletzt vermerkte.
fn own_note(last: &mut u64, now: u64) {
    if *last == now / 3600 {
        return;
    }
    *last = now / 3600;
    let mut v = own_parse(&std::fs::read_to_string(OWN_FILE).unwrap_or_default(), now);
    if !v.contains(last) {
        v.push(*last);
        let _ = std::fs::write(OWN_FILE, v.iter().map(|x| format!("{x}\n")).collect::<String>());
    }
}

/// Stunden, in denen ein Node lief, der seit `up` Sekunden an ist.
fn up_hours(up: u64, now: u64) -> u32 {
    (0..HOURS).filter(|i| now.saturating_sub(up) < (now / 3600 + 1 - i) * 3600).fold(0, |m, i| m | 1 << i)
}

/// Kennung des zweiten Eintrags: die iroh-ID (32 Byte), dahinter der Anfang der DHT-Kennung (16 Byte). Daran findet man die beiden zusammen.
fn link_id(iroh: &[u8; 32], me: &[u8; 48]) -> [u8; 48] {
    let mut k = [0u8; 48];
    k[..32].copy_from_slice(iroh);
    k[32..].copy_from_slice(&me[..16]);
    k
}

/// Meldet sich stündlich unter dem Schlüssel des laufenden Halbtags an, gibt stündlich ein Lebenszeichen und zählt alle sechs Stunden.
pub fn start() {
    let _ = START.set(Instant::now());
    crate::thr::spawn(|| {
        let mut last: Option<(String, Instant)> = None;
        let mut signed = Signed::default();
        let mut noted = 0;
        loop {
            crate::resources::sleep_aligned(60);
            if !public() {
                signed = Signed::default();
                continue;
            }
            let now = unix();
            own_note(&mut noted, now);
            let slot = slot_at(now);
            if last.as_ref().is_none_or(|(s, t)| *s != slot || t.elapsed() >= Duration::from_secs(3600)) {
                match crate::dht::announce_key(key_for_slot(&slot)) {
                    Ok(n) => {
                        println!("census: angekündigt unter {slot} ({n} Nodes haben es gespeichert)");
                        last = Some((slot, Instant::now()));
                    }
                    Err(e) => println!("census: Ankündigung unter {slot} nicht möglich: {e}"),
                }
            }
            signed.tick(now);
            let up = START.get().map(|s| s.elapsed()).unwrap_or_default();
            if up >= CALM && days::last(now).is_none_or(|t| now - t >= EVERY) {
                let _ = run_in_node();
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

/// So viele Nodes werden höchstens gefragt.
const MOST: usize = 600;
/// So viele zählen je Internet-Adresse. Hinter einem Router stehen selten mehr, und erfinden kann jeder beliebig viele.
const PER_IP: usize = 8;
/// So viele Minuten darf ein Lebenszeichen überfällig sein.
const GRACE: u64 = 5;

/// Ein gefundener Node, bevor er gefragt ist.
#[derive(Debug, PartialEq)]
struct Target {
    id: [u8; 48],
    at: Vec<(Ipv4Addr, u16)>,
    on: bool,
    /// wie in `Row`
    hours: u32,
    /// iroh-ID und Adresse, wenn er direkt zu erreichen ist
    iroh: Option<([u8; 32], (Ipv4Addr, u16))>,
}

/// Macht aus den Einträgen der Halbtage (`day`) und der Stunden (`hours`, die laufende zuerst) die Liste der anderen Nodes. `minute`: die laufende.
fn targets(day: &[CompactPeer], hours: &[Vec<CompactPeer>], minute: u64, me: Option<[u8; 48]>) -> Vec<Target> {
    let all = || hours.iter().enumerate().flat_map(|(i, l)| l.iter().map(move |p| (Some(i), p))).chain(day.iter().map(|p| (None, p)));
    let start = |id: &[u8; 48]| <[u8; 16]>::try_from(&id[..16]).unwrap_or_default();
    let names: HashMap<[u8; 16], [u8; 48]> = all().map(|(_, p)| p.node_id).chain(me).map(|id| (start(&id), id)).collect();
    // Eintrag mit iroh-ID: hinten steht der Anfang einer Kennung, die es hier auch gibt
    let owner = |p: &CompactPeer| p.node_id[32..].try_into().ok().and_then(|t: [u8; 16]| names.get(&t)).filter(|o| **o != p.node_id).copied();
    let mut out: Vec<Target> = Vec::new();
    let mut nr: HashMap<[u8; 48], usize> = HashMap::new();
    let mut per_ip: HashMap<Ipv4Addr, HashSet<[u8; 48]>> = HashMap::new();
    for (ago, p) in all() {
        let link = owner(p);
        let id = link.unwrap_or(p.node_id);
        if Some(id) == me {
            continue;
        }
        let known = per_ip.entry(p.ip).or_default();
        if !known.contains(&id) && known.len() >= PER_IP {
            continue;
        }
        known.insert(id);
        let k = *nr.entry(id).or_insert_with(|| {
            out.push(Target { id, at: Vec::new(), on: false, hours: 0, iroh: None });
            out.len() - 1
        });
        let t = &mut out[k];
        t.on |= ago == Some(0) || ago == Some(1) && minute_of(&id) + GRACE > minute;
        t.hours |= ago.map_or(0, |i| 1 << i);
        match link {
            // Die neueste Adresse steht zuerst da
            Some(_) if t.iroh.is_none() => t.iroh = p.node_id[..32].try_into().ok().map(|x| (x, (p.ip, p.tcp_port))),
            Some(_) => {}
            None if !t.at.contains(&(p.ip, p.tcp_port)) => t.at.push((p.ip, p.tcp_port)),
            None => {}
        }
    }
    // Das Lebenszeichen dieser Stunde kann noch ausstehen
    out.iter_mut().for_each(|t| t.hours |= t.on as u32);
    out.sort_by_key(|t| !t.on);
    out.truncate(MOST);
    out
}

/// Fragt einen Node, zuerst auf dem Blob-Port, dann direkt. `taken`: Adressen, unter denen schon ein anderer geantwortet hat.
fn ask(t: &Target, taken: &Mutex<HashSet<(Ipv4Addr, u16)>>) -> (char, Option<Report>) {
    let right = |b: Vec<u8>| Report::parse(&b).and_then(|r| if r.node.is_empty() || r.node == short_id(&t.id) { Ok(r) } else { Err("dort steht ein anderer Node".into()) });
    for a in t.at.iter().take(3) {
        if taken.lock().unwrap_or_else(|e| e.into_inner()).contains(a) {
            continue;
        }
        match crate::network::Network::fetch_census(&format!("{}:{}", a.0, a.1)).and_then(right) {
            Ok(r) if taken.lock().unwrap_or_else(|e| e.into_inner()).insert(*a) => return ('o', Some(r)),
            Ok(_) => {}
            Err(e) => eprintln!("census: {}:{}: {e}", a.0, a.1),
        }
    }
    if let Some((id, at)) = &t.iroh {
        match crate::mesh::note(id, (*at).into(), &pseudo_hash()).and_then(right) {
            Ok(r) => return ('d', Some(r)),
            Err(e) => eprintln!("census: direkt nicht erreicht: {e}"),
        }
    }
    ('s', None)
}

/// Schlägt alle Schlüssel nach, sechs zugleich, am Handy drei: Manche Mobilfunknetze sperren nach vielen Anfragen auf einmal. `None`: Darauf hat auch beim zweiten Versuch niemand geantwortet.
fn find_keys(keys: &[[u8; 48]]) -> Vec<Option<Vec<CompactPeer>>> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Mutex<Vec<Option<Vec<CompactPeer>>>> = Mutex::new(vec![None; keys.len()]);
    std::thread::scope(|sc| {
        for _ in 0..if crate::limits::phone() { 3 } else { 6 } {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(k) = keys.get(i) else { break };
                let l = crate::dht::census_find(*k).or_else(|| crate::dht::census_find(*k));
                out.lock().unwrap_or_else(|e| e.into_inner())[i] = l;
            });
        }
    });
    out.into_inner().unwrap_or_default()
}

/// Sucht die Nodes der letzten 24 Stunden und holt ihre Berichte (bis zu 16 gleichzeitig). `None`: Das LBRY-Netz hat nicht geantwortet.
pub fn gather() -> Option<(Vec<Row>, u64)> {
    P_PHASE.store(1, Ordering::Relaxed);
    P_TOTAL.store(0, Ordering::Relaxed);
    P_DONE.store(0, Ordering::Relaxed);
    P_OK.store(0, Ordering::Relaxed);
    let started = Instant::now();
    let now = unix();
    // Erst die Stunden, dann die Halbtage
    let back = |n: u64, step: u64| (0..n).map(move |i| now.saturating_sub(i * step));
    let keys: Vec<[u8; 48]> = back(HOURS, 3600).map(|t| key_for_hour(&hour_at(t))).chain(back(3, 43_200).map(|t| key_for_slot(&slot_at(t)))).collect();
    let mut got = find_keys(&keys);
    let days = got.split_off(HOURS as usize).into_iter().collect::<Option<Vec<_>>>()?.concat();
    // Ohne die laufende und die vorige Stunde lässt sich nicht sagen, wer an ist. Fehlt eine ältere, bleibt sie leer
    if got[0].is_none() || got[1].is_none() {
        return None;
    }
    let hours: Vec<Vec<CompactPeer>> = got.into_iter().map(Option::unwrap_or_default).collect();
    let me = crate::dht::own_id();
    let todo = targets(&days, &hours, now % 3600 / 60, me);
    P_TOTAL.store(todo.len() as u64, Ordering::Relaxed);
    P_PHASE.store(2, Ordering::Relaxed);
    eprintln!("census: {} Nodes gefunden, {} mit Lebenszeichen, frage sie …", todo.len(), todo.iter().filter(|t| t.on).count());
    let (next, taken) = (std::sync::atomic::AtomicUsize::new(0), Mutex::new(HashSet::new()));
    let out: Mutex<Vec<Row>> = Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..16.min(todo.len()) {
            sc.spawn(|| loop {
                let Some(t) = todo.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                let late = started.elapsed() >= GATHER_LIMIT;
                let (how, report) = if late { ('s', None) } else { ask(t, &taken) };
                P_OK.fetch_add(report.is_some() as u64, Ordering::Relaxed);
                // Wer antwortet, sagt auch, seit wann er an ist. Das füllt Lücken
                let hours = t.hours | report.as_ref().map_or(0, |r| up_hours(r.up, now));
                out.lock().unwrap_or_else(|e| e.into_inner()).push(Row { how, on: t.on || report.is_some(), me: false, hours, report });
                P_DONE.fetch_add(1, Ordering::Relaxed);
            });
        }
    });
    P_PHASE.store(0, Ordering::Relaxed);
    let mut rows = out.into_inner().unwrap_or_default();
    if public() && me.is_some() {
        let open = crate::way::reach().unwrap_or_else(crate::way::hint);
        let report = collect();
        rows.push(Row { how: if crate::way::now().mesh { 'd' } else if open { 'o' } else { 's' }, on: true, me: true, hours: own_hours(now) | up_hours(report.up, now), report: Some(report) });
    }
    Some((rows, now))
}

static LAST: Mutex<Option<String>> = Mutex::new(None);
static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const LAST_FILE: &str = "census.json";

static ERROR: Mutex<&str> = Mutex::new("");

/// Letzte Auswertung (JSON) mit dem Feld "running".
pub fn last_json() -> String {
    let running = RUNNING.load(std::sync::atomic::Ordering::Relaxed);
    let prog = format!(
        "\"error\":\"{}\",\"phase\":{},\"total\":{},\"done\":{},\"got\":{}",
        ERROR.lock().unwrap_or_else(|e| e.into_inner()),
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
        // Dateien von vor 0.8.1 haben andere Felder
        .filter(|b| b.starts_with("{\"ok\":true,\"v\":2,"));
    match body {
        Some(b) => format!("{{\"running\":{running},{prog},{}", &b[1..]),
        None => format!("{{\"ok\":true,\"running\":{running},{prog},\"none\":true}}"),
    }
}

/// Verlauf für die Kurve.
pub fn days_json() -> String {
    days::json(unix())
}

/// Startet eine Auswertung im laufenden Node (nutzt dessen DHT). Läuft höchstens eine gleichzeitig.
pub fn run_in_node() -> Result<(), String> {
    if RUNNING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return Err("Es läuft schon eine Auswertung".into());
    }
    crate::thr::spawn(|| {
        // Auch bei einem Fehler im Thread wird die Sperre wieder frei, sonst bliebe die Anzeige für immer bei "läuft".
        let r = std::panic::catch_unwind(|| {
            let Some((rows, now)) = gather() else {
                *ERROR.lock().unwrap_or_else(|e| e.into_inner()) = "Das LBRY-Netz ist gerade nicht erreichbar";
                return;
            };
            *ERROR.lock().unwrap_or_else(|e| e.into_inner()) = "";
            let json = summarize(&rows, now);
            days::add(now, rows.len() as u32, rows.iter().filter(|r| r.on).count() as u32);
            days::learn(rows.iter().filter(|r| !r.me).filter_map(|r| r.report.as_ref()).map(|r| &r.days[..]), now);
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

/// Befehl `--census [Datei]`: DHT starten, Nodes der letzten 24 Stunden suchen, Berichte holen, Auswertung ausgeben.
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
    let Some((rows, now)) = gather() else {
        eprintln!("census: Das LBRY-Netz hat nicht geantwortet");
        return;
    };
    let json = summarize(&rows, now);
    match args.first() {
        Some(path) => {
            if let Err(e) = std::fs::write(path, &json) {
                eprintln!("census: Datei schreiben: {e}");
            } else {
                eprintln!("census: Auswertung in {path}");
                let tsv = format!("{path}.shards.tsv");
                let _ = std::fs::write(&tsv, shard_table(&rows));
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
    fn stichprobe_im_bericht() {
        let sd = |n: usize| crate::claim::to_hex(&sha384(&n.to_be_bytes()));
        let s: Vec<(String, bool)> = (0..700).map(|i| (sd(i), i % 7 != 0)).collect();
        let mut r = Report::from_streams(&s, "lbry-oxide-0.8.1", 1, 2, 3, 4, 5);
        let l = r.sample.clone().unwrap();
        assert_eq!((r.complete, l.len()), (600, SAMPLE));
        assert!(l.windows(2).all(|w| w[0] < w[1]) && l[SAMPLE - 1] < TOP);
        // genau die kleinsten Stellen der vollständigen
        let mut all: Vec<u64> = s.iter().filter(|x| x.1).map(|x| place_of(&x.0).unwrap()).collect();
        all.sort_unstable();
        assert_eq!(l, all[..SAMPLE]);
        r.node = "0011223344556677".into();
        r.days = vec![days::Day { day: 20_000, seen: 3, on: 2 }];
        let t = r.to_text();
        assert!(t.len() < 15_000, "{}", t.len());
        assert_eq!(Report::parse(t.as_bytes()).unwrap(), r);
        // Unpassendes kostet nur die Stichprobe, nicht den Bericht
        for bad in [t.replace("sample=", "sample=0"), t.replace("complete=600", "complete=601").replace("streams=700", "streams=900").replace("sample=", "sample=000000000000")] {
            assert_eq!(Report::parse(bad.as_bytes()).unwrap().sample, None);
        }
        assert!(Report::parse(t.replace("bytes=4", "bytes=99999999999999999").as_bytes()).is_err());
        assert_eq!(Report::parse(t.replace("node=0011", "node=xx11").as_bytes()).unwrap().node, "");
        // Die Stelle eines Videos ist für alle gleich und bleibt es
        assert_eq!(place_of(&sd(1)), Some(0x136c_f621_0a3b));
        assert_eq!(place_of("abc"), None);
    }

    #[test]
    fn was_niemandem_angeboten_wird_fehlt() {
        let sd = |n: usize| crate::claim::to_hex(&sha384(&n.to_be_bytes()));
        let hidden: HashSet<String> = [sd(1), sd(3)].into();
        // Groß geschriebene Hashes sind dieselben
        let l = offered([(sd(1).to_uppercase(), true), (sd(2), true), (sd(3), false), (sd(4), false)].into_iter(), &hidden);
        assert_eq!(l, vec![(sd(2), true), (sd(4), false)]);
        let r = Report::from_streams(&l, "x", 1, 2, 3, 4, 5);
        assert_eq!((r.streams, r.complete, r.sample.unwrap()), (2, 1, vec![place_of(&sd(2)).unwrap()]));
        assert_eq!(r.cover.iter().map(|c| *c as u32).sum::<u32>(), 1);
    }

    #[test]
    fn kopien_aus_den_stichproben() {
        let of = |v: &[&[u64]]| {
            let c = Copies::of(v);
            (c.each.len(), c.count(|n| n == 1), c.count(|n| n == 2), c.count(|n| n > 2))
        };
        assert_eq!(of(&[]), (0, 0, 0, 0));
        assert_eq!(of(&[&[1, 2, 3], &[2, 3, 4], &[3]]), (4, 2, 1, 1));
        // Eine volle Stichprobe reicht nur bis zu ihrem letzten Video, dahinter lässt sich nichts vergleichen
        let full: Vec<u64> = (0..SAMPLE as u64).map(|i| i * 10).collect();
        assert_eq!(of(&[&full, &[0, 10, 99_999]]), (SAMPLE, SAMPLE - 2, 2, 0));
        assert_eq!(Copies::of(&[&[1, 2], &[2, 3]]).distinct(), 0.75);
        // Zwei große Bestände, ein Drittel gemeinsam: Die Schätzung trifft
        let mut rnd = 7u64;
        let mut next = || {
            rnd = rnd.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            rnd >> 16
        };
        let all: Vec<u64> = (0..50_000).map(|_| next()).collect();
        let low = |v: &[u64]| {
            let mut v = v.to_vec();
            v.sort_unstable();
            v.truncate(SAMPLE);
            v
        };
        let (a, b) = (low(&all[..30_000]), low(&all[20_000..]));
        let c = Copies::of(&[&a, &b]);
        let (once, twice) = (c.count(|n| n == 1) as f64, c.count(|n| n == 2) as f64);
        assert!((twice / (once + twice) - 0.2).abs() < 0.05, "{once} {twice}");
        assert!((60_000.0 * c.distinct() - 50_000.0).abs() < 2500.0, "{}", c.distinct());
    }

    fn peer(id: [u8; 48], ip: [u8; 4], port: u16) -> CompactPeer {
        CompactPeer { ip: Ipv4Addr::from(ip), tcp_port: port, node_id: id }
    }

    #[test]
    fn aus_eintraegen_werden_nodes() {
        let id = |n: u8| [n; 48]; // Minute von [n; 48]: n*257 % 60
        assert_eq!((minute_of(&id(1)), minute_of(&id(4))), (17, 8));
        let day = [peer(id(1), [45, 0, 0, 1], 5555), peer(id(1), [45, 0, 0, 9], 5555), peer(id(2), [45, 0, 0, 2], 4444), peer(id(3), [45, 0, 0, 3], 1)];
        let hour = vec![peer(id(1), [45, 0, 0, 9], 5555), peer(link_id(&[77; 32], &id(1)), [45, 0, 0, 9], 7843)];
        // 4 ist um :08 fällig, 5 um :25
        assert_eq!(minute_of(&id(5)), 25);
        let before = vec![peer(id(4), [45, 0, 0, 4], 5555), peer(id(5), [45, 0, 0, 5], 5555), peer(link_id(&[88; 32], &id(5)), [45, 0, 0, 5], 7843)];
        // Vor drei Stunden war 1 noch unter der alten Adresse da, und 2 war an
        let older = vec![peer(id(2), [45, 0, 0, 2], 4444), peer(link_id(&[77; 32], &id(1)), [45, 0, 0, 1], 7843)];
        let hours = [hour, before, vec![], older];
        let t = targets(&day, &hours, 20, None);
        let on = |t: &[Target]| t.iter().filter(|x| x.on).map(|x| x.id[0]).collect::<Vec<_>>();
        assert_eq!((t.len(), on(&t)), (5, vec![1, 5]), "4 hätte sich um :08 melden müssen");
        assert_eq!((t[0].at.clone(), t[0].iroh), (vec![("45.0.0.9".parse().unwrap(), 5555), ("45.0.0.1".parse().unwrap(), 5555)], Some(([77; 32], ("45.0.0.9".parse().unwrap(), 7843)))));
        assert_eq!(t[1].iroh.map(|x| x.0), Some([88; 32]));
        // Bit 0 ist die laufende Stunde. 5 ist an, sein Lebenszeichen dieser Stunde steht noch aus
        let bits = |n: u8| t.iter().find(|x| x.id[0] == n).unwrap().hours;
        assert_eq!((bits(1), bits(2), bits(3), bits(4), bits(5)), (0b1001, 0b1000, 0, 0b10, 0b11));
        assert_eq!(on(&targets(&day, &hours, 12, None)), vec![1, 4, 5], "fünf Minuten Nachsicht");
        // Der eigene Node steht nicht dabei, auch wenn das LBRY-Netz ihm nur den Eintrag mit der iroh-ID zeigt
        let mine = [vec![peer(link_id(&[99; 32], &id(6)), [45, 0, 0, 6], 7843)]];
        assert_eq!(targets(&[], &mine, 0, Some(id(6))), vec![]);
        assert_eq!(targets(&day, &hours, 20, Some(id(1))).len(), 4);
        // Erfundene Nodes: höchstens acht je Adresse
        let many: Vec<CompactPeer> = (10..60).map(|n| peer(id(n), [45, 0, 0, 7], 5000 + n as u16)).collect();
        assert_eq!(targets(&many, &[], 0, None).len(), PER_IP);
        assert_eq!(targets(&[], &[], 0, None), vec![]);
    }

    #[test]
    fn stunden_an() {
        let now = 1_796_375_100; // 09:05 UTC
        // Eben gestartet: nur die laufende Stunde. Seit 5 Minuten: gerade noch dieselbe, seit 6 auch die davor
        assert_eq!((up_hours(0, now), up_hours(300, now), up_hours(360, now), up_hours(2 * 3600, now)), (1, 1, 0b11, 0b111));
        assert_eq!(up_hours(30 * 86_400, now), (1 << HOURS) - 1);
        // Gemerkte Stunden: Altes, Doppeltes, Zukünftiges und Unlesbares fällt weg
        let h = now / 3600;
        let v = own_parse(&format!("{}\n{h}\n{}\nx\n{}\n{}\n{}\n", h - 2, h - 2, h - 23, h - 24, h + 1), now);
        assert_eq!(v, vec![h - 23, h - 2, h]);
        assert_eq!(own_bits(&v, now), 1 << 23 | 0b101);
    }

    #[test]
    fn lebenszeichen_faellig() {
        let h = 1_796_375_100 / 3600 * 3600;
        assert!(sign_due(None, h + 5, 40), "gleich nach dem Start");
        assert!(!sign_due(Some(&hour_at(h)), h + 59 * 60, 40), "einmal je Stunde");
        let next = h + 3600;
        assert!(!sign_due(Some(&hour_at(h)), next + 39 * 60, 40) && sign_due(Some(&hour_at(h)), next + 40 * 60, 40));
        assert!(sign_due(Some(&hour_at(h)), h + 3 * 3600, 40), "nach einer Pause sofort");
        assert_eq!(hour_at(h), "2026-12-04T09");
    }

    #[test]
    fn auswertung() {
        let sd = |n: usize| crate::claim::to_hex(&sha384(&n.to_be_bytes()));
        let mk = |v: std::ops::Range<usize>, ver: &str, bytes: u64| {
            let s: Vec<(String, bool)> = v.map(|n| (sd(n), true)).collect();
            Some(Report::from_streams(&s, ver, 90, 10, 1, bytes, 100))
        };
        let row = |how, on, me, report| Row { how, on, me, hours: on as u32 | 0b110, report };
        let mut rows = vec![row('o', true, false, mk(0..10, "lbry-oxide-0.8.1", 300)), row('d', true, false, mk(5..15, "lbry-oxide-0.10.0", 500)), row('s', false, false, None), row('o', true, true, mk(5..6, "lbry-oxide-0.8.1", 80)), row('s', true, false, None)];
        let j = summarize(&rows, 100);
        let has = |j: &str, l: &[&str]| l.iter().for_each(|x| assert!(j.contains(x), "{x} in {j}"));
        // 21 Kopien von 15 verschiedenen Videos: 10 einmal, 4 zweimal, 1 dreimal
        has(&j, &["\"v\":2,", "\"seen\":5,\"on\":4,\"open\":2,\"direct\":1,\"silent\":2,\"mute\":0,", "\"videos\":15,\"copies_all\":21,\"bytes\":880,\"bytes_once\":629,\"sure\":true", "\"about\":false,\"copies\":{\"nodes\":3,\"one\":10,\"two\":4,\"three\":1,\"more\":0}", ",5,5,4],\"list\""]);
        has(&j, &["\"list\":[{\"how\":\"o\",\"on\":true,\"me\":true,\"h\":\"000000000000000000000111\",\"up\":10,\"videos\":1,\"bytes\":80},{\"how\":\"d\","]);
        has(&j, &["{\"how\":\"s\",\"on\":true,\"me\":false,\"h\":\"000000000000000000000111\"},{\"how\":\"s\",\"on\":false,\"me\":false,\"h\":\"000000000000000000000110\"}]"]);
        assert!(crate::hub::parse_json(&j).is_ok());
        // Ein älterer Node ohne Stichprobe: Was doppelt ist, weiß dann niemand
        let mut old = mk(0..3, "lbry-oxide-0.8.0", 20).unwrap();
        old.sample = None;
        rows.push(row('o', true, false, Some(old)));
        has(&summarize(&rows, 100), &["\"videos\":24,\"copies_all\":24,\"bytes\":900,\"bytes_once\":900,\"sure\":false", "\"copies\":{\"nodes\":3,"]);
        has(&summarize(&[], 5), &["\"seen\":0,", "\"videos\":0,", "0,0],\"list\":[]"]);
        // Ohne Antwort und ohne Stunden: nur in der Zahl
        rows.push(Row { how: 's', on: false, me: false, hours: 0, report: None });
        let j = summarize(&rows, 100);
        has(&j, &["\"seen\":7,", "\"silent\":3,\"mute\":1,"]);
        assert_eq!(j.matches("\"how\":").count(), 6);
        // Mehr Videos als Platz in der Stichprobe: hochgerechnet
        has(&summarize(&[row('o', true, false, mk(0..600, "x", 5))], 5), &["\"videos\":600,", "\"about\":true"]);
        let t = shard_table(&rows);
        assert_eq!(t.lines().count(), 1 + SHARDS);
    }
}
