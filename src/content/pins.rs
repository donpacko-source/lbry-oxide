//! Langfristig sichern: Der Node lädt ein Video ganz, löscht es nie von selbst, prüft es regelmäßig und zählt, wie viele andere es noch haben.
//!
//!  * `pins.tsv`: eine Zeile je Video. `pin_channels.tsv`: Kanäle, aus denen alles gesichert wird, auch was neu dazukommt.
//!  * Schutz: Volles Speicher-Limit (`evict_run`) und Zuschauer-Modus (`viewer`) lassen alles aus `guarded` in Ruhe. Über die API lässt sich
//!    Gesichertes nur ausdrücklich löschen (`?pinned=1`).
//!  * Laden: was jemand antippt, sofort. Der Rest nacheinander, im Mobilnetz gar nicht. Für die Videos eines gesicherten Kanals wird nie etwas
//!    anderes gelöscht. Bietet gerade niemand ein Stück an, versucht es der Node mit wachsenden Pausen weiter.
//!  * Prüfen: alle 30 Tage jedes Stück lesen und mit seinem Namen vergleichen. Schäden repariert `scrub.rs`.
//!  * Zählen: Das LBRY-Netz nennt, wer das Video anbietet. Eigene Adressen zählen nicht (`dht::count_others`), und Server, die sich dort nicht
//!    melden, zum Beispiel die von Odysee, auch nicht.

use crate::hub::{Json, WINDOW};
use crate::stats::json_str;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

const FILE: &str = "pins.tsv";
const CHANS: &str = "pin_channels.tsv";
const MAX: usize = 100_000;
const MAX_CHANS: usize = 200;
const HOUR: u64 = 3600;
const DAY: u64 = 24 * HOUR;
/// So oft wird ein gesichertes Video ganz gelesen und geprüft.
const CHECK_EVERY: u64 = 30 * DAY;
/// Höchstens so viele Bytes je Sekunde liest die Prüfung.
const CHECK_RATE: f64 = 10e6;
/// Kanäle auf Neues ansehen, und seltener ganz durchgehen.
const LOOK_EVERY: u64 = 6 * HOUR;
const FULL_EVERY: u64 = 7 * DAY;

#[derive(Clone, Default, Debug, PartialEq)]
struct Pin {
    at: u64,
    /// von Hand gesichert
    hand: bool,
    /// gehört zu einem gesicherten Kanal (`cid`)
    chan: bool,
    /// einzeln wieder herausgenommen, obwohl der Kanal gesichert ist
    off: bool,
    /// kam mit einer ganzen Liste. Dafür wird, wie bei Kanälen, nichts anderes gelöscht
    list: bool,
    size: u64,
    /// Veröffentlicht am, laut Claim
    rt: u64,
    claim: String,
    cid: String,
    /// zuletzt ganz geprüft, 0 = noch nie
    checked: u64,
    /// So viele andere bieten es an, -1 = noch nicht gefragt
    others: i64,
    asked: u64,
    tries: u32,
    next: u64,
    ch: String,
    title: String,
    /// Alles da, und wenn nicht: So viele Bytes fehlen. Beides nur im Speicher, siehe `recheck`.
    done: bool,
    left: u64,
}

impl Pin {
    /// Von Hand angetippt: kommt zuerst dran und darf Platz schaffen lassen.
    fn tapped(&self) -> bool {
        self.hand && !self.list
    }
}

#[derive(Clone, Default, Debug, PartialEq)]
struct Chan {
    id: String,
    at: u64,
    /// zuletzt auf Neues angesehen und zuletzt ganz durchgegangen
    looked: u64,
    full: u64,
    name: String,
    /// Der Suchserver antwortet nicht, nächster Versuch dann. Nur im Speicher.
    wait: u64,
}

#[derive(Default)]
struct State {
    pins: HashMap<String, Pin>,
    chans: Vec<Chan>,
    dirty: bool,
}

static ST: Mutex<Option<State>> = Mutex::new(None);
static PORT: AtomicU16 = AtomicU16::new(0);
static RUNNING: AtomicBool = AtomicBool::new(false);
/// `recheck` ist seit dem Start schon einmal gelaufen.
static KNOWN: AtomicBool = AtomicBool::new(false);
/// Es ist etwas dazugekommen oder weggefallen: gleich nachsehen, was zu laden ist.
static FRESH: (Mutex<bool>, Condvar) = (Mutex::new(true), Condvar::new());
/// Diese Videos sieht gerade jemand an: zuerst nach ihnen fragen.
static ASK: (Mutex<VecDeque<String>>, Condvar) = (Mutex::new(VecDeque::new()), Condvar::new());

fn now() -> u64 {
    crate::blobtrack::now()
}

fn read(file: &str) -> String {
    std::fs::read(file).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(|| State { pins: parse_pins(&read(FILE)), chans: parse_chans(&read(CHANS)), dirty: false }))
}

fn clean(s: &str, max: usize) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).take(max).collect::<String>().trim().to_string()
}

fn hex40(s: &str) -> String {
    Some(s.trim().to_ascii_lowercase()).filter(|s| crate::subs::is_hex40(s)).unwrap_or_default()
}

fn parse_pins(t: &str) -> HashMap<String, Pin> {
    t.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.splitn(14, '\t').collect();
            if p.len() != 14 || !crate::streams::is_hash(p[0]) {
                return None;
            }
            let n = |i: usize| p[i].parse::<u64>().unwrap_or(0);
            let pin = Pin {
                at: n(1),
                hand: p[2].contains('h'),
                chan: p[2].contains('c'),
                off: p[2].contains('x'),
                list: p[2].contains('l'),
                size: n(3),
                rt: n(4),
                claim: hex40(p[5]),
                cid: hex40(p[6]),
                checked: n(7),
                others: p[8].parse().unwrap_or(-1),
                asked: n(9),
                tries: n(10) as u32,
                next: n(11),
                ch: p[12].into(),
                title: p[13].into(),
                done: false,
                left: n(3),
            };
            Some((p[0].to_string(), pin))
        })
        .collect()
}

fn pins_text(m: &HashMap<String, Pin>) -> String {
    let mut v: Vec<(&String, &Pin)> = m.iter().collect();
    v.sort_by_key(|(sd, p)| (p.at, *sd));
    v.iter()
        .map(|(sd, p)| {
            let f: String = [(p.hand, 'h'), (p.chan, 'c'), (p.off, 'x'), (p.list, 'l')].iter().filter(|x| x.0).map(|x| x.1).collect();
            format!(
                "{sd}\t{}\t{f}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                p.at,
                p.size,
                p.rt,
                p.claim,
                p.cid,
                p.checked,
                p.others,
                p.asked,
                p.tries,
                p.next,
                clean(&p.ch, 80),
                clean(&p.title, 160)
            )
        })
        .collect()
}

fn parse_chans(t: &str) -> Vec<Chan> {
    t.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.splitn(5, '\t').collect();
            let n = |i: usize| p[i].parse::<u64>().unwrap_or(0);
            (p.len() == 5 && !hex40(p[0]).is_empty()).then(|| Chan { id: hex40(p[0]), at: n(1), looked: n(2), full: n(3), name: p[4].into(), wait: 0 })
        })
        .collect()
}

fn chans_text(v: &[Chan]) -> String {
    v.iter().map(|c| format!("{}\t{}\t{}\t{}\t{}\n", c.id, c.at, c.looked, c.full, clean(&c.name, 80))).collect()
}

fn write(file: &str, text: &str) -> Result<(), String> {
    let tmp = format!("{file}.tmp");
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, file)).map_err(|e| format!("{file}: {e}"))
}

/// Unter der Sperre schreiben, damit nie ein alter Stand einen neueren überholt.
fn save(s: &mut State) -> Result<(), String> {
    crate::streams::json_stale();
    write(CHANS, &chans_text(&s.chans))?;
    write(FILE, &pins_text(&s.pins))?;
    s.dirty = false;
    Ok(())
}

/// Ist dieses Video gesichert?
pub fn has(sd: &str) -> bool {
    with(|s| s.pins.get(sd).is_some_and(|p| !p.off))
}

/// Alle gesicherten Videos.
pub fn all() -> HashSet<String> {
    with(|s| s.pins.iter().filter(|x| !x.1.off).map(|x| x.0.clone()).collect())
}

/// Alles, was der Node nie von selbst löscht: Gesichertes, was „Seltenes sichern“ geholt hat, und eigene Uploads.
pub fn guarded() -> HashSet<String> {
    let mut v = all();
    v.extend(crate::keeper::held());
    v.extend(crate::wallet_run::published_sd_hashes());
    v.extend(crate::upload_run::prepared());
    v
}

fn complete(sd: &str) -> bool {
    matches!(crate::streams::info(sd), Some(i) if i.complete())
}

/// Lässt sich gerade sagen, was da ist und was fehlt? Ist der Ordner leer, obwohl schon etwas vollständig war, fehlt das Laufwerk.
/// Dann soll nicht alles noch einmal geladen werden.
fn ready() -> bool {
    crate::scrub::ready() || !crate::volumes::job_running() && !with(|s| s.pins.values().any(|p| p.checked > 0))
}

/// Bytes, die von `size` noch fehlen.
fn missing(size: u64, have: usize, total: usize) -> u64 {
    size / total.max(1) as u64 * (total - have.min(total)) as u64
}

/// Pause nach dem n-ten vergeblichen Versuch.
fn pause(tries: u32) -> u64 {
    match tries {
        0 | 1 => HOUR / 6,
        2 => HOUR,
        3 => 6 * HOUR,
        4 => DAY,
        _ => 3 * DAY,
    }
}

/// Platz bis zum Speicher-Limit. Videos aus Kanälen lassen etwas übrig, sonst könnte der Node nichts anderes mehr laden.
fn free(hand: bool) -> u64 {
    let lim = crate::config::NodeConfig::limit_gb() << 30;
    let keep = if hand { lim / 100 } else { (lim / 20).min(20 << 30) };
    (lim - keep).saturating_sub(crate::seen::used_by_others())
}

/// Passt das noch? Was jemand von Hand sichert, darf wie jeder andere Download Platz schaffen lassen, wenn das eingeschaltet ist.
fn fits(size: u64, hand: bool) -> bool {
    (size <= free(hand) || hand && crate::evict_run::enabled()) && crate::resources::room_for(size)
}

/// Lädt, bis alles da ist oder gerade nicht mehr geht.
fn load(sd: &str) {
    let had = crate::streams::info(sd).map_or(0, |i| i.have);
    crate::network::download_job(PORT.load(Ordering::Relaxed), sd.to_string());
    let (i, t) = (crate::streams::info(sd), now());
    with(|s| {
        let Some(p) = s.pins.get_mut(sd) else { return };
        s.dirty = true;
        match i {
            Some(i) if i.complete() => {
                (p.done, p.left, p.size, p.tries, p.next) = (true, 0, i.size, 0, 0);
                if had == 0 {
                    p.checked = t; // jedes Stück wurde eben beim Ankommen geprüft
                }
            }
            i => {
                p.done = false;
                p.left = i.map_or(p.size, |i| missing(p.size, i.have, i.total));
                // Angehalten ist kein Fehlversuch
                if !crate::pause::is(sd) {
                    p.tries += 1;
                }
                p.next = t + pause(p.tries);
            }
        }
    });
}

fn nudge() {
    *FRESH.0.lock().unwrap_or_else(|e| e.into_inner()) = true;
    FRESH.1.notify_all();
}

/// Wartet höchstens so lange, bis `nudge` ruft.
fn nudged(max: Duration) -> bool {
    let g = FRESH.0.lock().unwrap_or_else(|e| e.into_inner());
    let mut g = FRESH.1.wait_timeout_while(g, max, |x| !*x).unwrap_or_else(|e| e.into_inner()).0;
    std::mem::take(&mut *g)
}

/// Neu ansehen, was ganz da ist. Auch Gesichertes kann Lücken bekommen: Beschädigte Stücke gelten als fehlend.
fn recheck() {
    if !ready() {
        return;
    }
    let list = crate::streams::all();
    let there: HashMap<&str, (usize, usize, u64)> = list.iter().map(|i| (i.sd_hash.as_str(), (i.have, i.total, i.size))).collect();
    with(|s| {
        for (sd, p) in s.pins.iter_mut() {
            let (have, total, size) = there.get(sd.as_str()).copied().unwrap_or((0, 0, 0));
            let done = total > 0 && have == total;
            if total > 0 {
                p.size = size;
            }
            if p.done && !done {
                (p.tries, p.next) = (0, 0);
            }
            p.done = done;
            p.left = if total == 0 { p.size } else { missing(p.size, have, total) };
        }
    });
    KNOWN.store(true, Ordering::Relaxed);
}

/// Was als Nächstes zu laden ist: von Hand Gesichertes zuerst, dann das mit den wenigsten Fehlversuchen, dann das Neueste.
fn next_load(pins: &HashMap<String, Pin>, t: u64, chans_too: bool, fits: impl Fn(u64, bool) -> bool) -> Option<String> {
    pins.iter()
        .filter(|(_, p)| !p.done && !p.off && p.next <= t && (p.tapped() || chans_too) && fits(p.left, p.tapped()))
        .min_by_key(|(sd, p)| (!p.tapped(), p.tries, Reverse(p.rt), *sd))
        .map(|x| x.0.clone())
}

/// Ein Video nach dem anderen. `false`: Gerade ist nichts zu tun.
fn load_one() -> bool {
    if !crate::settings::node_on() || crate::droid::hold() || crate::limits::pressure() || !ready() {
        return false;
    }
    let (t, mine, rest, evict) = (now(), free(true), free(false), crate::evict_run::enabled());
    // Ein Zuschauer will außer dem, was er selbst antippt, nichts auf dem Gerät
    let next = with(|s| next_load(&s.pins, t, !crate::settings::viewer(), |size, hand| size <= if hand { mine } else { rest } || hand && evict));
    let Some(sd) = next else { return false };
    let wait = |secs: u64| with(|s| s.pins.get_mut(&sd).map(|p| p.next = t + secs));
    if complete(&sd) {
        with(|s| s.pins.get_mut(&sd).map(|p| (p.done, p.left) = (true, 0)));
    } else if !crate::resources::room_for(with(|s| s.pins.get(&sd).map_or(0, |p| p.left))) {
        wait(HOUR / 6);
    } else if crate::stats::job_start(&sd) {
        load(&sd);
    } else {
        wait(20); // lädt schon
    }
    true
}

fn load_loop() {
    let (mut checked, mut idle) = (Instant::now(), 0);
    loop {
        if nudged(Duration::from_secs(idle)) || checked.elapsed() > Duration::from_secs(3600) {
            recheck();
            checked = Instant::now();
        }
        idle = if load_one() { 0 } else { 15 };
    }
}

// ───────────── Kanäle ─────────────

fn look_loop() {
    loop {
        std::thread::sleep(Duration::from_secs(5));
        if crate::settings::viewer() || !crate::settings::node_on() || crate::droid::hold() {
            continue;
        }
        let t = now();
        if let Some(id) = with(|s| s.chans.iter().find(|c| c.wait <= t && c.looked + LOOK_EVERY <= t).map(|c| c.id.clone())) {
            if let Err(()) = look(&id) {
                with(|s| s.chans.iter_mut().filter(|c| c.id == id).for_each(|c| c.wait = now() + HOUR / 4));
            }
        }
    }
}

/// Einen Kanal durchgehen: beim ersten Mal und einmal in der Woche ganz, sonst nur, bis Bekanntes kommt. `Err`: Der Suchserver antwortet nicht.
fn look(id: &str) -> Result<(), ()> {
    let t = now();
    let Some((full, since, name)) = with(|s| s.chans.iter().find(|c| c.id == id).map(|c| (c.full + FULL_EVERY <= t, c.at, c.name.clone()))) else { return Ok(()) };
    let gone = || !with(|s| s.chans.iter().any(|c| c.id == id));
    let mut before = 0;
    'all: loop {
        let (mut off, mut oldest, mut more) = (0u64, 0u64, false);
        while !gone() {
            let n = (WINDOW - off).min(20) as usize;
            let page = (0..3u64).find_map(|k| {
                std::thread::sleep(Duration::from_secs(3 * k));
                crate::hub::passing(|| crate::hub::channel_page(id, off, n, "release_time", before)).ok()
            });
            let a = page.ok_or(())?;
            if a.items.is_empty() {
                more = crate::hub::cut_off(a.total, off, true);
                break;
            }
            // Was seitdem von Hand gelöscht wurde, soll nicht wiederkommen
            let by_hand = crate::dellog::by_hand_since(since);
            let (mut fresh, mut meta) = (0, Vec::new());
            for r in &a.items {
                if r.info.release_time > 0 {
                    oldest = r.info.release_time;
                }
                let sd = r.info.sd_hash.to_ascii_lowercase();
                // Was Geld kostet und nicht gekauft ist, bleibt außen vor
                if !crate::streams::is_hash(&sd) || by_hand.contains(&sd) || r.info.fee.is_some() && !crate::pay::bought(&r.claim_id) {
                    continue;
                }
                let new = Pin { size: r.info.size, rt: r.info.release_time, claim: hex40(&r.claim_id), cid: id.into(), title: clean(&r.info.title, 160), ..Pin::default() };
                if with(|s| put(s, &sd, new, false)) {
                    fresh += 1;
                    let m = crate::meta_store::Meta { t: r.info.title.clone(), th: r.info.thumbnail_url.clone(), ch: name.clone(), cid: id.into(), rt: r.info.release_time, id: hex40(&r.claim_id) };
                    meta.push((sd, m));
                }
            }
            if fresh > 0 {
                crate::meta_store::fill(meta);
                nudge();
            }
            off += a.items.len() as u64;
            if !full && fresh == 0 {
                break 'all;
            }
            if off >= a.total.min(WINDOW) {
                more = crate::hub::cut_off(a.total, off, false);
                break;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        if !more || oldest == 0 || before > 0 && oldest + 1 >= before {
            break;
        }
        before = oldest + 1;
    }
    with(|s| {
        for c in s.chans.iter_mut().filter(|c| c.id == id) {
            c.looked = t;
            if full {
                c.full = t;
            }
        }
        let _ = save(s);
    });
    Ok(())
}

/// Ein Video in die Liste nehmen. `true`: Es war noch nicht gesichert.
fn put(s: &mut State, sd: &str, new: Pin, hand: bool) -> bool {
    let chan = s.chans.iter().find(|c| c.id == new.cid).map(|c| c.name.clone());
    if !hand && chan.is_none() || !s.pins.contains_key(sd) && s.pins.len() >= MAX {
        return false;
    }
    let p = s.pins.entry(sd.to_string()).or_insert_with(|| Pin { at: now(), others: -1, off: true, left: new.size, ..Pin::default() });
    let was = !p.off;
    if new.list {
        // Was schon gesichert ist, bleibt, wie es ist
        if !was {
            (p.hand, p.list, p.off, p.tries, p.next) = (true, true, false, 0, 0);
        }
    } else if hand {
        (p.hand, p.list, p.off, p.tries, p.next) = (true, false, false, 0, 0);
    } else if !p.chan {
        (p.chan, p.off) = (true, false);
    }
    // Leere Angaben überschreiben nichts
    for (a, b) in [(&mut p.claim, new.claim), (&mut p.cid, new.cid), (&mut p.title, new.title), (&mut p.ch, chan.unwrap_or(new.ch))] {
        if !b.is_empty() {
            *a = b;
        }
    }
    for (a, b) in [(&mut p.size, new.size), (&mut p.rt, new.rt)] {
        if b > 0 {
            *a = b;
        }
    }
    s.dirty = true;
    !was && !p.off
}

pub fn channel_add(id: &str, name: &str) -> Result<String, String> {
    let id = hex40(id);
    if id.is_empty() {
        return Err("Kanal-ID muss 40 Hex-Zeichen haben".into());
    }
    if crate::settings::viewer() {
        return Err("Im Zuschauer-Modus behält der Node nichts. Schalte ihn zuerst um.".into());
    }
    with(|s| {
        if s.chans.iter().any(|c| c.id == id) {
            return Ok(());
        }
        if s.chans.len() >= MAX_CHANS {
            return Err(format!("Mehr als {MAX_CHANS} Kanäle gehen nicht"));
        }
        s.chans.push(Chan { id, at: now(), name: clean(name.trim().trim_start_matches('@'), 80), ..Chan::default() });
        save(s)
    })?;
    run();
    Ok("{\"ok\":true}".into())
}

/// Den Kanal nicht mehr sichern. Die Videos bleiben liegen, einzeln Gesichertes bleibt gesichert.
pub fn channel_del(id: &str) -> Result<String, String> {
    let id = hex40(id);
    with(|s| {
        s.chans.retain(|c| c.id != id);
        s.pins.retain(|_, p| {
            p.chan &= p.cid != id;
            p.chan || p.hand
        });
        save(s)
    })?;
    Ok("{\"ok\":true}".into())
}

// ───────────── einzelne Videos ─────────────

/// `{"items":[{"sd","size","claim","cid","ch","title","rt"}]}`: von Hand sichern. Lädt sofort, was fehlt.
/// Mit `"list":true` ist es eine fremde oder eigene Liste: Sie lädt nach allem Angetippten, und es wird nie etwas anderes dafür gelöscht.
pub fn add(body: &str) -> Result<String, String> {
    let j = crate::hub::parse_json(body)?;
    let Some(Json::Arr(v)) = j.get("items") else { return Err("„items“ fehlt".into()) };
    let many = matches!(j.get("list"), Some(Json::Bool(true)));
    if many && crate::settings::viewer() {
        return Err("Im Zuschauer-Modus behält der Node nichts. Schalte ihn zuerst um.".into());
    }
    let mut list = Vec::new();
    for x in v.iter().take(1000) {
        let t = |k: &str| x.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let n = |k: &str| x.get(k).and_then(|v| v.as_f64()).filter(|v| (0.0..9e15).contains(v)).unwrap_or(0.0) as u64;
        let sd = t("sd").trim().to_ascii_lowercase();
        if crate::streams::is_hash(&sd) {
            let ch = clean(t("ch").trim().trim_start_matches('@'), 80);
            list.push((sd, Pin { size: n("size"), rt: n("rt"), claim: hex40(&t("claim")), cid: hex40(&t("cid")), ch, title: clean(&t("title"), 160), list: many, ..Pin::default() }));
        }
    }
    if list.is_empty() {
        return Err("Hash muss 96 Hex-Zeichen haben".into());
    }
    let sds: Vec<String> = list.iter().map(|x| x.0.clone()).collect();
    let added = with(|s| {
        let n = list.into_iter().filter(|(sd, p)| put(s, sd, p.clone(), true)).count();
        save(s).map(|_| n)
    })?;
    for sd in &sds {
        crate::onramp_cache::forget_stream(sd); // gehört ab jetzt uns und läuft nicht mehr ab
    }
    run();
    ask_soon(sds.iter().take(20));
    let open: Vec<String> = sds.into_iter().filter(|sd| !complete(sd)).collect();
    // Eins, das jemand antippt, lädt auch im Mobilnetz. Eine ganze Auswahl wartet dort auf WLAN
    if !many && (open.len() == 1 || !crate::droid::hold()) {
        for sd in open.into_iter().take(3) {
            if fits(with(|s| s.pins.get(&sd).map_or(0, |p| p.left)), true) && crate::stats::job_start(&sd) {
                crate::thr::spawn(move || load(&sd));
            }
        }
    }
    nudge();
    Ok(format!("{{\"ok\":true,\"added\":{added}}}"))
}

/// Dateien (Hash, Größe, Titel), die eine andere Funktion selbst geladen hat: „Alle Versionen sichern“ bei Software.
pub fn protect<'a>(files: impl Iterator<Item = (&'a str, u64, &'a str)>) {
    with(|s| {
        for (sd, size, title) in files {
            put(s, sd, Pin { size, title: clean(title, 160), ..Pin::default() }, true);
        }
        let _ = save(s);
    });
    run();
    nudge();
}

/// Nicht mehr sichern. Das Video bleibt liegen.
pub fn remove(sd: &str) -> Result<String, String> {
    let sd = sd.trim().to_ascii_lowercase();
    with(|s| {
        if let Some(p) = s.pins.get_mut(&sd).filter(|p| p.chan) {
            (p.hand, p.off) = (false, true); // Beim nächsten Durchgang durch den Kanal soll es nicht wiederkommen
        } else {
            s.pins.remove(&sd);
        }
        save(s)
    })?;
    Ok("{\"ok\":true}".into())
}

// ───────────── zählen und prüfen ─────────────

fn ask_soon<'a>(sds: impl Iterator<Item = &'a String>) {
    let mut q = ASK.0.lock().unwrap_or_else(|e| e.into_inner());
    for sd in sds {
        if q.len() < 60 && !q.contains(sd) {
            q.push_back(sd.clone());
        }
    }
    ASK.1.notify_all();
}

fn next_ask(max: Duration) -> Option<String> {
    let g = ASK.0.lock().unwrap_or_else(|e| e.into_inner());
    ASK.1.wait_timeout_while(g, max, |q| q.is_empty()).unwrap_or_else(|e| e.into_inner()).0.pop_front()
}

/// Wie viele andere haben es? Antwortet das LBRY-Netz nicht, ist danach eine halbe Minute Ruhe.
fn ask(sd: &str) {
    static QUIET: Mutex<Option<Instant>> = Mutex::new(None);
    let mut quiet = QUIET.lock().unwrap_or_else(|e| e.into_inner());
    if quiet.is_some_and(|t| t.elapsed() < Duration::from_secs(30)) {
        return;
    }
    let n = if crate::dht::wait_ready(Duration::from_secs(5)) { crate::dht::count_others(sd) } else { None };
    *quiet = if n.is_none() { Some(Instant::now()) } else { None };
    with(|s| {
        if let (Some(n), Some(p)) = (n, s.pins.get_mut(sd)) {
            (p.others, p.asked) = (n as i64, now());
            s.dirty = true;
        }
    });
}

/// Reihum: Seltenes alle drei Tage, alles andere jede Woche.
fn due_ask() -> Option<String> {
    let t = now();
    let due = |p: &Pin| !p.off && p.asked + if p.others < 2 { 3 * DAY } else { 7 * DAY } <= t;
    with(|s| s.pins.iter().filter(|x| due(x.1)).min_by_key(|x| x.1.asked).map(|x| x.0.clone()))
}

fn check_one() {
    let t = now();
    let due = |p: &Pin| p.done && !p.off && p.checked + CHECK_EVERY <= t && p.next <= t;
    let Some(sd) = with(|s| s.pins.iter().filter(|x| due(x.1)).min_by_key(|x| x.1.checked).map(|x| x.0.clone())) else { return };
    let r = crate::scrub::check_stream(&sd, |bytes, took| {
        // Zwischendurch antworten, wenn jemand eine Karte öffnet, und der Platte Luft lassen
        while let Some(x) = next_ask(Duration::ZERO) {
            ask(&x);
        }
        std::thread::sleep(Duration::from_secs_f64(bytes as f64 / CHECK_RATE).saturating_sub(took));
        crate::scrub::days() > 0 && crate::settings::node_on()
    });
    with(|s| {
        let Some(p) = s.pins.get_mut(&sd) else { return };
        s.dirty = true;
        match r {
            Some(0) => p.checked = now(),
            Some(_) => p.next = now() + DAY, // Schäden behebt die Bestandsprüfung, danach noch einmal ansehen
            None => p.next = now() + HOUR,
        }
    });
}

fn care_loop() {
    let mut saved = Instant::now();
    loop {
        // Auf dem Handy nur fragen, wenn jemand hinsieht
        let still = crate::limits::phone() || !crate::settings::node_on();
        let wanted = next_ask(Duration::from_secs(if still { 120 } else { 6 }));
        if let Some(sd) = wanted.or_else(|| due_ask().filter(|_| !still)) {
            ask(&sd);
        }
        if !still && crate::scrub::days() > 0 {
            check_one();
        }
        // Prüf- und Zähldaten lassen sich neu holen. Lange Listen deshalb seltener schreiben
        with(|s| {
            if s.dirty && saved.elapsed() > Duration::from_secs(600 + s.pins.len() as u64 / 20) {
                saved = Instant::now();
                let _ = save(s);
            }
        });
    }
}

fn run() {
    if !RUNNING.swap(true, Ordering::Relaxed) {
        crate::thr::spawn(load_loop);
        crate::thr::spawn(look_loop);
        crate::thr::spawn(care_loop);
    }
}

pub fn start(port: u16) {
    PORT.store(port, Ordering::Relaxed);
    if with(|s| !s.pins.is_empty() || !s.chans.is_empty()) {
        run();
    }
}

// ───────────── Anzeige ─────────────

fn row(sd: &str, p: &Pin) -> String {
    let (have, total) = if p.done { (0, 0) } else { crate::streams::info(sd).map_or((0, 0), |i| (i.have, i.total)) };
    format!(
        "{{\"sd\":\"{sd}\",\"pin\":true,\"hand\":{},\"chan\":{},\"done\":{},\"have\":{have},\"total\":{total},\"size\":{},\"rt\":{},\"claim\":\"{}\",\"cid\":\"{}\",\"ch\":{},\"title\":{},\"checked\":{},\"others\":{},\"asked\":{},\"tries\":{},\"next\":{}}}",
        p.hand,
        p.chan,
        p.done,
        p.size,
        p.rt,
        p.claim,
        p.cid,
        json_str(&p.ch),
        json_str(&p.title),
        p.checked,
        p.others,
        p.asked,
        p.tries,
        p.next
    )
}

/// Worauf das Laden gerade wartet: "" | off | wifi | space
fn waiting(open: &[(u64, bool)]) -> &'static str {
    if open.is_empty() {
        ""
    } else if !crate::settings::node_on() {
        "off"
    } else if crate::droid::hold() {
        "wifi"
    } else if !open.iter().any(|(left, hand)| fits(*left, *hand)) {
        "space"
    } else {
        ""
    }
}

/// Ein Video, für die Karte am Player. Fragt neu nach den anderen, wenn die Antwort älter als zehn Minuten ist.
pub fn one(sd: &str) -> Result<String, String> {
    let sd = sd.trim().to_ascii_lowercase();
    if !crate::streams::is_hash(&sd) {
        return Err("Hash muss 96 Hex-Zeichen haben".into());
    }
    if !has(&sd) {
        return Ok("{\"ok\":true,\"pin\":false}".into());
    }
    let done = complete(&sd);
    let Some(p) = with(|s| {
        s.pins.get_mut(&sd).map(|p| {
            p.done = done;
            p.clone()
        })
    }) else {
        return Ok("{\"ok\":true,\"pin\":false}".into());
    };
    if p.asked + 600 <= now() {
        ask_soon(std::iter::once(&sd));
    }
    let wait = if done { "" } else { waiting(&[(p.left, p.tapped())]) };
    Ok(format!("{{\"ok\":true,\"now\":{},\"wait\":\"{wait}\",{}", now(), &row(&sd, &p)[1..]))
}

/// Die ganze Liste: erst was noch lädt (die ersten fünf), dann `n` fertige ab `off`, das Seltenste zuerst.
pub fn json(off: usize, n: usize) -> String {
    if n > 0 && !KNOWN.load(Ordering::Relaxed) {
        recheck();
    }
    let running = crate::stats::running_hashes();
    let old = now().saturating_sub(DAY);
    let sum = sums();
    let (loading, items, need, chans, sums) = with(|s| {
        let (mut done, mut open): (Vec<_>, Vec<_>) = s.pins.iter().filter(|x| !x.1.off).partition(|x| x.1.done);
        done.sort_unstable_by_key(|(sd, p)| (if p.others < 0 { i64::MAX } else { p.others }, Reverse(p.rt), *sd));
        open.sort_unstable_by_key(|(sd, p)| (!running.contains(sd), !p.tapped(), p.tries, Reverse(p.rt), *sd));
        let own = |v: &[(&String, &Pin)]| v.iter().map(|(sd, p)| (sd.to_string(), (*p).clone())).collect::<Vec<_>>();
        let mut per: HashMap<&str, [u64; 4]> = HashMap::new();
        for (_, p) in done.iter().chain(&open).filter(|x| x.1.chan) {
            let c = per.entry(&p.cid).or_default();
            for (a, b) in c.iter_mut().zip([1, p.size, p.done as u64, if p.done { p.size } else { 0 }]) {
                *a += b;
            }
        }
        let chans: Vec<String> = s
            .chans
            .iter()
            .map(|c| {
                let [k, b, kd, bd] = per.get(c.id.as_str()).copied().unwrap_or_default();
                format!("{{\"id\":\"{}\",\"name\":{},\"looked\":{},\"wait\":{},\"count\":{k},\"bytes\":{b},\"have\":{kd},\"have_bytes\":{bd}}}", c.id, json_str(&c.name), c.looked, c.wait)
            })
            .collect();
        let sums = (done.len(), done.iter().map(|x| x.1.size).sum::<u64>(), open.iter().map(|x| x.1.left).sum::<u64>());
        (own(&open[..open.len().min(5)]), own(&done[off.min(done.len())..off.saturating_add(n).min(done.len())]), open.iter().map(|x| (x.1.left, x.1.tapped())).collect::<Vec<_>>(), chans, sums)
    });
    ask_soon(items.iter().filter(|x| x.1.asked < old).take(20).map(|x| &x.0));
    let rows = |v: &[(String, Pin)]| v.iter().map(|(sd, p)| row(sd, p)).collect::<Vec<_>>().join(",");
    format!(
        "{{\"ok\":true,\"now\":{},\"count\":{},\"bytes\":{},\"open\":{},\"open_bytes\":{},{sum},\"wait\":\"{}\",\"viewer\":{},\"channels\":[{}],\"loading\":[{}],\"items\":[{}]}}",
        now(),
        sums.0,
        sums.1,
        need.len(),
        sums.2,
        waiting(&need),
        crate::settings::viewer(),
        chans.join(","),
        rows(&loading),
        rows(&items)
    )
}

/// Ein Eintrag der ganzen Liste: selbst Gesichertes und dazu, was „Seltenes sichern“ geholt hat (`kept`).
struct Entry {
    sd: String,
    pin: Pin,
    kept: bool,
    /// Dateiname im Stream, sagt etwas über die Art
    file: String,
}

fn entries() -> Vec<Entry> {
    let list = crate::streams::all();
    let there: HashMap<&str, &crate::streams::Info> = list.iter().map(|i| (i.sd_hash.as_str(), i)).collect();
    let mut v: Vec<Entry> = with(|s| s.pins.iter().filter(|x| !x.1.off).map(|(sd, p)| Entry { sd: sd.clone(), pin: p.clone(), kept: false, file: String::new() }).collect());
    let mine: HashSet<String> = v.iter().map(|e| e.sd.clone()).collect();
    let mut seen = HashSet::new();
    for (at, sd, size, holders, title) in crate::keeper::rows() {
        if let Some(i) = there.get(sd.as_str()).filter(|_| !mine.contains(&sd) && seen.insert(sd.clone())) {
            let pin = Pin { at, size: size.max(i.size), others: holders as i64, asked: at, title, done: i.complete(), ..Pin::default() };
            v.push(Entry { sd, pin, kept: true, file: String::new() });
        }
    }
    for e in v.iter_mut() {
        e.file = there.get(e.sd.as_str()).map(|i| i.title.clone()).unwrap_or_default();
        if e.pin.title.is_empty() || e.pin.ch.is_empty() {
            let m = crate::meta_store::get(&e.sd).unwrap_or_default();
            for (a, b) in [(&mut e.pin.title, m.t), (&mut e.pin.ch, m.ch.trim_start_matches('@').to_string())] {
                if a.is_empty() {
                    *a = b;
                }
            }
        }
        if e.pin.title.is_empty() {
            e.pin.title = e.file.clone();
        }
    }
    v
}

/// Beschädigt oder unvollständig geworden: Es war schon einmal ganz geprüft, jetzt fehlt etwas.
fn broken(p: &Pin) -> bool {
    !p.done && p.checked > 0
}

/// Zahlen über alles Gesicherte, als Teil der Antwort von `json`.
fn sums() -> String {
    let (t, list, kept) = (now(), crate::streams::all(), crate::keeper::rows());
    let there: HashMap<&str, u64> = if kept.is_empty() { HashMap::new() } else { list.iter().map(|i| (i.sd_hash.as_str(), i.size)).collect() };
    with(|s| {
        let (mut all, mut bytes, mut only, mut rare, mut bad, mut checked) = (0, 0u64, 0, 0, 0, 0);
        for p in s.pins.values().filter(|p| !p.off) {
            all += 1;
            bytes += p.size;
            only += (p.done && p.others == 0) as usize;
            rare += (p.done && (0..2).contains(&p.others)) as usize;
            bad += broken(p) as usize;
            checked += (p.done && p.checked + CHECK_EVERY > t) as usize;
        }
        let mut seen = HashSet::new();
        for (_, sd, size, ..) in &kept {
            if let Some(n) = there.get(sd.as_str()).filter(|_| !s.pins.get(sd).is_some_and(|p| !p.off)) {
                if seen.insert(sd) {
                    bytes += size.max(n);
                }
            }
        }
        format!("\"all\":{},\"all_bytes\":{bytes},\"only\":{only},\"rare\":{rare},\"broken\":{bad},\"kept\":{},\"checked\":{checked}", all + seen.len(), seen.len())
    })
}

/// Art einer Datei nach ihrer Endung, dieselben Gruppen wie in der Bibliothek.
fn art(file: &str) -> &'static str {
    let Some((_, e)) = file.rsplit_once('.') else { return "video" };
    let e = e.to_ascii_lowercase();
    match e.as_str() {
        "mp4" | "m4v" | "webm" | "mkv" | "mov" | "avi" | "ogv" | "mpg" | "mpeg" | "ts" => "video",
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "avif" | "bmp" => "image",
        "mp3" | "flac" | "ogg" | "opus" | "m4a" | "aac" | "wav" => "audio",
        "pdf" | "epub" | "mobi" | "azw" | "azw3" | "txt" | "md" | "doc" | "docx" | "odt" | "cbz" | "cbr" => "doc",
        x if (2..=12).contains(&x.len()) && x.bytes().all(|b| b.is_ascii_alphanumeric()) => "other",
        _ => "video",
    }
}

/// Was die Liste zeigen soll. Leere Angaben heißen: alles.
#[derive(Default)]
pub struct View {
    pub off: usize,
    pub n: usize,
    /// Wörter, die in Titel, Kanal oder Dateiname vorkommen
    pub q: String,
    /// rare | new | added | big | name
    pub sort: String,
    /// only (niemand sonst) | rare (höchstens einer) | open (lädt noch) | broken
    pub f: String,
    pub ch: String,
    pub art: String,
}

fn pick(mut v: Vec<Entry>, w: &View) -> Vec<Entry> {
    let words: Vec<String> = w.q.to_lowercase().split_whitespace().map(|x| x.trim_start_matches('@').to_string()).collect();
    v.retain(|e| {
        let p = &e.pin;
        let hay = if words.is_empty() { String::new() } else { format!("{} {} {}", p.title, p.ch, e.file).to_lowercase() };
        words.iter().all(|x| hay.contains(x.as_str()) || x.len() >= 8 && e.sd.starts_with(x.as_str()))
            && (w.ch.is_empty() || p.ch == w.ch)
            && (w.art.is_empty() || art(&e.file) == w.art)
            && match w.f.as_str() {
                "only" => !e.kept && p.done && p.others == 0,
                "rare" => !e.kept && p.done && (0..2).contains(&p.others),
                "open" => !p.done,
                "broken" => broken(p),
                _ => true,
            }
    });
    match w.sort.as_str() {
        "new" => v.sort_by_cached_key(|e| (Reverse(e.pin.rt), e.sd.clone())),
        "added" => v.sort_by_cached_key(|e| (Reverse(e.pin.at), e.sd.clone())),
        "big" => v.sort_by_cached_key(|e| (Reverse(e.pin.size), e.sd.clone())),
        "name" => v.sort_by_cached_key(|e| (e.pin.title.to_lowercase(), e.sd.clone())),
        _ => v.sort_by_cached_key(|e| (!e.pin.done, if e.pin.others < 0 { i64::MAX } else { e.pin.others }, Reverse(e.pin.rt), e.sd.clone())),
    }
    v
}

/// Eine Seite der ganzen Liste, gesucht, gefiltert und sortiert. Auf der ersten Seite stehen auch die Kanäle mit ihrer Zahl.
pub fn list(w: &View) -> String {
    if !KNOWN.load(Ordering::Relaxed) {
        recheck();
    }
    let all = entries();
    let chans = if w.off == 0 {
        let mut m: HashMap<&str, usize> = HashMap::new();
        for e in all.iter().filter(|e| !e.pin.ch.is_empty()) {
            *m.entry(&e.pin.ch).or_default() += 1;
        }
        let mut c: Vec<_> = m.into_iter().collect();
        c.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        c.truncate(300);
        c.iter().map(|(n, k)| format!("{{\"n\":{},\"k\":{k}}}", json_str(n))).collect::<Vec<_>>().join(",")
    } else {
        String::new()
    };
    let v = pick(all, w);
    let page = &v[w.off.min(v.len())..w.off.saturating_add(w.n).min(v.len())];
    let old = now().saturating_sub(DAY);
    ask_soon(page.iter().filter(|e| !e.kept && e.pin.done && e.pin.asked < old).take(20).map(|e| &e.sd));
    let need: Vec<(u64, bool)> = with(|s| s.pins.values().filter(|p| !p.off && !p.done).map(|p| (p.left, p.tapped())).collect());
    let rows: Vec<String> = page.iter().map(|e| format!("{{\"kept\":{},{}", e.kept, &row(&e.sd, &e.pin)[1..])).collect();
    format!(
        "{{\"ok\":true,\"now\":{},\"count\":{},\"bytes\":{},\"wait\":\"{}\",\"chans\":[{chans}],\"items\":[{}]}}",
        now(),
        v.len(),
        v.iter().map(|e| e.pin.size).sum::<u64>(),
        waiting(&need),
        rows.join(",")
    )
}

/// Alles Gesicherte als Bestandsliste, auch was noch lädt. Auf einem anderen Node lässt sie sich mit einem Tipp wieder sichern.
pub fn csv() -> String {
    crate::inventory::build(
        entries()
            .into_iter()
            .map(|e| crate::inventory::Row { sd: e.sd, size: e.pin.size, title: e.pin.title, channel: if e.pin.ch.is_empty() { String::new() } else { format!("@{}", e.pin.ch) }, channel_id: e.pin.cid, claim: e.pin.claim, time: e.pin.rt, complete: e.pin.done })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sd(c: char) -> String {
        c.to_string().repeat(96)
    }

    #[test]
    fn liste_ueberlebt_das_speichern() {
        let mut m = HashMap::new();
        let a = Pin { at: 5, hand: true, size: 7, left: 7, rt: 8, claim: "1".repeat(40), cid: "2".repeat(40), checked: 9, others: 3, asked: 10, tries: 2, next: 11, ch: "nordlicht".into(), title: "Drei Nächte".into(), ..Pin::default() };
        m.insert(sd('a'), a);
        m.insert(sd('b'), Pin { at: 4, chan: true, off: true, others: -1, ..Pin::default() });
        assert_eq!(parse_pins(&pins_text(&m)), m);
        assert!(parse_pins("müll\nx\t1\n").is_empty());
        // Tabs und Umbrüche in Titeln machen die Datei nicht kaputt
        m.get_mut(&sd('a')).unwrap().title = "Eins\tzwei\ndrei".into();
        assert_eq!(parse_pins(&pins_text(&m))[&sd('a')].title, "Eins zwei drei");
        let c = vec![Chan { id: "3".repeat(40), at: 1, looked: 2, full: 3, name: "k".into(), wait: 0 }];
        assert_eq!(parse_chans(&chans_text(&c)), c);
    }

    #[test]
    fn von_hand_und_ueber_den_kanal() {
        let cid = "c".repeat(40);
        let mut s = State::default();
        let new = || Pin { cid: "c".repeat(40), size: 5, ..Pin::default() };
        assert!(!put(&mut s, &sd('a'), new(), false) && s.pins.is_empty(), "Der Kanal ist nicht (mehr) gesichert");
        s.chans.push(Chan { id: cid.clone(), name: "nordlicht".into(), ..Chan::default() });
        assert!(put(&mut s, &sd('a'), new(), false), "neu über den Kanal");
        assert!(!put(&mut s, &sd('a'), new(), false), "schon gesichert");
        // Einzeln herausgenommen: Der nächste Durchgang durch den Kanal holt es nicht zurück
        s.pins.get_mut(&sd('a')).unwrap().off = true;
        assert!(!put(&mut s, &sd('a'), new(), false) && s.pins[&sd('a')].off);
        // Von Hand geht es wieder
        assert!(put(&mut s, &sd('a'), Pin::default(), true));
        let p = &s.pins[&sd('a')];
        assert_eq!((p.off, p.size, p.cid.as_str(), p.ch.as_str()), (false, 5, cid.as_str(), "nordlicht"), "Leere Angaben überschreiben nichts");
    }

    #[test]
    fn reihenfolge_beim_laden() {
        let p = |hand: bool, tries: u32, rt: u64, left: u64| Pin { hand, chan: !hand, tries, rt, left, ..Pin::default() };
        let mut m: HashMap<String, Pin> = [
            ('a', p(false, 0, 100, 10)),
            ('b', p(false, 0, 200, 10)),
            ('c', p(true, 3, 1, 10)),
            ('d', p(false, 0, 300, 99)),
            ('e', Pin { done: true, ..p(true, 0, 0, 1) }),
            ('f', Pin { off: true, ..p(true, 0, 0, 1) }),
        ]
        .into_iter()
        .map(|(c, p)| (sd(c), p))
        .collect();
        let small = |size: u64, _: bool| size <= 50;
        assert_eq!(next_load(&m, 0, true, small), Some(sd('c')), "von Hand zuerst");
        m.get_mut(&sd('c')).unwrap().next = 1000;
        assert_eq!(next_load(&m, 0, true, small), Some(sd('b')), "das Neueste, das noch passt");
        assert_eq!(next_load(&m, 0, false, small), None, "Zuschauer: nichts aus Kanälen");
        assert_eq!(next_load(&m, 1000, false, small), Some(sd('c')));
        assert_eq!(next_load(&m, 0, true, |_, _| false), None, "kein Platz");
    }

    #[test]
    fn eine_liste_verdraengt_nichts() {
        let mut s = State::default();
        let l = |list: bool| Pin { size: 5, list, ..Pin::default() };
        assert!(put(&mut s, &sd('a'), l(true), true), "neu über eine Liste");
        assert!(!s.pins[&sd('a')].tapped());
        // Der Platz wird dafür wie bei Kanälen gerechnet, und Angetipptes kommt vorher dran
        assert_eq!(next_load(&s.pins, 0, true, |_, hand| !hand), Some(sd('a')));
        assert_eq!(next_load(&s.pins, 0, false, |_, _| true), None, "Zuschauer");
        assert!(put(&mut s, &sd('b'), l(false), true));
        assert_eq!(next_load(&s.pins, 0, true, |_, _| true), Some(sd('b')));
        // Was jemand selbst gesichert hat, macht eine Liste nicht weniger wichtig, umgekehrt schon wichtiger
        assert!(!put(&mut s, &sd('b'), l(true), true) && s.pins[&sd('b')].tapped());
        assert!(!put(&mut s, &sd('a'), l(false), true) && s.pins[&sd('a')].tapped());
        s.pins.get_mut(&sd('a')).unwrap().list = true;
        assert_eq!(parse_pins(&pins_text(&s.pins))[&sd('a')].list, true);
    }

    #[test]
    fn suchen_filtern_sortieren() {
        let e = |c: char, title: &str, ch: &str, file: &str, others: i64, size: u64, done: bool| Entry {
            sd: sd(c),
            pin: Pin { title: title.into(), ch: ch.into(), others, size, done, rt: size, checked: (c == 'd') as u64, ..Pin::default() },
            kept: c == 'e',
            file: file.into(),
        };
        let all = || {
            vec![
                e('a', "Über den Wald", "nordlicht", "wald.mp4", 4, 10, true),
                e('b', "Atlas", "karten", "atlas.pdf", 0, 20, true),
                e('c', "Leuchtturm", "nordlicht", "turm.mkv", 1, 30, true),
                e('d', "Kaputt", "", "k.mp3", 0, 40, false),
                e('e', "Geholt", "", "", 0, 50, true),
            ]
        };
        let go = |w: View| pick(all(), &w).iter().map(|e| e.sd.chars().next().unwrap()).collect::<String>();
        let v = View::default;
        assert_eq!(go(v()), "ebcad", "Seltenste zuerst, Unfertiges am Ende");
        assert_eq!(go(View { sort: "big".into(), ..v() }), "edcba");
        assert_eq!(go(View { sort: "name".into(), ..v() }), "bedca");
        assert_eq!(go(View { q: "über @nordlicht".into(), ..v() }), "a");
        assert_eq!(go(View { q: "WALD".into(), ..v() }), "a");
        assert_eq!(go(View { q: "cccccccc".into(), ..v() }) + &go(View { q: "cc".into(), ..v() }), "c", "ein Hash zählt erst ab acht Zeichen");
        assert_eq!(go(View { ch: "nordlicht".into(), ..v() }), "ca");
        assert_eq!(go(View { art: "doc".into(), ..v() }), "b");
        assert_eq!(go(View { f: "only".into(), ..v() }), "b", "nur was gerade gezählt ist");
        assert_eq!(go(View { f: "rare".into(), ..v() }), "bc");
        assert_eq!(go(View { f: "open".into(), ..v() }), "d");
        assert_eq!(go(View { f: "broken".into(), ..v() }), "d");
        assert_eq!((art("x.tar.gz"), art("Ein Titel. Mit Punkt"), art("ohne")), ("other", "video", "video"));
    }

    #[test]
    fn pausen_wachsen_und_hoeren_nicht_auf() {
        let v: Vec<u64> = (1..9).map(pause).collect();
        assert!(v.windows(2).all(|w| w[0] <= w[1]) && v[0] == 600 && v[7] == 3 * DAY);
        assert_eq!((missing(1000, 5, 10), missing(1000, 10, 10), missing(1000, 0, 0)), (500, 0, 0));
    }
}
