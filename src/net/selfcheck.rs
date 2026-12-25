//! Selbstprüfung: Was kann dieses Gerät? Läuft kurz nach dem Start, danach alle 10 Minuten und auf Knopfdruck.
//! Ergebnis: wie viele Brücken sind zu finden, ist dieser Node von außen erreichbar, wie viel Platz ist frei.
//! `caps.rs` macht daraus die Auswahl der Rollen; die Oberfläche zeigt nur an.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone, Default)]
pub struct Check {
    pub running: bool,
    pub at: Option<Instant>,
    pub bridges: usize,
    /// None = nicht messbar (keine Brücke hat die Probe beantwortet), Some(ok, Grund)
    pub reach: Option<(bool, String)>,
    pub disk_free_gb: u64,
    /// false = das DHT war nicht bereit, „keine Brücke gefunden“ sagt dann nichts aus.
    pub dht: bool,
}

static ST: Mutex<Option<Check>> = Mutex::new(None);
static NOW: AtomicBool = AtomicBool::new(false);
static FAILS: AtomicU32 = AtomicU32::new(0);

pub fn get() -> Check {
    ST.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

/// Sofort prüfen (Oberfläche: „Erneut prüfen“).
pub fn trigger() {
    NOW.store(true, Ordering::Relaxed);
}

/// Freier Platz im Arbeitsordner in GB. 0 = unbekannt.
fn disk_free_gb() -> u64 {
    let out = match std::process::Command::new("df").args(["-Pk", "."]).output() {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
        _ => return 0,
    };
    out.lines().nth(1).and_then(|l| l.split_whitespace().nth(3)).and_then(|v| v.parse::<u64>().ok()).map(|k| k / 1_048_576).unwrap_or(0)
}

fn run_once() -> bool {
    {
        let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = g.clone().unwrap_or_default();
        c.running = true;
        *g = Some(c);
    }
    let bridges = crate::bridge_iroh::check_discover();
    let mut dht = true;
    if bridges == 0 && !crate::dht::wait_ready(Duration::from_secs(0)) {
        // Das DHT ist noch nicht bereit: „keine Brücke“ wäre noch kein Ergebnis. Dreimal erneut versuchen, danach „Netz nicht bereit“ melden.
        if FAILS.fetch_add(1, Ordering::Relaxed) + 1 < 3 {
            let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
            let mut c = g.clone().unwrap_or_default();
            c.running = false;
            *g = Some(c);
            return false;
        }
        dht = false;
    } else {
        FAILS.store(0, Ordering::Relaxed);
    }
    let reach = if bridges > 0 { crate::bridge_iroh::check_probe() } else { None };
    let disk = disk_free_gb();
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    *g = Some(Check { running: false, at: Some(Instant::now()), bridges, reach, disk_free_gb: disk, dht });
    dht
}

pub fn start() {
    crate::thr::spawn(|| {
        std::thread::sleep(Duration::from_secs(20));
        loop {
            NOW.store(false, Ordering::Relaxed);
            let done = run_once();
            let t0 = Instant::now();
            // Auf dem Handy ändert sich dadurch nichts: seltener nachsehen spart Akku.
            let wait = if !done {
                30
            } else if crate::limits::phone() {
                3600
            } else {
                600
            };
            while t0.elapsed() < Duration::from_secs(wait) && !NOW.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_secs(2));
            }
        }
    });
}
