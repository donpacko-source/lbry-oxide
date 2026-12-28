//! Die Listen der Startseite: Trends, Neu, Beliebt, Themen und die Bereiche unter „Medien“.
//!
//! An jeder neuen Liste rechnet ein Wallet-Server ein bis drei Sekunden, und was er weiß, vergisst er nach wenigen Sekunden wieder (gemessen
//! mit scripts/suchserver-messen.py). Deshalb:
//!
//!  * Was der Node vor kurzem bekam, gibt er sofort und frischt es nebenher auf.
//!  * Er holt drei Seiten hintereinander, die erste gibt er gleich weiter. Ist die letzte davon dran, kommen schon die nächsten drei.
//!  * Zwei gleiche Fragen zur selben Zeit gehen nur einmal hinaus.

use crate::hub::{Answer, DISCOVER_PAGE as PAGE};
use std::collections::VecDeque;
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

impl Ask {
    fn after(&self, pages: usize) -> Ask {
        Ask { offset: self.offset + (pages * PAGE) as u64, ..self.clone() }
    }
}

type Got = Result<Arc<Answer>, String>;
/// Holt ab dieser Seite so viele hintereinander und gibt jede weiter, sobald sie da ist.
type Fetch = fn(&Ask, usize, &mut dyn FnMut(Answer)) -> Result<(), String>;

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
const PAGES: usize = 3;
const MAX: usize = 60;

/// So lange zeigt der Node sie noch, während die neue kommt.
fn keep(order: &str) -> Duration {
    Duration::from_secs(if matches!(order, "trend" | "top") { 1800 } else { 600 })
}

pub struct Lists {
    all: Mutex<Vec<List>>,
    done: Condvar,
}

static LISTS: Lists = Lists::new();

/// Seiten, die gerade unterwegs sind. Was am Ende fehlt, gilt als gescheitert, auch nach einem Absturz: Sonst warteten andere vergeblich darauf.
struct Turn {
    of: &'static Lists,
    left: VecDeque<Ask>,
    err: String,
}

impl Turn {
    fn run(mut self, fetch: Fetch) {
        let Some(first) = self.left.front().cloned() else { return };
        let n = self.left.len();
        if let Err(e) = fetch(&first, n, &mut |a| self.put(Ok(a))) {
            self.err = e;
        }
    }

    fn put(&mut self, r: Result<Answer, String>) {
        let Some(ask) = self.left.pop_front() else { return };
        let mut g = self.of.lock();
        let l = slot(&mut g, &ask);
        l.busy = false;
        match r {
            Ok(a) => (l.got, l.fail) = (Some((Instant::now(), Arc::new(a))), None),
            Err(e) => l.fail = Some((Instant::now(), e)),
        }
        drop(g);
        self.of.done.notify_all();
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        while !self.left.is_empty() {
            self.put(Err(self.err.clone()));
        }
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

    /// Diese Seite und die folgenden holen, bis zu einer, die schon unterwegs ist.
    fn go(&'static self, mut g: MutexGuard<'_, Vec<List>>, ask: &Ask, pages: usize, fetch: Fetch) {
        let mut left = VecDeque::new();
        for a in (0..pages).map(|i| ask.after(i)) {
            let l = slot(&mut g, &a);
            if std::mem::replace(&mut l.busy, true) {
                break;
            }
            left.push_back(a);
        }
        drop(g);
        let t = Turn { of: self, left, err: "Abfrage abgebrochen".into() };
        let _ = crate::thr::try_spawn(move || t.run(fetch)); // ohne Thread gilt sie als gescheitert
    }

    fn one(&'static self, ask: &Ask, pages: usize, fetch: Fetch) -> Got {
        let start = Instant::now();
        let mut g = self.lock();
        loop {
            let l = slot(&mut g, ask);
            l.used = Instant::now();
            if let Some((t, a)) = l.got.as_ref().filter(|x| x.0.elapsed() < keep(&ask.order)) {
                let (a, old) = (a.clone(), t.elapsed() >= FRESH);
                if old && !l.busy {
                    self.go(g, ask, pages, fetch);
                }
                return Ok(a);
            }
            if !l.busy {
                // Auf diese Abfrage habe ich gewartet, und sie ging schief
                if let Some((_, e)) = l.fail.as_ref().filter(|f| f.0 > start) {
                    return Err(e.clone());
                }
                self.go(g, ask, pages, fetch);
                g = self.lock();
                continue;
            }
            g = self.done.wait_timeout(g, Duration::from_secs(1)).unwrap_or_else(|e| e.into_inner()).0;
        }
    }

    fn page(&'static self, ask: &Ask, fetch: Fetch) -> Got {
        let a = self.one(ask, PAGES, fetch)?;
        if a.items.len() + a.rejected >= PAGE {
            let next = ask.after(1);
            let mut g = self.lock();
            let l = slot(&mut g, &next);
            if !l.busy && l.got.as_ref().is_none_or(|x| x.0.elapsed() >= FRESH) {
                self.go(g, &next, PAGES, fetch);
            }
        }
        Ok(a)
    }

    /// Die zuletzt gezeigte Liste auffrischen.
    fn wake(&'static self, fetch: Fetch) {
        let g = self.lock();
        let last = g.iter().filter(|l| l.ask.offset == 0).max_by_key(|l| l.used);
        let old = last.filter(|l| !l.busy && l.got.as_ref().is_none_or(|x| x.0.elapsed() >= FRESH));
        if let Some(ask) = old.map(|l| l.ask.clone()) {
            self.go(g, &ask, PAGES, fetch);
        }
    }
}

impl Lists {
    /// Was der Node ohnehin nicht mehr zeigen würde, hergeben. Die Frage bleibt stehen: `wake` stellt sie beim nächsten Öffnen wieder.
    fn tidy(&self) {
        for l in self.lock().iter_mut().filter(|l| !l.busy) {
            if l.got.as_ref().is_some_and(|x| x.0.elapsed() >= keep(&l.ask.order)) {
                l.got = None;
            }
        }
    }
}

pub fn tidy() {
    LISTS.tidy();
}

fn fetch(a: &Ask, pages: usize, out: &mut dyn FnMut(Answer)) -> Result<(), String> {
    crate::hub::discover_pages(&a.kind, &a.order, &a.lang, &a.tags, a.days, a.offset, pages, out)
}

/// Eine Seite für die Oberfläche.
pub fn page(ask: &Ask) -> Got {
    LISTS.page(ask, fetch)
}

/// Nur diese eine Seite.
pub fn one(ask: &Ask) -> Got {
    LISTS.one(ask, 1, fetch)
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
        let f: Fetch = |_, _, out| Ok(out(antwort(N.fetch_add(1, SeqCst))));
        let (l, a) = (neu(), frage("a"));
        assert_eq!(l.one(&a, 1, f).unwrap().server, "0");
        assert_eq!(l.one(&a, 1, f).unwrap().server, "0");
        assert_eq!(N.load(SeqCst), 1, "neu genug: keine zweite Frage");
        altern(l, &a, 200);
        assert_eq!(l.one(&a, 1, f).unwrap().server, "0", "die alte kommt sofort");
        bis(|| l.one(&a, 1, f).unwrap().server == "1");
        altern(l, &a, 1900);
        assert_eq!(l.one(&a, 1, f).unwrap().server, "2", "zu alt: auf die neue warten");
        assert!(keep("new") < keep("trend"));
    }

    #[test]
    fn aufraeumen_behaelt_die_frage() {
        static N: AtomicUsize = AtomicUsize::new(0);
        let f: Fetch = |_, _, out| Ok(out(antwort(N.fetch_add(1, SeqCst))));
        let (l, a, b) = (neu(), frage("a"), frage("b"));
        let da = |x: &Ask| slot(&mut l.lock(), x).got.is_some();
        l.one(&b, 1, f).unwrap();
        l.one(&a, 1, f).unwrap();
        altern(l, &a, 1900);
        altern(l, &b, 1700);
        l.tidy();
        assert!(!da(&a) && da(&b), "nur was der Node ohnehin nicht mehr zeigte");
        // Beim nächsten Öffnen kommt die zuletzt gezeigte Liste trotzdem sofort in Gang
        l.wake(f);
        bis(|| da(&a));
        assert_eq!(N.load(SeqCst), 3);
    }

    #[test]
    fn gleiche_fragen_gehen_nur_einmal_hinaus() {
        static N: AtomicUsize = AtomicUsize::new(0);
        let f: Fetch = |_, _, out| {
            std::thread::sleep(Duration::from_millis(150));
            Ok(out(antwort(N.fetch_add(1, SeqCst))))
        };
        let l = neu();
        let h: Vec<_> = (0..6).map(|_| std::thread::spawn(move || l.one(&frage("b"), 1, f).unwrap().server.clone())).collect();
        assert!(h.into_iter().all(|h| h.join().unwrap() == "0"));
        assert_eq!(N.load(SeqCst), 1);
    }

    #[test]
    fn ein_fehler_gilt_nur_fuer_die_wartenden() {
        static N: AtomicUsize = AtomicUsize::new(0);
        let f: Fetch = |_, _, out| {
            std::thread::sleep(Duration::from_millis(100));
            if N.fetch_add(1, SeqCst) == 0 { Err("weg".into()) } else { Ok(out(antwort(7))) }
        };
        let l = neu();
        let h: Vec<_> = (0..4).map(|_| std::thread::spawn(move || l.one(&frage("c"), 1, f).err())).collect();
        assert!(h.into_iter().all(|h| h.join().unwrap().as_deref() == Some("weg")));
        assert_eq!(l.one(&frage("c"), 1, f).unwrap().server, "7", "die nächste Frage versucht es wieder");
        // Nebenher gescheitert: Die alte Liste bleibt
        N.store(0, SeqCst);
        altern(l, &frage("c"), 200);
        assert_eq!(l.one(&frage("c"), 1, f).unwrap().server, "7");
        bis(|| N.load(SeqCst) == 1 && !slot(&mut l.lock(), &frage("c")).busy);
        assert_eq!(l.one(&frage("c"), 1, f).unwrap().server, "7");
    }

    #[test]
    fn drei_seiten_in_einer_frage_und_die_naechsten_rechtzeitig() {
        static N: Mutex<Vec<(u64, usize)>> = Mutex::new(Vec::new());
        // Sechs Seiten gibt es. Die erste ist sofort da, die anderen brauchen etwas
        let f: Fetch = |a, n, out| {
            N.lock().unwrap().push((a.offset, n));
            for i in 0..n {
                let off = a.offset + 12 * i as u64;
                out(Answer { rejected: if off < 72 { PAGE } else { 0 }, ..antwort(off as usize) });
                std::thread::sleep(Duration::from_millis(80));
            }
            Ok(())
        };
        let (l, t) = (neu(), Instant::now());
        assert_eq!(l.page(&frage("d"), f).unwrap().server, "0");
        assert!(t.elapsed() < Duration::from_millis(70), "die erste wartet nicht auf die anderen");
        for off in (12..=72).step_by(12) {
            let a = l.page(&Ask { offset: off, ..frage("d") }, f).unwrap();
            assert_eq!((a.server.as_str(), a.rejected > 0), (off.to_string().as_str(), off < 72));
        }
        assert_eq!(*N.lock().unwrap(), [(0, 3), (36, 3), (72, 3)], "nach der letzten Seite keine weitere Frage");
        // Unterwegs abgebrochen: Was schon da war, gilt
        let halb: Fetch = |_, _, out| { out(antwort(1)); Err("weg".into()) };
        assert_eq!(l.one(&frage("e"), 3, halb).unwrap().server, "1");
        bis(|| slot(&mut l.lock(), &frage("e").after(2)).fail.is_some());
        assert!(!slot(&mut l.lock(), &frage("e").after(1)).busy);
    }

    #[test]
    fn absturz_haelt_niemanden_auf_und_es_werden_nicht_beliebig_viele() {
        let f: Fetch = |a, _, out| if a.tags == "x" { panic!("Absicht") } else { Ok(out(antwort(1))) };
        let l = neu();
        assert_eq!(l.one(&frage("x"), 1, f).err().as_deref(), Some("Abfrage abgebrochen"));
        for i in 0..100 {
            l.one(&frage(&i.to_string()), 1, f).unwrap();
        }
        assert_eq!(l.lock().len(), MAX);
        // Beim Öffnen der Oberfläche: die zuletzt gezeigte, wenn sie nicht mehr neu ist
        l.wake(|_, _, _| panic!("ist noch neu"));
        altern(l, &frage("99"), 5000);
        l.wake(|a, _, out| Ok(out(antwort(a.tags.parse().unwrap()))));
        bis(|| l.one(&frage("99"), 1, f).unwrap().server == "99");
    }
}
