//! Laufzeit-Statistik des Nodes: alle 5 s eine Messung (Arbeitsspeicher, CPU, Threads, Verbindungen, Peer-Sitzungen,
//! Downloads, abgespielte Videos, gesendete Bytes). Daraus entstehen ein Verlauf der letzten Stunde, Spitzenwerte und
//! eine Auswertung nach Szenario (Leerlauf, liefert, lädt, spielt ab) und nach Zahl paralleler Peer-Sitzungen.
//! Alles liegt nur im Arbeitsspeicher und beginnt beim Neustart von vorn.

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

pub const STEP_S: u64 = 5;
const KEEP: usize = 720; // eine Stunde bei 5 s
const POINTS: usize = 180;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Sample {
    pub t: u64,
    pub rss: u64,
    pub cpu: f32,
    pub threads: u32,
    pub conns: u32,
    pub sessions: u32,
    pub jobs: u32,
    pub plays: u32,
    /// gesendete Bytes pro Sekunde seit der letzten Messung
    pub tx: u64,
}

#[derive(Default, Clone, Debug)]
pub struct Agg {
    pub n: u64,
    cpu_sum: f64,
    cpu_max: f32,
    rss_sum: u128,
    rss_max: u64,
    thr_max: u32,
    sess_max: u32,
    tx_sum: u128,
    tx_max: u64,
}

impl Agg {
    fn add(&mut self, s: &Sample) {
        self.n += 1;
        self.cpu_sum += s.cpu as f64;
        self.cpu_max = self.cpu_max.max(s.cpu);
        self.rss_sum += s.rss as u128;
        self.rss_max = self.rss_max.max(s.rss);
        self.thr_max = self.thr_max.max(s.threads);
        self.sess_max = self.sess_max.max(s.sessions);
        self.tx_sum += s.tx as u128;
        self.tx_max = self.tx_max.max(s.tx);
    }

    fn json(&self) -> String {
        let n = self.n.max(1);
        format!(
            "{{\"n\":{},\"cpu_avg\":{:.1},\"cpu_max\":{:.1},\"rss_avg\":{},\"rss_max\":{},\"thr_max\":{},\"sess_max\":{},\"tx_avg\":{},\"tx_max\":{}}}",
            self.n,
            self.cpu_sum / n as f64,
            self.cpu_max,
            (self.rss_sum / n as u128) as u64,
            self.rss_max,
            self.thr_max,
            self.sess_max,
            (self.tx_sum / n as u128) as u64,
            self.tx_max
        )
    }
}

/// Tätigkeit des Nodes in diesem Moment.
pub fn activity(sessions: u32, jobs: u32, plays: u32) -> &'static str {
    if plays > 0 {
        "play"
    } else if jobs > 0 && sessions > 0 {
        "mixed"
    } else if jobs > 0 {
        "load"
    } else if sessions > 0 {
        "serve"
    } else {
        "idle"
    }
}

/// Gruppe nach Zahl gleichzeitiger Peer-Sitzungen.
pub fn parallel(sessions: u32) -> &'static str {
    match sessions {
        0 => "0",
        1..=4 => "1-4",
        5..=16 => "5-16",
        _ => "17+",
    }
}

#[derive(Default)]
struct State {
    buf: VecDeque<Sample>,
    act: BTreeMap<&'static str, Agg>,
    par: BTreeMap<&'static str, Agg>,
    all: Agg,
    peak_rss: (u64, u64),
    peak_cpu: (f32, u64),
    peak_sessions: (u32, u64),
    peak_threads: (u32, u64),
}

static ST: Mutex<Option<State>> = Mutex::new(None);
static PLAYS: AtomicUsize = AtomicUsize::new(0);

/// Zählt laufende Video-Auslieferungen, solange der Wächter lebt.
pub struct PlayGuard;

pub fn play_guard() -> PlayGuard {
    PLAYS.fetch_add(1, Ordering::SeqCst);
    PlayGuard
}

impl Drop for PlayGuard {
    fn drop(&mut self) {
        PLAYS.fetch_sub(1, Ordering::SeqCst);
    }
}

pub fn plays() -> u32 {
    PLAYS.load(Ordering::SeqCst) as u32
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(State::default))
}

fn record_into(st: &mut State, s: Sample) {
    st.buf.push_back(s);
    while st.buf.len() > KEEP {
        st.buf.pop_front();
    }
    st.act.entry(activity(s.sessions, s.jobs, s.plays)).or_default().add(&s);
    st.par.entry(parallel(s.sessions)).or_default().add(&s);
    st.all.add(&s);
    if s.rss > st.peak_rss.0 {
        st.peak_rss = (s.rss, s.t);
    }
    if s.cpu > st.peak_cpu.0 {
        st.peak_cpu = (s.cpu, s.t);
    }
    if s.sessions > st.peak_sessions.0 {
        st.peak_sessions = (s.sessions, s.t);
    }
    if s.threads > st.peak_threads.0 {
        st.peak_threads = (s.threads, s.t);
    }
}

pub fn record(s: Sample) {
    with(|st| record_into(st, s));
}

/// Fasst die Messungen zu höchstens `max` Punkten zusammen (Mittelwerte; Sitzungen und Spitzen als Maximum).
pub fn downsample(v: &[Sample], max: usize) -> Vec<Sample> {
    if max == 0 || v.len() <= max {
        return v.to_vec();
    }
    let group = (v.len() + max - 1) / max;
    v.chunks(group)
        .map(|c| {
            let n = c.len() as u64;
            Sample {
                t: c[c.len() - 1].t,
                rss: c.iter().map(|x| x.rss).sum::<u64>() / n,
                cpu: c.iter().map(|x| x.cpu).sum::<f32>() / n as f32,
                threads: c.iter().map(|x| x.threads).max().unwrap_or(0),
                conns: c.iter().map(|x| x.conns).max().unwrap_or(0),
                sessions: c.iter().map(|x| x.sessions).max().unwrap_or(0),
                jobs: c.iter().map(|x| x.jobs).max().unwrap_or(0),
                plays: c.iter().map(|x| x.plays).max().unwrap_or(0),
                tx: c.iter().map(|x| x.tx).sum::<u64>() / n,
            }
        })
        .collect()
}

fn map_json(m: &BTreeMap<&'static str, Agg>) -> String {
    let v: Vec<String> = m.iter().map(|(k, a)| format!("\"{k}\":{}", a.json())).collect();
    format!("{{{}}}", v.join(","))
}

pub fn json() -> String {
    let (cur, series, act, par, all, peaks) = with(|st| {
        let v: Vec<Sample> = st.buf.iter().copied().collect();
        (
            v.last().copied().unwrap_or_default(),
            downsample(&v, POINTS),
            map_json(&st.act),
            map_json(&st.par),
            st.all.json(),
            format!(
                "{{\"rss\":[{},{}],\"cpu\":[{:.1},{}],\"sessions\":[{},{}],\"threads\":[{},{}]}}",
                st.peak_rss.0, st.peak_rss.1, st.peak_cpu.0, st.peak_cpu.1, st.peak_sessions.0, st.peak_sessions.1, st.peak_threads.0, st.peak_threads.1
            ),
        )
    });
    let (mem_total, mem_avail) = crate::resources::parse_meminfo(&std::fs::read_to_string("/proc/meminfo").unwrap_or_default());
    let rows: Vec<String> = series
        .iter()
        .map(|s| format!("[{},{},{:.1},{},{},{},{},{},{}]", s.t, s.rss, s.cpu, s.threads, s.conns, s.sessions, s.jobs, s.plays, s.tx))
        .collect();
    format!(
        "{{\"ok\":true,\"step\":{STEP_S},\"now\":{{\"t\":{},\"rss\":{},\"cpu\":{:.1},\"threads\":{},\"conns\":{},\"sessions\":{},\"jobs\":{},\"plays\":{},\"tx\":{}}},\"mem_total\":{mem_total},\"mem_avail\":{mem_avail},\"peaks\":{peaks},\"all\":{all},\"act\":{act},\"par\":{par},\"cols\":[\"t\",\"rss\",\"cpu\",\"threads\",\"conns\",\"sessions\",\"jobs\",\"plays\",\"tx\"],\"series\":[{}]}}",
        cur.t,
        cur.rss,
        cur.cpu,
        cur.threads,
        cur.conns,
        cur.sessions,
        cur.jobs,
        cur.plays,
        cur.tx,
        rows.join(",")
    )
}

fn read(p: &str) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

/// Startet den Messfaden (eine Messung alle 5 s). Die CPU-Last ist wie überall in der Oberfläche in Prozent eines Kerns
/// gerechnet, bei mehreren Kernen sind also Werte über 100 % möglich.
pub fn start() {
    crate::thr::spawn(|| {
        let mut last: Option<(Instant, u64, u64)> = None;
        let (mut round, mut conns) = (0u64, 0u64);
        loop {
            crate::resources::sleep_aligned(STEP_S);
            let now = Instant::now();
            let (rss, threads) = crate::resources::parse_status(&read("/proc/self/status"));
            let ticks = crate::resources::parse_stat(&read("/proc/self/stat")).map(|x| x.0).unwrap_or(0);
            let tx_total = crate::stats::bytes_sent_total();
            let (cpu, tx) = match last {
                Some((t, pt, ptx)) => {
                    let dt = now.duration_since(t).as_secs_f64().max(0.001);
                    (((ticks.saturating_sub(pt)) as f64 / 100.0 / dt * 100.0) as f32, (tx_total.saturating_sub(ptx) as f64 / dt) as u64)
                }
                None => (0.0, 0),
            };
            last = Some((now, ticks, tx_total));
            // Nur jede Minute: Für diese Liste geht Linux die ganze Verbindungstabelle durch, auf Servern mit viel RAM ist sie groß
            // (gemessen auf einem VPS mit 18 GB: 0,5 % eines Kerns bei einer Abfrage alle 5 s).
            if round % (60 / STEP_S) == 0 {
                conns = crate::resources::count_established(&read("/proc/net/tcp")) + crate::resources::count_established(&read("/proc/net/tcp6"));
            }
            round += 1;
            record(Sample {
                t: crate::stats::now(),
                rss,
                cpu,
                threads: threads as u32,
                conns: conns as u32,
                sessions: crate::network::active_sessions() as u32,
                jobs: crate::stats::running_hashes().len() as u32,
                plays: plays(),
                tx,
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(t: u64, rss: u64, cpu: f32, sessions: u32, jobs: u32, plays: u32) -> Sample {
        Sample { t, rss, cpu, threads: 10 + sessions, conns: sessions, sessions, jobs, plays, tx: 1000 * sessions as u64 }
    }

    #[test]
    fn szenarien() {
        assert_eq!(activity(0, 0, 0), "idle");
        assert_eq!(activity(3, 0, 0), "serve");
        assert_eq!(activity(0, 2, 0), "load");
        assert_eq!(activity(3, 2, 0), "mixed");
        assert_eq!(activity(3, 2, 1), "play");
        assert_eq!(parallel(0), "0");
        assert_eq!(parallel(1), "1-4");
        assert_eq!(parallel(4), "1-4");
        assert_eq!(parallel(5), "5-16");
        assert_eq!(parallel(16), "5-16");
        assert_eq!(parallel(17), "17+");
    }

    #[test]
    fn auswertung_und_spitzen() {
        let mut st = State::default();
        record_into(&mut st, s(1, 20_000_000, 1.0, 0, 0, 0));
        record_into(&mut st, s(2, 22_000_000, 3.0, 0, 0, 0));
        record_into(&mut st, s(3, 40_000_000, 50.0, 8, 0, 0));
        assert_eq!(st.all.n, 3);
        assert_eq!(st.act["idle"].n, 2);
        assert_eq!(st.act["serve"].n, 1);
        assert_eq!(st.par["5-16"].n, 1);
        assert_eq!(st.peak_rss, (40_000_000, 3));
        assert_eq!(st.peak_cpu, (50.0, 3));
        assert_eq!(st.peak_sessions, (8, 3));
        let j = st.act["idle"].json();
        assert!(j.contains("\"n\":2") && j.contains("\"cpu_avg\":2.0") && j.contains("\"cpu_max\":3.0") && j.contains("\"rss_avg\":21000000"), "{j}");
    }

    #[test]
    fn puffer_und_verkleinern() {
        let mut st = State::default();
        for i in 0..(KEEP as u64 + 50) {
            record_into(&mut st, s(i, 1, 0.0, 0, 0, 0));
        }
        assert_eq!(st.buf.len(), KEEP);
        assert_eq!(st.buf.front().unwrap().t, 50);
        let v: Vec<Sample> = (0..720).map(|i| s(i, 100, 2.0, (i % 10) as u32, 0, 0)).collect();
        let d = downsample(&v, 180);
        assert_eq!(d.len(), 180);
        assert_eq!(d[0].sessions, 3); // Maximum aus 4 Messungen 0,1,2,3
        assert_eq!(d[179].t, 719);
        assert_eq!(downsample(&v[..10], 180).len(), 10);
    }

    #[test]
    fn wachter_zaehlt() {
        let a = plays();
        {
            let _g = play_guard();
            let _h = play_guard();
            assert_eq!(plays(), a + 2);
        }
        assert_eq!(plays(), a);
    }
}
