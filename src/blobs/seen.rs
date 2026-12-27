//! Nur angesehen: Videos, die jemand abgespielt hat, ohne sie zu behalten. Der Node merkt sich, wann das zuletzt war.
//!
//!  * Gibt der Nutzer weiter, was er schaut (`way::shares`), bleiben sie liegen und werden angeboten wie alles andere. Sonst löscht sie die
//!    Oberfläche nach dem Ansehen, und angeboten werden sie nie.
//!  * Platz nehmen sie niemandem weg: Wird er gebraucht, gehen sie vor allem anderen, das am längsten nicht gesehene zuerst (`evict_run`).
//!  * „Laden“ oder „Behalten“ macht daraus ein gewöhnliches Video.
//!  * `seen.tsv`: eine Zeile je Video, SD-Hash und Zeitpunkt. 0 heißt: nur vorgeladen, noch nie abgespielt. Das bietet der Node nicht an.

use crate::bridge_core::{h48, hex, H48};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const FILE: &str = "seen.tsv";
const MAX: usize = 5000;
/// Was so lange nicht lief, darf weg. Vorher schaut es vielleicht noch jemand.
pub const IDLE: u64 = 15 * 60;

type Map = HashMap<H48, u64>;
static SEEN: Mutex<Option<Map>> = Mutex::new(None);
static SIZE: Mutex<Option<(Instant, u64)>> = Mutex::new(None);

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn parse(t: &str) -> Map {
    t.lines().filter_map(|l| l.split_once('\t')).filter_map(|(h, t)| Some((h48(h)?, t.trim().parse().ok()?))).collect()
}

fn to_text(m: &Map) -> String {
    m.iter().map(|(h, t)| format!("{}\t{t}\n", hex(h))).collect()
}

fn with<R>(f: impl FnOnce(&mut Map) -> R) -> R {
    let mut g = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(|| parse(&std::fs::read_to_string(FILE).unwrap_or_default())))
}

fn save(m: &mut Map) {
    while m.len() > MAX {
        let Some(old) = m.iter().min_by_key(|x| x.1).map(|x| *x.0) else { break };
        m.remove(&old);
    }
    let tmp = format!("{FILE}.tmp");
    if let Err(e) = std::fs::write(&tmp, to_text(m)).and_then(|_| std::fs::rename(&tmp, FILE)) {
        log::warn!("{FILE}: {e}");
    }
    *SIZE.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// Jemand spielt dieses Video ab (`played`) oder lässt es schon einmal vorladen. Was vorher da war, gehört dem Nutzer und bleibt es.
pub fn watch(sd: &str, played: bool) {
    let Some(h) = h48(sd) else { return };
    if !has(sd) && (crate::streams::info(sd).is_some_and(|i| i.have > 0) || crate::pins::guarded().contains(sd)) {
        return;
    }
    mark(h, played);
}

/// Das Video läuft gerade.
pub fn touch(sd: &str) {
    if let Some(h) = h48(sd).filter(|_| has(sd)) {
        mark(h, true);
    }
}

fn mark(h: H48, played: bool) {
    with(|m| {
        let old = m.get(&h).copied();
        let t = if played { now() } else { old.unwrap_or(0) };
        if old.is_none_or(|o| t.saturating_sub(o) > 300) {
            m.insert(h, t);
            save(m);
        }
    });
}

/// Der Nutzer will es behalten, oder es ist gelöscht.
pub fn forget(sd: &str) {
    if let Some(h) = h48(sd) {
        with(|m| {
            if m.remove(&h).is_some() {
                save(m);
            }
        });
    }
}

pub fn has(sd: &str) -> bool {
    h48(sd).is_some_and(|h| with(|m| m.contains_key(&h)))
}

pub fn any() -> bool {
    with(|m| !m.is_empty())
}

/// Alle, mit dem Zeitpunkt des letzten Ansehens.
pub fn all() -> HashMap<String, u64> {
    with(|m| m.iter().map(|(h, t)| (hex(h), *t)).collect())
}

/// Was davon niemandem angeboten wird: alles, solange der Nutzer es nicht erlaubt hat, und immer, was nur vorgeladen ist. Was langfristig
/// gesichert ist, zählt nicht dazu.
pub fn hidden() -> HashSet<String> {
    let share = crate::way::shares();
    let mut v: HashSet<String> = with(|m| m.iter().filter(|(_, t)| !share || **t == 0).map(|(h, _)| hex(h)).collect());
    if !v.is_empty() {
        let pins = crate::pins::all();
        v.retain(|h| !pins.contains(h));
    }
    v
}

/// So viel Platz belegen sie. Er zählt als frei, denn er wird es, sobald ihn jemand braucht.
pub fn bytes() -> u64 {
    if !any() {
        return 0;
    }
    if let Some((_, b)) = SIZE.lock().unwrap_or_else(|e| e.into_inner()).filter(|x| x.0.elapsed() < Duration::from_secs(60)) {
        return b;
    }
    let b = all().keys().filter_map(|sd| crate::streams::info(sd)).filter(|i| i.total > 0).map(|i| i.size / i.total as u64 * i.have as u64).sum();
    *SIZE.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), b));
    b
}

/// Belegter Platz ohne das, was der Node jederzeit hergibt.
pub fn used_by_others() -> u64 {
    crate::network::Network::used_bytes().saturating_sub(bytes())
}

pub fn json() -> String {
    let n = with(|m| m.values().filter(|t| **t > 0).count());
    let set = crate::settings::get("share_watched").unwrap_or_default();
    format!("{{\"set\":{},\"n\":{n},\"bytes\":{}}}", crate::stats::json_str(&set), bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datei_hin_und_zurueck() {
        let m: Map = [([1; 48], 0), ([2; 48], 1_798_000_000)].into();
        assert_eq!(parse(&to_text(&m)), m);
        assert!(parse("kaputt\n\nabc\t5\n").is_empty());
        assert_eq!(parse(&format!("{}\tx\n{}\t7", "ab".repeat(48), "cd".repeat(48))).len(), 1);
    }
}
