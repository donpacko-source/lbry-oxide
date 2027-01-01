//! Ein Video laden: Alle, die es haben, liefern zugleich.
//!
//! Je Auftrag gibt es eine Liste der Stücke (`Desk`) und Arbeiter, jeder mit einer Leitung zu einem Anbieter. Anbieter dürfen noch
//! dazukommen, während geladen wird. Zugleich empfangen wenige Leitungen (`Desk::allow`): Mehr nähmen sich an einer langsamen Leitung
//! nur gegenseitig etwas weg, und das Stück, das der Player als Nächstes braucht, käme später. Wer noch auf die Antwort eines Servers
//! wartet, zählt dabei nicht mit, dann bestellt ein anderer schon das nächste Stück. Bringen zwei Leitungen mehr spürbar etwas, bleiben
//! sie (`Pace`). Hängt ein Stück, holt es ein anderer zusätzlich, und der Auftrag endet mit dem letzten Stück, nicht mit der letzten
//! Leitung.

use super::*;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, RwLock, RwLockReadGuard};
use std::time::Instant;

/// So viele Leitungen empfangen anfangs zugleich.
const START: usize = 4;
/// So viele Leitungen hat ein fester Server höchstens offen, über alle Aufträge.
const PER_SERVER: usize = 8;
/// Wer so lange keine Antwort hat, belegt keinen Platz mehr.
const PATIENCE: Duration = Duration::from_millis(250);
/// So lange darf mitten im Stück Stille sein.
const QUIET: Duration = Duration::from_millis(1500);

fn most() -> usize {
    if crate::limits::phone() { 8 } else { 16 }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Ein Stück unterwegs, bei einem Anbieter.
pub(super) struct Flight {
    hash: String,
    peer: String,
    since: Instant,
    /// erstes Byte
    first: OnceLock<Instant>,
    /// letztes Byte, in Millisekunden nach `since`
    last: AtomicU64,
    got: AtomicU64,
    len: AtomicU64,
    /// Ein anderer war schneller.
    lost: AtomicBool,
    cut: Mutex<Option<TcpStream>>,
}

impl Flight {
    fn new(hash: &str, peer: &str) -> Arc<Flight> {
        Arc::new(Flight { hash: hash.into(), peer: peer.into(), since: Instant::now(), first: OnceLock::new(), last: AtomicU64::new(0), got: AtomicU64::new(0), len: AtomicU64::new(0), lost: AtomicBool::new(false), cut: Mutex::new(None) })
    }

    /// Unterbricht die Leitung, auch wenn der Arbeiter gerade auf Daten wartet.
    fn end(&self) {
        self.lost.store(true, Relaxed);
        if let Some(s) = lock(&self.cut).take() {
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
    }

    fn quiet(&self) -> Duration {
        self.since.elapsed().saturating_sub(Duration::from_millis(self.last.load(Relaxed)))
    }

    /// Bytes je Sekunde seit dem ersten Byte.
    fn rate(&self) -> Option<f64> {
        let t = self.first.get()?.elapsed().as_secs_f64();
        (t >= 0.3).then(|| self.got.load(Relaxed) as f64 / t)
    }

    /// Belegt es einen Platz?
    fn busy(&self) -> bool {
        match self.first.get() {
            None => self.since.elapsed() < PATIENCE,
            Some(_) => self.quiet() < QUIET,
        }
    }
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied()
}

fn sample(v: &mut VecDeque<f64>, x: f64) {
    v.push_back(x);
    if v.len() > 15 {
        v.pop_front();
    }
}

struct Desk {
    next: usize,
    retry: Vec<String>,
    claimed: HashSet<String>,
    landed: HashSet<String>,
    fly: Vec<Arc<Flight>>,
    /// Zeit bis zum ersten Byte und Tempo der letzten Stücke
    waits: VecDeque<f64>,
    rates: VecDeque<f64>,
    /// Tempo je Anbieter samt Wartezeit
    score: HashMap<String, f64>,
    /// Arbeiter, die auf einen Platz warten, und ihr Anbieter
    idle: HashMap<usize, String>,
    allow: usize,
    /// Arbeiter je Anbieter
    live: HashMap<String, usize>,
    /// Anbieter, bei denen einer aufgegeben hat
    gone: HashSet<String>,
}

impl Desk {
    fn new(landed: HashSet<String>) -> Desk {
        Desk { next: 0, retry: Vec::new(), claimed: HashSet::new(), landed, fly: Vec::new(), waits: VecDeque::new(), rates: VecDeque::new(), score: HashMap::new(), idle: HashMap::new(), allow: START, live: HashMap::new(), gone: HashSet::new() }
    }

    fn busy(&self) -> usize {
        self.fly.iter().filter(|f| f.busy()).count()
    }

    /// Lohnt es sich, dieses Stück noch woanders zu bestellen? Ja, wenn die Antwort doppelt so lange braucht wie üblich, wenn nichts
    /// mehr kommt, oder wenn es viel langsamer läuft als die anderen. Ist die eigene Leitung langsam, sind es alle gleich.
    fn late(&self, f: &Flight) -> bool {
        if f.first.get().is_none() {
            let usual = median(self.waits.iter().copied().collect()).map_or(1.5, |m| (2.0 * m).max(0.5));
            return f.since.elapsed().as_secs_f64() >= usual;
        }
        if f.quiet() >= QUIET {
            return true;
        }
        let Some(rate) = f.rate() else { return false };
        let rest = f.len.load(Relaxed).saturating_sub(f.got.load(Relaxed)) as f64 / rate.max(1.0);
        let all = self.rates.iter().copied().chain(self.fly.iter().filter_map(|x| x.rate())).collect();
        rest > 1.0 && median(all).is_some_and(|m| rate < m / 3.0)
    }

    /// Darf `peer` dieses Stück zusätzlich holen? Derselbe Anbieter erst nach einer Weile, über eine neue Leitung. Bei einem Seeder über
    /// iroh teilen sich alle eine Verbindung: Dasselbe Stück dort noch einmal zu bestellen, bremst nur.
    fn helps(&self, hash: &str, peer: &str) -> bool {
        let same = crate::mesh::id_of(peer).is_none();
        let mut n = 0;
        self.fly.iter().filter(|f| f.hash == hash).all(|f| {
            n += 1;
            self.late(f) && (f.peer != peer || same && f.since.elapsed() >= Duration::from_secs(3))
        }) && (1..3).contains(&n)
    }

    /// Was eine weitere Leitung zu diesem Anbieter verspricht. Was er schon liefert, teilt sich vielleicht seine Leitung. Wen noch
    /// keiner kennt, der darf einmal zeigen, was er kann.
    fn worth(&self, peer: &str) -> f64 {
        let n = self.fly.iter().filter(|f| f.peer == peer).count();
        self.score.get(peer).copied().unwrap_or(1e12) / (1 + n) as f64
    }

    /// Sind für die freien Plätze genug bessere Anbieter bereit?
    fn outranked(&self, me: usize, peer: &str, free: usize) -> bool {
        let mine = self.worth(peer) * 1.1;
        self.idle.iter().filter(|(i, p)| **i != me && self.worth(p) > mine).count() >= free
    }
}

/// Sucht, wie viele Leitungen zugleich das meiste bringen: Sind alle Plätze belegt, dürfen zwei mehr. Wird es dadurch nicht spürbar
/// schneller, geht es wieder zurück, und der nächste Versuch kommt erst nach einer Weile.
#[derive(Default)]
struct Pace {
    from: Option<(Instant, u64)>,
    before: Option<f64>,
    hold: Option<Instant>,
}

impl Pace {
    fn tick(&mut self, now: Instant, rx: u64, full: bool, allow: &mut usize, most: usize) {
        if !full || self.hold.is_some_and(|h| now < h) {
            self.from = None;
            return;
        }
        let (t, n) = *self.from.get_or_insert((now, rx));
        let span = (now - t).as_secs_f64();
        if span < 1.0 {
            return;
        }
        let rate = (rx - n) as f64 / span;
        self.from = None;
        match self.before.take() {
            Some(b) if rate < b * 1.15 => {
                *allow = allow.saturating_sub(2).max(START);
                self.hold = Some(now + Duration::from_secs(15));
            }
            _ if *allow + 2 <= most => {
                *allow += 2;
                self.before = Some(rate);
            }
            _ => {}
        }
    }
}

pub(super) struct Pull {
    sd: String,
    since: u64,
    limit: u64,
    /// Reihenfolge beim Laden und Reihenfolge im Video
    order: Vec<String>,
    by_pos: Vec<String>,
    nums: HashMap<String, i64>,
    desk: Mutex<Desk>,
    moved: Condvar,
    gate: Gate,
    conn: Mutex<Option<Conn>>,
    rx: AtomicU64,
    /// Der Auftrag ist zu Ende: Nichts wird mehr gespeichert.
    over: RwLock<bool>,
}

/// Liest mit, wie weit ein Stück ist, und hört auf, wenn es niemand mehr braucht.
struct Meter<'a> {
    from: &'a mut dyn Read,
    pull: &'a Pull,
    f: &'a Flight,
}

impl Read for Meter<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.f.lost.load(Relaxed) || self.pull.ended() {
            return Err(std::io::Error::other("wird nicht mehr gebraucht"));
        }
        let n = self.from.read(buf)?;
        if n > 0 {
            self.f.first.get_or_init(Instant::now);
            self.f.got.fetch_add(n as u64, Relaxed);
            self.f.last.store(self.f.since.elapsed().as_millis() as u64, Relaxed);
            self.pull.rx.fetch_add(n as u64, Relaxed);
        }
        Ok(n)
    }
}

/// Wofür ein Stück geholt wird.
pub(super) struct For<'a> {
    pull: &'a Pull,
    f: &'a Flight,
    lead: bool,
}

impl For<'_> {
    pub(super) fn read(&self, from: &mut dyn Read, n: usize, asked: Instant, put: &mut dyn FnMut(&[u8]) -> Result<(), String>) -> Result<(), String> {
        self.f.len.store(n as u64, Relaxed);
        let mut m = Meter { from, pull: self.pull, f: self.f };
        if self.lead {
            read_piece(&mut Counted { from: &mut m, gate: &self.pull.gate, len: n as u64, got: 0, asked, first: None }, n, put)
        } else {
            read_piece(&mut m, n, put)
        }
    }

    /// Solange das Ergebnis lebt, endet der Auftrag nicht: Was nach dem Löschen eines Videos noch ankäme, gehörte niemandem.
    pub(super) fn may_save(&self) -> Result<RwLockReadGuard<'_, bool>, String> {
        let g = self.pull.over.read().unwrap_or_else(|e| e.into_inner());
        if *g { Err("Auftrag beendet".into()) } else { Ok(g) }
    }
}

/// Offene Leitungen je festem Server, über alle Aufträge.
static LINES: Mutex<Option<HashMap<String, usize>>> = Mutex::new(None);

/// Ein Arbeiter. Meldet sich beim Ende ab, wie auch immer es kommt.
struct Seat {
    pull: Arc<Pull>,
    peer: String,
    me: usize,
}

impl Drop for Seat {
    fn drop(&mut self) {
        if let Some(n) = lock(&LINES).as_mut().and_then(|m| m.get_mut(&self.peer)) {
            *n = n.saturating_sub(1);
        }
        let mut d = lock(&self.pull.desk);
        d.idle.remove(&self.me);
        d.gone.insert(self.peer.clone());
        if let Some(n) = d.live.get_mut(&self.peer) {
            *n -= 1;
        }
        drop(d);
        self.pull.moved.notify_all();
    }
}

impl Pull {
    pub(super) fn new(limit: u64, sd: &str, since: u64, order: Vec<String>, by_pos: Vec<String>, nums: HashMap<String, i64>, conn: Option<Conn>) -> Arc<Pull> {
        let landed: HashSet<String> = by_pos.iter().filter(|h| Network::have(h)).cloned().collect();
        crate::stats::job_part(sd, landed.len(), by_pos.len());
        Arc::new(Pull { sd: sd.into(), since, limit, order, by_pos, nums, desk: Mutex::new(Desk::new(landed)), moved: Condvar::new(), gate: Gate::default(), conn: Mutex::new(conn), rx: AtomicU64::new(0), over: RwLock::new(false) })
    }

    fn ended(&self) -> bool {
        *self.over.read().unwrap_or_else(|e| e.into_inner()) || cancels(&self.sd) != self.since
    }

    fn land(&self, d: &mut Desk, hash: &str) {
        if d.landed.insert(hash.to_string()) {
            crate::stats::job_got(&self.sd);
        }
    }

    /// Lädt, bis alles da ist oder keiner mehr etwas beitragen kann. Über `more` kommen weitere Anbieter herein.
    pub(super) fn run(self: &Arc<Self>, peers: &[String], more: Option<&Receiver<Vec<String>>>) {
        let fixed = fixed_peers();
        let (mut known, mut queue) = (HashSet::new(), VecDeque::new());
        let mut add = |q: &mut VecDeque<String>, l: Vec<String>| q.extend(l.into_iter().filter(|p| known.insert(p.clone())));
        add(&mut queue, peers.to_vec());
        let (mut more, mut pace, mut me, mut alone) = (more, Pace::default(), 0, false);
        let most = most();
        let total = self.by_pos.iter().collect::<HashSet<_>>().len();
        let mut d = lock(&self.desk);
        while d.landed.len() < total && !self.ended() {
            while let Some(r) = more {
                match r.try_recv() {
                    Ok(l) => add(&mut queue, l),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => more = None,
                }
            }
            // Je Anbieter eine Leitung, zu den festen Servern mehrere. Gibt es nur wenige Anbieter, auch zu ihnen
            let left = total - d.landed.len();
            let mut want: Vec<String> = Vec::new();
            let all = |d: &Desk| d.live.values().sum::<usize>();
            while all(&d) + want.len() < most {
                let Some(p) = queue.pop_front() else { break };
                want.push(p);
            }
            for p in fixed.iter().filter(|p| !d.gone.contains(*p)) {
                let n = d.live.get(p).copied().unwrap_or(0);
                if n > 0 {
                    want.extend(std::iter::repeat_n(p.clone(), left.div_ceil(2).clamp(1, 4).saturating_sub(n)));
                }
            }
            if want.is_empty() && queue.is_empty() && all(&d) < START.min(left) {
                let few = d.live.iter().filter(|(p, n)| (1..3).contains(*n) && !d.gone.contains(*p)).min_by_key(|(_, n)| **n).map(|(p, _)| p.clone());
                want.extend(few);
            }
            for p in want {
                if all(&d) >= most {
                    break;
                }
                if fixed.contains(&p) {
                    let mut g = lock(&LINES);
                    let n = g.get_or_insert_with(HashMap::new).entry(p.clone()).or_default();
                    if *n >= PER_SERVER && d.live.get(&p).copied().unwrap_or(0) > 0 {
                        continue;
                    }
                    *n += 1;
                }
                me += 1;
                *d.live.entry(p.clone()).or_default() += 1;
                let seat = Seat { pull: self.clone(), peer: p, me };
                // Ohne Platz für einen weiteren Thread meldet sich der Arbeiter gleich wieder ab, das braucht den Tisch
                drop(d);
                let _ = crate::thr::try_spawn(move || work(seat));
                d = lock(&self.desk);
            }
            if all(&d) == 0 && queue.is_empty() && more.is_none() {
                break;
            }
            // Keiner mehr da, aber die Suche läuft noch
            if alone != (all(&d) == 0) {
                alone = !alone;
                crate::stats::job_state(&self.sd, &if alone { "suche Peers".to_string() } else { format!("{} Peers gefunden, lade", d.live.values().filter(|n| **n > 0).count()) }, true);
            }
            let full = d.busy() >= d.allow && !d.idle.is_empty();
            let mut allow = d.allow;
            pace.tick(Instant::now(), self.rx.load(Relaxed), full, &mut allow, most);
            d.allow = allow;
            d = self.moved.wait_timeout(d, Duration::from_millis(50)).unwrap_or_else(|e| e.into_inner()).0;
        }
        let fly = std::mem::take(&mut d.fly);
        drop(d);
        // Wer gerade speichert, darf noch fertig werden, danach kommt nichts mehr dazu
        *self.over.write().unwrap_or_else(|e| e.into_inner()) = true;
        fly.iter().for_each(|f| f.end());
        self.gate.open();
        self.moved.notify_all();
    }

    /// Was nach `run` noch fehlt.
    pub(super) fn missing(&self) -> Vec<String> {
        self.by_pos.iter().filter(|h| !Network::have(h)).cloned().collect()
    }

    /// Das nächste Stück für diesen Arbeiter, und ob es schon ein anderer holt.
    fn choose(&self, d: &mut Desk, peer: &str, lacks: &HashSet<String>) -> Option<String> {
        if let Some(i) = d.retry.iter().rposition(|h| !lacks.contains(h)) {
            return Some(d.retry.remove(i));
        }
        if let Some(p) = playhead_get(&self.sd) {
            let near = || self.by_pos.iter().skip(p);
            if let Some(h) = near().take(24).find(|h| !d.claimed.contains(*h) && !Network::have(h)) {
                d.claimed.insert(h.clone());
                return Some(h.clone());
            }
            // Der Player braucht es gleich, und es kommt nicht voran
            if let Some(h) = near().take(2).find(|h| !lacks.contains(*h) && !d.landed.contains(*h) && d.helps(h, peer)) {
                return Some(h.clone());
            }
        }
        while let Some(h) = self.order.get(d.next) {
            d.next += 1;
            if d.claimed.insert(h.clone()) {
                return Some(h.clone());
            }
        }
        self.by_pos.iter().find(|h| !lacks.contains(*h) && !d.landed.contains(*h) && d.helps(h, peer)).cloned()
    }

    /// Wartet auf einen Platz und ein Stück. `None`: Für diesen Anbieter gibt es nichts mehr zu tun.
    fn pick(&self, me: usize, peer: &str, lacks: &HashSet<String>) -> Option<Arc<Flight>> {
        let mut d = lock(&self.desk);
        loop {
            if self.ended() {
                return None;
            }
            let free = d.allow.saturating_sub(d.busy());
            if free > 0 && !d.outranked(me, peer, free) {
                while let Some(h) = self.choose(&mut d, peer, lacks) {
                    if Network::have(&h) {
                        self.land(&mut d, &h);
                        self.moved.notify_all();
                        continue;
                    }
                    d.idle.remove(&me);
                    let f = Flight::new(&h, peer);
                    d.fly.push(f.clone());
                    return Some(f);
                }
                if d.fly.is_empty() {
                    return None;
                }
            }
            // Wem etwas fehlt, auf den soll niemand warten
            if lacks.is_empty() {
                d.idle.insert(me, peer.to_string());
            }
            d = self.moved.wait_timeout(d, Duration::from_millis(50)).unwrap_or_else(|e| e.into_inner()).0;
        }
    }

    fn done(&self, f: &Arc<Flight>, ok: bool) {
        let mut d = lock(&self.desk);
        d.fly.retain(|x| !Arc::ptr_eq(x, f));
        if ok {
            self.land(&mut d, &f.hash);
            if let Some(t) = f.first.get() {
                let (wait, run, n) = ((*t - f.since).as_secs_f64(), t.elapsed().as_secs_f64(), f.got.load(Relaxed) as f64);
                sample(&mut d.waits, wait);
                // Kleine Stücke sagen nichts über das Tempo
                if n >= 256.0 * 1024.0 {
                    sample(&mut d.rates, n / run.max(0.001));
                    let s = d.score.entry(f.peer.clone()).or_insert(n / (wait + run));
                    *s = *s * 0.6 + n / (wait + run) * 0.4;
                }
            }
            d.fly.iter().filter(|x| x.hash == f.hash).for_each(|x| x.end());
        } else if !f.lost.load(Relaxed) && !d.landed.contains(&f.hash) && !d.fly.iter().any(|x| x.hash == f.hash) && !d.retry.contains(&f.hash) {
            d.retry.push(f.hash.clone());
        }
        drop(d);
        self.moved.notify_all();
    }
}

fn work(seat: Seat) {
    let (p, peer) = (&*seat.pull, seat.peer.as_str());
    let kept = {
        let mut c = lock(&p.conn);
        if c.as_ref().is_some_and(|c| c.0 == peer) { c.take() } else { None }
    };
    let mut kept_used = kept.is_some();
    let mut link = match kept.map(|c| Ok(c.1)).unwrap_or_else(|| Network::connect_peer(peer)) {
        Ok(l) => l,
        Err(e) => {
            warn!("connect {}: {}", peer, e);
            return;
        }
    };
    let _conn = crate::traffic::conn_open("out", &link.addr().unwrap_or_else(|| peer.to_string()));
    let shown = crate::mesh::shown(peer);
    // Verbunden wird sofort, bestellt erst, wenn das erste Stück da ist
    let mut lead = p.gate.lead(peer);
    let mut extra = if lead { None } else { p.gate.wait(peer) };
    // Was dieser Anbieter nicht hat, und wie oft er zuletzt in Folge passen musste
    let (mut lacks, mut misses) = (HashSet::new(), 0);
    loop {
        let f = match extra.take() {
            Some(h) => {
                info!("erstes Stück zusätzlich {} @ {}", h, peer);
                let f = Flight::new(&h, peer);
                lock(&p.desk).fly.push(f.clone());
                f
            }
            None => match p.pick(seat.me, peer, &lacks) {
                Some(f) => f,
                None => break,
            },
        };
        let num = p.nums.get(&f.hash).copied().unwrap_or(-1);
        crate::blobtrack::begin(&f.hash, &p.sd, num, shown);
        let t0 = Instant::now();
        if lead {
            p.gate.begin(&f.hash);
        }
        let hook = |l: &Link| *lock(&f.cut) = if let Link::Tcp(s) = l { s.try_clone().ok() } else { None };
        hook(&link);
        let mut r = Network::fetch_gated(p.limit, &mut link, &f.hash, Some(&For { pull: p, f: &f, lead }));
        let unwanted = || f.lost.load(Relaxed) || p.ended();
        if r.is_err() && !unwanted() && (std::mem::take(&mut kept_used) || link.again()) {
            // Die übernommene Verbindung taugt nicht mehr, oder dem Seeder zu Hause ist das Netz kurz weggebrochen: einmal neu
            if let Ok(l) = Network::connect_peer(peer) {
                link = l;
                hook(&link);
                r = Network::fetch_gated(p.limit, &mut link, &f.hash, Some(&For { pull: p, f: &f, lead: false }));
            }
        }
        kept_used = false;
        if std::mem::take(&mut lead) {
            p.gate.open();
        }
        lock(&f.cut).take();
        p.done(&f, r.is_ok());
        let ms = t0.elapsed().as_millis() as u64;
        match r {
            Ok(()) => {
                let bytes = fs::metadata(crate::shelf::path(&f.hash)).map(|m| m.len()).unwrap_or(0);
                crate::blobtrack::end(&f.hash, &p.sd, num, shown, None, bytes, ms);
                misses = 0;
            }
            Err(_) if unwanted() => {
                crate::blobtrack::dropped(&f.hash, shown);
                if p.ended() {
                    break;
                }
                info!("{} war woanders schneller da als bei {}", f.hash, peer);
                match Network::connect_peer(peer) {
                    Ok(l) => link = l,
                    Err(_) => break,
                }
            }
            Err(e) => {
                crate::blobtrack::end(&f.hash, &p.sd, num, shown, Some(&e), 0, ms);
                info!("miss {} @ {}: {}", f.hash, peer, e);
                // Fehlt ihm nur dieses Stück, geht es mit den nächsten weiter. Nach dreien in Folge hat er wohl auch den Rest nicht
                misses += 1;
                if misses >= 3 || crate::blobtrack::classify(&e) != "missing" {
                    break;
                }
                lacks.insert(f.hash.clone());
            }
        }
    }
    if lead {
        p.gate.open(); // es gab nichts zu holen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hash: &str, peer: &str, ago: f64, first: Option<f64>, got: u64, quiet: f64) -> Arc<Flight> {
        let now = Instant::now();
        let back = |s: f64| now - Duration::from_secs_f64(s);
        let f = Flight { hash: hash.into(), peer: peer.into(), since: back(ago), first: OnceLock::new(), last: AtomicU64::new(((ago - quiet) * 1000.0) as u64), got: AtomicU64::new(got), len: AtomicU64::new(2 << 20), lost: AtomicBool::new(false), cut: Mutex::new(None) };
        if let Some(s) = first {
            let _ = f.first.set(back(s));
        }
        Arc::new(f)
    }

    fn desk(fly: Vec<Arc<Flight>>, waits: &[f64], rates: &[f64]) -> Desk {
        let mut d = Desk::new(HashSet::new());
        (d.fly, d.waits, d.rates) = (fly, waits.iter().copied().collect(), rates.iter().copied().collect());
        d
    }

    #[test]
    fn haengende_antwort_wird_woanders_geholt() {
        let f = |ago| desk(vec![at("h", "a:1", ago, None, 0, ago)], &[0.1, 0.1, 0.1], &[]);
        assert!(!f(0.4).helps("h", "b:1"));
        assert!(f(0.6).helps("h", "b:1"));
        assert!(!f(0.6).helps("h", "a:1"), "derselbe Server erst später");
        assert!(f(3.1).helps("h", "a:1"));
        assert!(!f(9.0).helps("x", "b:1"), "nicht unterwegs");
        // Antwortet der Server immer langsam, ist das nicht verdächtig
        assert!(!desk(vec![at("h", "a:1", 2.0, None, 0, 2.0)], &[1.4, 1.5, 1.3], &[]).helps("h", "b:1"));
    }

    #[test]
    fn langsame_leitung_laedt_nichts_doppelt() {
        // Das erste Stück hatte die Leitung für sich (1 MB/s), jetzt teilen sich vier
        let four = ["a", "b", "c", "d"].map(|h| at(h, "a:1", 3.0, Some(2.9), 700_000, 0.1)).to_vec();
        let d = desk(four, &[0.05], &[1e6]);
        assert!(d.fly.iter().all(|f| !d.late(f)));
        // Einer unter schnellen Anbietern ist viel langsamer
        let d = desk(vec![at("h", "a:1", 2.0, Some(1.9), 200_000, 0.1)], &[0.05], &[8e6, 9e6, 7e6]);
        assert!(d.helps("h", "b:1"));
        // Fast fertig: nicht noch einmal
        let d = desk(vec![at("h", "a:1", 20.0, Some(19.9), 2_000_000, 0.1)], &[0.05], &[8e6, 9e6, 7e6]);
        assert!(!d.helps("h", "b:1"));
        // Mitten im Stück still
        assert!(desk(vec![at("h", "a:1", 3.0, Some(2.9), 200_000, 1.6)], &[0.05], &[]).helps("h", "b:1"));
    }

    /// Alle Arbeiter an einem iroh-Seeder teilen sich eine Verbindung. Ein anderer Anbieter darf dasselbe Stück nach einer Weile auch holen.
    #[test]
    fn dieselbe_leitung_bekommt_kein_stueck_zweimal() {
        let (home, far) = (format!("iroh:{}", "a".repeat(64)), "1.2.3.4:4444");
        let d = desk(vec![at("h", &home, 9.0, None, 0, 9.0)], &[], &[]);
        assert!(!d.helps("h", &home) && d.helps("h", far));
        let d = desk(vec![at("h", &home, 9.0, None, 0, 9.0), at("h", far, 9.0, None, 0, 9.0), at("h", "5.6.7.8:1", 9.0, None, 0, 9.0)], &[], &[]);
        assert!(!d.helps("h", "9.9.9.9:1"), "höchstens dreimal zugleich");
    }

    #[test]
    fn wartende_belegen_keinen_platz() {
        let d = desk(vec![at("a", "a:1", 0.1, None, 0, 0.1), at("b", "a:1", 0.5, None, 0, 0.5), at("c", "a:1", 2.0, Some(1.9), 9, 0.1), at("d", "a:1", 3.0, Some(2.0), 9, 1.6)], &[], &[]);
        assert_eq!(d.busy(), 2);
    }

    #[test]
    fn schnelle_anbieter_zuerst() {
        let mut d = desk(vec![], &[], &[]);
        d.score = [("a", 9e6), ("b", 8e6), ("c", 1e5)].map(|(p, s)| (p.to_string(), s)).into();
        d.idle = [(1, "a"), (2, "b"), (3, "c")].map(|(i, p)| (i, p.to_string())).into();
        assert!(d.outranked(3, "c", 2) && !d.outranked(3, "c", 3) && !d.outranked(2, "b", 2));
        assert!(!d.outranked(4, "neu", 1));
        // Gleich gute Anbieter wechseln sich ab, statt dass einer alles liefert
        d.fly = vec![at("h", "a", 0.1, None, 0, 0.1)];
        assert!(d.outranked(1, "a", 1) && !d.outranked(2, "b", 1));
    }

    /// `rate(n)`: Bytes je Sekunde bei n Leitungen. Zurück: erlaubte Leitungen je Sekunde.
    fn play(rate: impl Fn(usize) -> f64, secs: usize) -> Vec<usize> {
        let (mut p, mut allow, mut rx, mut out, t) = (Pace::default(), START, 0.0, Vec::new(), Instant::now());
        for i in 0..secs * 20 {
            p.tick(t + Duration::from_millis(50 * i as u64), rx as u64, true, &mut allow, 16);
            rx += rate(allow) * 0.05;
            if i % 20 == 19 {
                out.push(allow);
            }
        }
        out
    }

    #[test]
    fn mehr_leitungen_nur_wenn_es_hilft() {
        let v = play(|_| 1e6, 30);
        assert!(v.iter().filter(|n| **n > START).count() <= 4 && *v.iter().max().unwrap() == START + 2, "{v:?}");
        let v = play(|n| n as f64 * 1e6, 10);
        assert!(*v.last().unwrap() >= 12, "{v:?}");
        let v = play(|n| n.min(8) as f64 * 1e6, 14);
        assert_eq!(*v.last().unwrap(), 8, "{v:?}");
    }
}
