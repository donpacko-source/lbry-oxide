//! Die Listen der Startseite: Trends, Neu, Beliebt, Themen und die Bereiche unter „Medien“.
//!
//! An jeder neuen Frage rechnet ein Wallet-Server ein bis drei Sekunden, danach hält er die Antwort bis zum nächsten Block bereit (gemessen
//! mit scripts/suchserver-messen.py). Deshalb:
//!
//!  * Was der Node vor kurzem bekam, gibt er sofort und frischt es nebenher auf.
//!  * Die nächste Seite holt er gleich mit, solange der Server sie bereithält.
//!  * Zwei gleiche Fragen zur selben Zeit gehen nur einmal hinaus.

use crate::hub::Answer;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Ask {
    pub kind: String,
    pub order: String,
    pub lang: String,
    pub tags: String,
    pub days: u64,
    pub offset: u64,
}

type Got = Result<Arc<Answer>, String>;
type Fetch = fn(&Ask) -> Result<Answer, String>;

struct List {
    ask: Ask,
    got: Option<(Instant, Arc<Answer>)>,
    fail: Option<(Instant, String)>,
    /// Die Frage ist gerade unterwegs.
    busy: bool,
    used: Instant,
}

/// So lange gilt eine Liste als neu: ungefähr bis zum nächsten Block.
const FRESH: Duration = Duration::from_secs(150);
const PAGE: usize = 12;
const MAX: usize = 40;

/// So lange zeigt der Node sie noch, während die neue kommt.
fn keep(order: &str) -> Duration {
    Duration::from_secs(if matches!(order, "trend" | "top") { 1800 } else { 600 })
}

pub struct Lists {
    all: Mutex<Vec<List>>,
    done: Condvar,
}

static LISTS: Lists = Lists::new();

/// Trägt das Ergebnis ein, auch wenn die Abfrage abstürzt. Sonst warteten alle anderen vergeblich darauf.
struct Turn<'a> {
    of: &'a Lists,
    ask: &'a Ask,
    got: Got,
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let mut g = self.of.lock();
        let l = slot(&mut g, self.ask);
        l.busy = false;
        match &self.got {
            Ok(a) => (l.got, l.fail) = (Some((Instant::now(), a.clone())), None),
            Err(e) => l.fail = Some((Instant::now(), e.clone())),
        }
        drop(g);
        self.of.done.notify_all();
    }
}

fn slot<'a>(all: &'a mut Vec<List>, ask: &Ask) -> &'a mut List {
    if let Some(i) = all.iter().position(|l| l.ask == *ask) {
        return &mut all[i];
    }
    if all.len() >= MAX {
        if let Some(i) = (0..all.len()).filter(|&i| !all[i].busy).min_by_key(|&i| all[i].used) {
            all.swap_remove(i);
        }
    }
    all.push(List { ask: ask.clone(), got: None, fail: None, busy: false, used: Instant::now() });
    all.last_mut().expect("eben angelegt")
}

impl Lists {
    const fn new() -> Self {
        Lists { all: Mutex::new(Vec::new()), done: Condvar::new() }
    }

    fn lock(&self) -> MutexGuard<'_, Vec<List>> {
        self.all.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn run(&self, ask: &Ask, fetch: Fetch) -> Got {
        let mut t = Turn { of: self, ask, got: Err("Abfrage abgebrochen".into()) };
        t.got = fetch(ask).map(Arc::new);
        t.got.clone()
    }

    /// Nebenher holen. false = dafür gab es keinen Thread mehr. Wer ruft, hält die Sperre: So ist `busy` gesetzt, bevor das Ergebnis kommt.
    fn later(&'static self, ask: Ask, fetch: Fetch) -> bool {
        crate::thr::try_spawn(move || {
            let _ = self.run(&ask, fetch);
        })
        .is_ok()
    }

    fn one(&'static self, ask: &Ask, fetch: Fetch) -> Got {
        let start = Instant::now();
        let mut g = self.lock();
        loop {
            let l = slot(&mut g, ask);
            l.used = Instant::now();
            if let Some((t, a)) = l.got.as_ref().filter(|x| x.0.elapsed() < keep(&ask.order)) {
                let (a, old) = (a.clone(), t.elapsed() >= FRESH);
                if old && !l.busy {
                    l.busy = self.later(ask.clone(), fetch);
                }
                return Ok(a);
            }
            if !l.busy {
                // Auf diese Abfrage habe ich gewartet, und sie ging schief
                if let Some((_, e)) = l.fail.as_ref().filter(|f| f.0 > start) {
                    return Err(e.clone());
                }
                l.busy = true;
                drop(g);
                return self.run(ask, fetch);
            }
            g = self.done.wait_timeout(g, Duration::from_secs(1)).unwrap_or_else(|e| e.into_inner()).0;
        }
    }

    fn page(&'static self, ask: Ask, fetch: Fetch, ahead: bool) -> Got {
        let a = self.one(&ask, fetch)?;
        if ahead && a.items.len() + a.rejected >= PAGE {
            let next = Ask { offset: ask.offset + PAGE as u64, ..ask };
            let mut g = self.lock();
            let l = slot(&mut g, &next);
            if !l.busy && l.got.as_ref().is_none_or(|x| x.0.elapsed() >= FRESH) {
                l.busy = self.later(next, fetch);
            }
        }
        Ok(a)
    }

    /// Die zuletzt gezeigte Liste auffrischen.
    fn wake(&'static self, fetch: Fetch) {
        let mut g = self.lock();
        let last = g.iter_mut().filter(|l| l.ask.offset == 0).max_by_key(|l| l.used);
        if let Some(l) = last.filter(|l| !l.busy && l.got.as_ref().is_some_and(|x| x.0.elapsed() >= FRESH)) {
            l.busy = self.later(l.ask.clone(), fetch);
        }
    }
}

fn fetch(a: &Ask) -> Result<Answer, String> {
    crate::hub::discover_kind(&a.kind, &a.order, &a.lang, &a.tags, a.days, a.offset)
}

/// Eine Seite für die Oberfläche. Im Mobilfunk kommt die nächste erst, wenn jemand sie sehen will.
pub fn page(ask: Ask) -> Got {
    LISTS.page(ask, fetch, !crate::droid::hold())
}

/// Nur diese eine Seite.
pub fn one(ask: &Ask) -> Got {
    LISTS.one(ask, fetch)
}

/// Die Oberfläche wird gerade geöffnet und fragt gleich.
pub fn wake() {
    LISTS.wake(fetch);
}

/// Nach eigenen Änderungen auf der Kette: nichts Altes zeigen.
pub fn forget() {
    LISTS.lock().retain(|l| l.busy);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    fn neu() -> &'static Lists {
        Box::leak(Box::new(Lists::new()))
    }

    fn frage(tags: &str) -> Ask {
        Ask { order: "trend".into(), tags: tags.into(), ..Default::default() }
    }

    fn antwort(n: usize) -> Answer {
        Answer { server: n.to_string(), items: Vec::new(), rejected: PAGE, notes: Vec::new(), total: 0, offset: 0 }
    }

    /// Die Liste ist so alt.
    fn altern(l: &Lists, a: &Ask, s: u64) {
        let mut g = l.lock();
        let x = slot(&mut g, a).got.as_mut().unwrap();
        x.0 = Instant::now().checked_sub(Duration::from_secs(s)).expect("Rechner läuft lange genug");
    }

    fn bis(mut f: impl FnMut() -> bool) {
        let t = Instant::now();
        while !f() {
            assert!(t.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn sofort_was_da_ist_und_nebenher_neu() {
        static N: AtomicUsize = AtomicUsize::new(0);
        let f: Fetch = |_| Ok(antwort(N.fetch_add(1, SeqCst)));
        let (l, a) = (neu(), frage("a"));
        assert_eq!(l.one(&a, f).unwrap().server, "0");
        assert_eq!(l.one(&a, f).unwrap().server, "0");
        assert_eq!(N.load(SeqCst), 1, "neu genug: keine zweite Frage");
        altern(l, &a, 200);
        assert_eq!(l.one(&a, f).unwrap().server, "0", "die alte kommt sofort");
        bis(|| l.one(&a, f).unwrap().server == "1");
        altern(l, &a, 1900);
        assert_eq!(l.one(&a, f).unwrap().server, "2", "zu alt: auf die neue warten");
        assert!(keep("new") < keep("trend"));
    }

    #[test]
    fn gleiche_fragen_gehen_nur_einmal_hinaus() {
        static N: AtomicUsize = AtomicUsize::new(0);
        let f: Fetch = |_| {
            std::thread::sleep(Duration::from_millis(150));
            Ok(antwort(N.fetch_add(1, SeqCst)))
        };
        let l = neu();
        let h: Vec<_> = (0..6).map(|_| std::thread::spawn(move || l.one(&frage("b"), f).unwrap().server.clone())).collect();
        assert!(h.into_iter().all(|h| h.join().unwrap() == "0"));
        assert_eq!(N.load(SeqCst), 1);
    }

    #[test]
    fn ein_fehler_gilt_nur_fuer_die_wartenden() {
        static N: AtomicUsize = AtomicUsize::new(0);
        let f: Fetch = |_| {
            std::thread::sleep(Duration::from_millis(100));
            if N.fetch_add(1, SeqCst) == 0 { Err("weg".into()) } else { Ok(antwort(7)) }
        };
        let l = neu();
        let h: Vec<_> = (0..4).map(|_| std::thread::spawn(move || l.one(&frage("c"), f).err())).collect();
        assert!(h.into_iter().all(|h| h.join().unwrap().as_deref() == Some("weg")));
        assert_eq!(l.one(&frage("c"), f).unwrap().server, "7", "die nächste Frage versucht es wieder");
        // Nebenher gescheitert: Die alte Liste bleibt
        N.store(0, SeqCst);
        altern(l, &frage("c"), 200);
        assert_eq!(l.one(&frage("c"), f).unwrap().server, "7");
        bis(|| N.load(SeqCst) == 1 && !slot(&mut l.lock(), &frage("c")).busy);
        assert_eq!(l.one(&frage("c"), f).unwrap().server, "7");
    }

    #[test]
    fn naechste_seite_kommt_gleich_mit() {
        static N: Mutex<Vec<u64>> = Mutex::new(Vec::new());
        let f: Fetch = |a| {
            N.lock().unwrap().push(a.offset);
            Ok(antwort(a.offset as usize))
        };
        let l = neu();
        l.page(frage("d"), f, true).unwrap();
        bis(|| *N.lock().unwrap() == [0, 12]);
        let zwei = Ask { offset: 12, ..frage("d") };
        bis(|| slot(&mut l.lock(), &zwei).got.is_some());
        assert_eq!(l.page(zwei, f, false).unwrap().server, "12", "liegt schon da");
        assert_eq!(*N.lock().unwrap(), [0, 12]);
        // Die letzte Seite hat keine nächste
        let kurz: Fetch = |_| Ok(Answer { rejected: 3, ..antwort(0) });
        l.page(frage("e"), kurz, true).unwrap();
        assert!(!l.lock().iter().any(|x| x.ask == Ask { offset: 12, ..frage("e") }));
    }

    #[test]
    fn absturz_haelt_niemanden_auf_und_es_werden_nicht_beliebig_viele() {
        let f: Fetch = |a| if a.tags == "x" { panic!("Absicht") } else { Ok(antwort(1)) };
        let l = neu();
        assert!(std::panic::catch_unwind(|| l.one(&frage("x"), f)).is_err());
        assert!(!slot(&mut l.lock(), &frage("x")).busy);
        for i in 0..100 {
            l.one(&frage(&i.to_string()), f).unwrap();
        }
        assert_eq!(l.lock().len(), MAX);
        // Beim Öffnen der Oberfläche: die zuletzt gezeigte, wenn sie nicht mehr neu ist
        l.wake(|_| panic!("ist noch neu"));
        altern(l, &frage("99"), 5000);
        l.wake(|a| Ok(antwort(a.tags.parse().unwrap())));
        bis(|| l.one(&frage("99"), f).unwrap().server == "99");
    }
}
