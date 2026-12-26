//! Was ein Seeder anbietet: die vollständigen Videos in `blobs`, je Video SD-Hash, Head-Hash und Zahl der Blobs.
//! Ein eigener Faden hält die Liste aktuell. Er liest den Ordner nur neu, wenn er sich geändert hat, und nimmt ab sehr vielen
//! Blobs den Blob-Index. Geprüfte Videos stehen in `seed_streams.bin`, damit ein Neustart bei Terabytes nicht alles neu liest.

use crate::bridge_core::{h48, H48};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const FILE: &str = "seed_streams.bin";
const MAGIC: &[u8; 8] = b"LBRYSS01";
const TICK: Duration = Duration::from_secs(30);
/// Unvollständige Videos erst nach dieser Zeit wieder ansehen, außer das zuletzt fehlende Stück ist inzwischen da.
const RETRY: Duration = Duration::from_secs(300);
/// Jedes Video wird einmal am Tag nachgeprüft (in so vielen Schritten).
const ROUNDS: usize = 2880;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vid {
    pub head: H48,
    pub blobs: u32,
}

pub type Set = HashMap<H48, Vid>;

static CUR: Mutex<Option<Arc<Set>>> = Mutex::new(None);
static RUN: AtomicBool = AtomicBool::new(false);
/// Läuft gerade der erste Durchgang? Dann wächst die Liste noch.
static FILLING: AtomicBool = AtomicBool::new(false);
/// Ein Download ist fertig: sofort nachsehen statt erst zum nächsten Takt.
static NUDGE: AtomicBool = AtomicBool::new(false);
/// Zählt jede neue Fassung der Liste.
static GEN: AtomicU64 = AtomicU64::new(0);

pub fn nudge() {
    NUDGE.store(true, Ordering::Relaxed);
}

pub fn generation() -> u64 {
    GEN.load(Ordering::Acquire)
}

pub fn current() -> Arc<Set> {
    CUR.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

pub fn filling() -> bool {
    FILLING.load(Ordering::Relaxed)
}

/// (Videos, Blobs) für die Anzeige.
pub fn counts() -> (usize, u64) {
    let c = current();
    (c.len(), c.values().map(|v| v.blobs as u64 + 1).sum())
}

/// Faden starten, falls er noch nicht läuft. Er endet von selbst, sobald `active` false liefert.
pub fn start(active: fn() -> bool) {
    if RUN.swap(true, Ordering::SeqCst) {
        return;
    }
    crate::thr::spawn(move || {
        let _ = std::panic::catch_unwind(|| run(active));
        *CUR.lock().unwrap_or_else(|e| e.into_inner()) = None;
        FILLING.store(false, Ordering::Relaxed);
        RUN.store(false, Ordering::SeqCst);
    });
}

fn publish(s: &Set) {
    *CUR.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(s.clone()));
    GEN.fetch_add(1, Ordering::Release);
}

fn run(active: fn() -> bool) {
    let mut st = State { ok: load().unwrap_or_default(), ..State::default() };
    let mut saved = Instant::now();
    let mut dirty = false;
    FILLING.store(true, Ordering::Relaxed);
    while active() {
        crate::blobindex::tick();
        if crate::blobindex::building_first() {
            std::thread::sleep(Duration::from_secs(2));
            continue;
        }
        let (local, sds) = crate::dht::local_sds();
        let have = |h: &H48| match &local {
            Some(l) => l.binary_search(h).is_ok(),
            None => crate::blobindex::contains_hash(h).unwrap_or(false),
        };
        let skip = excluded();
        let want: Vec<H48> = sds.iter().map(|x| x.0).filter(|h| !skip(h)).collect();
        let changed = st.round(&want, &have, &read, &active, &mut |s| publish(s));
        if changed || CUR.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
            publish(&st.ok);
            dirty |= changed;
        }
        if FILLING.swap(false, Ordering::Relaxed) {
            log::info!("seeder: {} vollständige Videos, {} unvollständige", st.ok.len(), st.bad.len());
        }
        if dirty && (saved.elapsed() > Duration::from_secs(600) || st.ok.len() < 5000) {
            save(&st.ok);
            saved = Instant::now();
            dirty = false;
        }
        let t = Instant::now();
        while t.elapsed() < TICK && active() && !NUDGE.swap(false, Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    if dirty {
        save(&st.ok);
    }
}

/// Was laut Einstellung `seed_scope` nicht angeboten wird: `uploads` = nur selbst Veröffentlichtes, `alles` = keine Ausnahme,
/// sonst (Standard) alles außer den vom Anbieten ausgenommenen Streams.
fn excluded() -> Box<dyn Fn(&H48) -> bool> {
    match crate::settings::get("seed_scope").unwrap_or_default().as_str() {
        "alles" => Box::new(|_| false),
        "uploads" => {
            let keep: HashSet<H48> = crate::wallet_run::published_sd_hashes().iter().filter_map(|h| h48(h)).collect();
            Box::new(move |h| !keep.contains(h))
        }
        _ => {
            let no: HashSet<H48> = crate::subs_run::no_announce().iter().filter_map(|h| h48(h)).collect();
            Box::new(move |h| no.contains(h))
        }
    }
}

/// Daten-Blobs eines Streams in Reihenfolge; `None`, wenn der SD-Blob fehlt oder nicht lesbar ist.
fn read(sd: &H48) -> Option<Vec<H48>> {
    let s = crate::streams::read_sd(&crate::bridge_core::hex(sd))?;
    let mut es: Vec<_> = s.blobs.iter().filter(|b| b.length != 0 && !b.blob_hash.trim().is_empty()).collect();
    es.sort_by_key(|b| b.blob_num);
    es.iter().map(|b| h48(b.blob_hash.trim())).collect()
}

#[derive(Default)]
struct State {
    ok: Set,
    /// Unvollständige: wann zuletzt angesehen, und welches Stück da als erstes fehlte.
    bad: HashMap<H48, (Instant, Option<H48>)>,
    /// noch nachzuprüfen (rückwärts abgearbeitet)
    recheck: Vec<H48>,
    step: usize,
}

impl State {
    /// Ein Durchgang: Verschwundenes raus, Neues prüfen, einen Teil der bekannten Videos nachprüfen. `true`, wenn sich etwas geändert hat.
    fn round(&mut self, want: &[H48], have: &dyn Fn(&H48) -> bool, read: &dyn Fn(&H48) -> Option<Vec<H48>>, go: &dyn Fn() -> bool, progress: &mut dyn FnMut(&Set)) -> bool {
        let set: HashSet<&H48> = want.iter().collect();
        let n0 = self.ok.len();
        self.ok.retain(|h, _| set.contains(h));
        self.bad.retain(|h, _| set.contains(h));
        let mut changed = self.ok.len() != n0;
        // Fehler: das erste fehlende Stück, falls die Beschreibung lesbar ist
        let check = |sd: &H48| -> Result<Vid, Option<H48>> {
            let b = read(sd).filter(|b| !b.is_empty()).ok_or(None)?;
            match b.iter().find(|h| !have(h)) {
                Some(gap) => Err(Some(*gap)),
                None => Ok(Vid { head: b[0], blobs: b.len() as u32 }),
            }
        };
        let mut shown = Instant::now();
        for h in want {
            if self.ok.contains_key(h) || self.bad.get(h).is_some_and(|(t, gap)| t.elapsed() < RETRY && !gap.is_some_and(|g| have(&g))) {
                continue;
            }
            if !go() {
                return changed;
            }
            match check(h) {
                Ok(v) => {
                    self.ok.insert(*h, v);
                    self.bad.remove(h);
                    changed = true;
                }
                Err(gap) => {
                    self.bad.insert(*h, (Instant::now(), gap));
                }
            }
            // Bei Terabytes dauert der erste Durchgang: Zwischenstand schon anbieten
            if shown.elapsed() > Duration::from_secs(15) {
                progress(&self.ok);
                shown = Instant::now();
            }
        }
        if self.recheck.is_empty() {
            self.recheck = self.ok.keys().copied().collect();
            self.step = self.recheck.len().div_ceil(ROUNDS).max(1);
        }
        for _ in 0..self.step {
            let Some(h) = self.recheck.pop() else { break };
            if let (true, Err(gap)) = (self.ok.contains_key(&h), check(&h)) {
                self.ok.remove(&h);
                self.bad.insert(h, (Instant::now(), gap));
                changed = true;
            }
        }
        changed
    }
}

fn encode(s: &Set) -> Vec<u8> {
    let mut o = Vec::with_capacity(8 + s.len() * 100 + 48);
    o.extend_from_slice(MAGIC);
    for (h, v) in s {
        o.extend_from_slice(h);
        o.extend_from_slice(&v.head);
        o.extend_from_slice(&v.blobs.to_le_bytes());
    }
    let sum = crate::lbrykeys::sha384(&o);
    o.extend_from_slice(&sum[..]);
    o
}

fn decode(b: &[u8]) -> Option<Set> {
    let n = b.len().checked_sub(48)?;
    if n < 8 || &b[..8] != MAGIC || (n - 8) % 100 != 0 || crate::lbrykeys::sha384(&b[..n])[..] != b[n..] {
        return None;
    }
    Some(
        b[8..n]
            .chunks_exact(100)
            .map(|c| (c[..48].try_into().unwrap(), Vid { head: c[48..96].try_into().unwrap(), blobs: u32::from_le_bytes(c[96..].try_into().unwrap()) }))
            .collect(),
    )
}

fn save(s: &Set) {
    let tmp = format!("{FILE}.tmp");
    if std::fs::write(&tmp, encode(s)).is_ok() {
        let _ = std::fs::rename(&tmp, FILE);
    }
}

fn load() -> Option<Set> {
    decode(&std::fs::read(FILE).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn x(n: u32) -> H48 {
        let mut h = [0u8; 48];
        h[..4].copy_from_slice(&n.to_be_bytes());
        h
    }

    #[test]
    fn nur_vollstaendige_videos() {
        let blobs: RefCell<HashSet<H48>> = RefCell::new([10, 11, 20].iter().map(|n| x(*n)).collect());
        let reads = RefCell::new(0);
        let read = |h: &H48| {
            *reads.borrow_mut() += 1;
            match h[3] {
                1 => Some(vec![x(10), x(11)]),
                2 => Some(vec![x(20), x(21)]), // 21 fehlt
                3 => Some(vec![]),
                _ => None,
            }
        };
        let have = |h: &H48| blobs.borrow().contains(h);
        let want = [x(1), x(2), x(3), x(4)];
        let mut s = State::default();
        let go = || true;
        assert!(s.round(&want, &have, &read, &go, &mut |_| {}));
        assert_eq!(s.ok.len(), 1);
        assert_eq!(s.ok[&x(1)], Vid { head: x(10), blobs: 2 });
        // Unvollständiges wird nicht jedes Mal neu gelesen, nur ein bekanntes Video nachgeprüft
        let n = *reads.borrow();
        assert!(!s.round(&want, &have, &read, &go, &mut |_| {}));
        assert_eq!(*reads.borrow(), n + 1);
        // fehlt später ein Teil, fällt das Video bei der Nachprüfung heraus
        blobs.borrow_mut().remove(&x(11));
        assert!(s.round(&want, &have, &read, &go, &mut |_| {}));
        assert!(s.ok.is_empty());
        // und kommt sofort zurück, wenn das fehlende Stück wieder da ist
        blobs.borrow_mut().insert(x(11));
        assert!(s.round(&want, &have, &read, &go, &mut |_| {}));
        assert_eq!(s.ok.len(), 1);
        // ebenso ein Video, dessen letztes Stück gerade fertig wurde
        blobs.borrow_mut().insert(x(21));
        assert!(s.round(&want, &have, &read, &go, &mut |_| {}));
        assert_eq!(s.ok.len(), 2);
        assert!(s.round(&[], &have, &read, &go, &mut |_| {})); // SD weg: Video weg
        assert!(s.ok.is_empty() && s.bad.is_empty());
    }

    #[test]
    fn datei_hin_und_zurueck() {
        let s: Set = (0..50).map(|n| (x(n), Vid { head: x(n + 1000), blobs: n })).collect();
        let b = encode(&s);
        assert_eq!(decode(&b), Some(s));
        assert_eq!(decode(&b[..b.len() - 1]), None);
        let mut k = b.clone();
        k[20] ^= 1;
        assert_eq!(decode(&k), None);
        assert_eq!(decode(b""), None);
        assert_eq!(decode(&encode(&Set::new())), Some(Set::new()));
    }
}
