//! Benannte Threads und CPU-Zeit je Aufgabe (nur Anzeige für die Diagnose, ändert nichts am Ablauf).
//! `spawn` ersetzt `std::thread::spawn`: der Thread heißt nach Datei und Zeile des Aufrufs (zum Beispiel "chansize:170").
//! Unter Linux und Android liest `top_json` aus /proc/self/task die verbrauchte CPU-Zeit und fasst Threads gleichen Namens zusammen.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

#[track_caller]
pub fn spawn<F, T>(f: F) -> std::thread::JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    match try_spawn(f) {
        Ok(h) => h,
        Err(e) => panic!("Thread konnte nicht gestartet werden: {e}"),
    }
}

/// Wie `spawn`, meldet aber, wenn das System keinen weiteren Thread erlaubt.
#[track_caller]
pub fn try_spawn<F, T>(f: F) -> std::io::Result<std::thread::JoinHandle<T>>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let l = std::panic::Location::caller();
    let stem = l.file().rsplit(['/', '\\']).next().unwrap_or("?").trim_end_matches(".rs");
    let mut name = format!("{}:{}", stem, l.line());
    if name.len() > 15 {
        // Linux kürzt Threadnamen auf 15 Zeichen: lieber den Anfang des Dateinamens kürzen, die Zeile soll bleiben
        let tail = format!(":{}", l.line());
        let keep = 15usize.saturating_sub(tail.len());
        name = format!("{}{}", stem.chars().take(keep).collect::<String>(), tail);
    }
    std::thread::Builder::new().name(name).spawn(f)
}

/// name -> (Anzahl Threads, CPU-Ticks gesamt)
fn snapshot() -> HashMap<String, (u64, u64)> {
    let mut m: HashMap<String, (u64, u64)> = HashMap::new();
    let Ok(rd) = std::fs::read_dir("/proc/self/task") else { return m };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(stat) = std::fs::read_to_string(p.join("stat")) else { continue };
        // Format: tid (comm) state ... ; comm kann Leerzeichen und Klammern enthalten, also ab der letzten ")" zählen
        let (Some(a), Some(b)) = (stat.find('('), stat.rfind(')')) else { continue };
        let comm = stat[a + 1..b].to_string();
        let rest: Vec<&str> = stat[b + 1..].split_whitespace().collect();
        // rest[0] = state, utime = Feld 14 -> rest[11], stime = rest[12]
        let ut: u64 = rest.get(11).and_then(|v| v.parse().ok()).unwrap_or(0);
        let st: u64 = rest.get(12).and_then(|v| v.parse().ok()).unwrap_or(0);
        let x = m.entry(comm).or_insert((0, 0));
        x.0 += 1;
        x.1 += ut + st;
    }
    m
}

/// CPU-Ticks des ganzen Prozesses seit Start (auch von Threads, die schon beendet sind), aus /proc/self/stat.
fn proc_ticks() -> Option<u64> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let b = stat.rfind(')')?;
    let rest: Vec<&str> = stat[b + 1..].split_whitespace().collect();
    let ut: u64 = rest.get(11)?.parse().ok()?;
    let st: u64 = rest.get(12)?.parse().ok()?;
    Some(ut + st)
}

/// Beendete Threads: Name -> (Anzahl, CPU-Ticks). Ein Abtaster liest alle 5 Sekunden /proc/self/task und merkt sich je Thread-Nummer
/// Name und CPU-Ticks; ist die Nummer beim nächsten Mal weg, wird der letzte Stand verbucht. Was zwischen zwei Abtastungen kommt
/// und geht, wird nicht erfasst und bleibt in der Differenz zur Prozess-Summe sichtbar.
static EXITED: Mutex<Option<HashMap<String, (u64, u64)>>> = Mutex::new(None);

/// Liest alle Threads: Nummer -> (Name, Ticks).
fn task_list() -> HashMap<u32, (String, u64)> {
    let mut m = HashMap::new();
    let Ok(rd) = std::fs::read_dir("/proc/self/task") else { return m };
    for e in rd.flatten() {
        let Some(tid) = e.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
        let Ok(stat) = std::fs::read_to_string(e.path().join("stat")) else { continue };
        let (Some(a), Some(b)) = (stat.find('('), stat.rfind(')')) else { continue };
        let rest: Vec<&str> = stat[b + 1..].split_whitespace().collect();
        let ut: u64 = rest.get(11).and_then(|v| v.parse().ok()).unwrap_or(0);
        let st: u64 = rest.get(12).and_then(|v| v.parse().ok()).unwrap_or(0);
        m.insert(tid, (stat[a + 1..b].to_string(), ut + st));
    }
    m
}

/// Verbucht die Threads, die seit `seen` verschwunden sind, und gibt den neuen Stand zurück.
fn account_exits(seen: HashMap<u32, (String, u64)>, now: &HashMap<u32, (String, u64)>) {
    let mut g = EXITED.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    for (tid, (name, ticks)) in seen {
        if !now.contains_key(&tid) {
            let x = m.entry(name).or_insert((0, 0));
            x.0 += 1;
            x.1 += ticks;
        }
    }
}

/// Startet den Abtaster (nur dort, wo /proc/self/task existiert). Kostet je nach Gerät ein Promille bis ein halbes Prozent CPU.
pub fn start_sampler() {
    if !std::path::Path::new("/proc/self/task").exists() {
        return;
    }
    let _ = std::thread::Builder::new().name("thr-sample".into()).spawn(|| {
        let mut seen = task_list();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(5));
            let now = task_list();
            account_exits(std::mem::replace(&mut seen, now.clone()), &now);
        }
    });
}

/// Räumt auf, solange es etwas aufzuräumen gibt, und endet dann. `f` sagt, ob nichts mehr da ist.
pub struct Sweeper {
    on: std::sync::atomic::AtomicBool,
    every: std::time::Duration,
    f: fn() -> bool,
}

impl Sweeper {
    pub const fn new(every: std::time::Duration, f: fn() -> bool) -> Self {
        Sweeper { on: std::sync::atomic::AtomicBool::new(false), every, f }
    }

    /// Es kam etwas dazu.
    pub fn wake(&'static self) {
        use std::sync::atomic::Ordering::SeqCst;
        if self.on.swap(true, SeqCst) {
            return;
        }
        spawn(move || loop {
            std::thread::sleep(self.every);
            if (self.f)() {
                self.on.store(false, SeqCst);
                // Kam im selben Augenblick noch etwas dazu, geht es weiter
                if (self.f)() || self.on.swap(true, SeqCst) {
                    return;
                }
            }
        });
    }
}

/// CPU-Ticks (Benutzer + System) des aufrufenden Threads; 0, wo es /proc nicht gibt.
pub fn thread_ticks() -> u64 {
    let Ok(stat) = std::fs::read_to_string("/proc/thread-self/stat") else { return 0 };
    let Some(b) = stat.rfind(')') else { return 0 };
    let rest: Vec<&str> = stat[b + 1..].split_whitespace().collect();
    let ut: u64 = rest.get(11).and_then(|v| v.parse().ok()).unwrap_or(0);
    let st: u64 = rest.get(12).and_then(|v| v.parse().ok()).unwrap_or(0);
    ut + st
}

/// Adresse -> (Anzahl, Dauer in ms, CPU-Ticks) für die Oberflächen-Anfragen.
static REQS: Mutex<Option<HashMap<String, (u64, u64, u64)>>> = Mutex::new(None);

/// Kennzeichnet Kennungen in Adressen ("/api/x/<langer Hash>" -> "/api/x/:id"), damit die Tabelle klein bleibt.
fn req_key(method: &str, path: &str) -> String {
    let p = path.split('?').next().unwrap_or("");
    let segs: Vec<String> = p
        .split('/')
        .map(|s| {
            let hexish = s.len() >= 8 && s.chars().all(|c| c.is_ascii_hexdigit());
            if s.len() >= 24 || hexish || (!s.is_empty() && s.chars().all(|c| c.is_ascii_digit())) {
                ":id".to_string()
            } else {
                s.to_string()
            }
        })
        .collect();
    let mut k = segs.join("/");
    k.truncate(70);
    if method != "GET" {
        format!("{method} {k}")
    } else {
        k
    }
}

/// Misst eine Oberflächen-Anfrage von der Erstellung bis zum Ende des Gültigkeitsbereichs (Drop), egal wie die Funktion endet.
pub struct ReqTimer {
    key: String,
    t0: Instant,
    c0: u64,
}

impl ReqTimer {
    pub fn start(method: &str, path: &str) -> Self {
        ReqTimer { key: req_key(method, path), t0: Instant::now(), c0: thread_ticks() }
    }
}

impl Drop for ReqTimer {
    fn drop(&mut self) {
        let ms = self.t0.elapsed().as_millis() as u64;
        let cpu = thread_ticks().saturating_sub(self.c0);
        let mut g = REQS.lock().unwrap_or_else(|e| e.into_inner());
        let m = g.get_or_insert_with(HashMap::new);
        let key = if m.len() >= 200 && !m.contains_key(&self.key) { "(weitere)".to_string() } else { std::mem::take(&mut self.key) };
        let x = m.entry(key).or_insert((0, 0, 0));
        x.0 += 1;
        x.1 += ms;
        x.2 += cpu;
    }
}

static BASE: Mutex<Option<(Instant, HashMap<String, (u64, u64)>)>> = Mutex::new(None);

/// Die zehn Aufgaben mit der meisten CPU: gesamt seit Start und im letzten Fenster (0 bis 120 s).
/// `{"win":Sekunden,"top":[[name,threads,gesamt_s,fenster_s],...]}`
pub fn top_json() -> String {
    let now = snapshot();
    let proc_s = proc_ticks().map(|t| t as f64 / 100.0).unwrap_or(-1.0);
    let live_s = now.values().map(|v| v.1).sum::<u64>() as f64 / 100.0;
    if now.is_empty() {
        return "{\"win\":0,\"top\":[]}".to_string();
    }
    let t = Instant::now();
    let mut g = BASE.lock().unwrap_or_else(|e| e.into_inner());
    let (win, base) = match &*g {
        Some((t0, b)) => (t.duration_since(*t0).as_secs_f64(), b.clone()),
        None => (0.0, HashMap::new()),
    };
    if g.is_none() || win >= 120.0 {
        *g = Some((t, now.clone()));
    }
    drop(g);
    let mut rows: Vec<(String, u64, f64, f64)> = now
        .iter()
        .map(|(k, (n, ticks))| {
            let prev = base.get(k).map(|v| v.1).unwrap_or(*ticks);
            (k.clone(), *n, *ticks as f64 / 100.0, ticks.saturating_sub(prev) as f64 / 100.0)
        })
        .collect();
    // Namen mit den meisten Threads (auch wenn sie kaum Rechenzeit brauchen), um Thread-Lecks zu finden.
    let mut cnt: Vec<(String, u64)> = rows.iter().map(|r| (r.0.clone(), r.1)).filter(|r| r.1 > 1).collect();
    cnt.sort_by(|a, b| b.1.cmp(&a.1));
    cnt.truncate(8);
    let cnt_list: Vec<String> = cnt.iter().map(|(k, n)| format!("[{},{}]", crate::stats::json_str(k), n)).collect();
    rows.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
    rows.truncate(10);
    let list: Vec<String> = rows
        .iter()
        .map(|(k, n, tot, d)| format!("[{},{},{:.1},{:.1}]", crate::stats::json_str(k), n, tot, d))
        .collect();
    // Beendete Threads nach Name: die zehn mit der meisten CPU
    let mut ex: Vec<(String, u64, u64)> = EXITED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.0, v.1)).collect())
        .unwrap_or_default();
    let ex_total: u64 = ex.iter().map(|x| x.2).sum();
    ex.sort_by(|a, b| b.2.cmp(&a.2));
    ex.truncate(10);
    let mut rq: Vec<(String, u64, u64, u64)> = REQS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.0, v.1, v.2)).collect())
        .unwrap_or_default();
    rq.sort_by(|a, b| b.3.cmp(&a.3).then(b.2.cmp(&a.2)));
    rq.truncate(10);
    let rq_list: Vec<String> = rq
        .iter()
        .map(|(k, n, ms, t)| format!("[{},{},{:.1},{:.2}]", crate::stats::json_str(k), n, *ms as f64 / 1000.0, *t as f64 / 100.0))
        .collect();
    let ex_list: Vec<String> = ex.iter().map(|(k, n, t)| format!("[{},{},{:.1}]", crate::stats::json_str(k), n, *t as f64 / 100.0)).collect();
    format!(
        "{{\"win\":{:.0},\"top\":[{}],\"cnt\":[{}],\"proc\":{:.1},\"live\":{:.1},\"exited\":[{}],\"exited_s\":{:.1},\"reqs\":[{}],\"ann\":[{},{},{}],\"sig\":[{},{},{}],\"sigf\":[{},{},{},{},{},{}],\"bi\":{}}}",
        win,
        list.join(","),
        cnt_list.join(","),
        proc_s,
        live_s,
        ex_list.join(","),
        ex_total as f64 / 100.0,
        rq_list.join(","),
        crate::dht::ann_split().0,
        crate::dht::ann_split().1,
        crate::dht::ann_split().2,
        crate::hub::sig_stats().0,
        crate::hub::sig_stats().1,
        crate::hub::sig_stats().2,
        crate::hub::sig_forms()[0],
        crate::hub::sig_forms()[1],
        crate::hub::sig_forms()[2],
        crate::hub::sig_forms()[3],
        crate::hub::sig_forms()[4],
        crate::hub::sig_forms()[5],
        crate::blobindex::stat_json()
    )
}

static MEMC: Mutex<Option<(Instant, String)>> = Mutex::new(None);

/// Arbeitsspeicher nach Bereich (aus /proc/self/smaps): Summe von Anonym (Heap, Stacks) und Datei-Seiten,
/// dazu die zehn größten Bereiche nach Name. Höchstens alle 30 s neu gelesen. `{"rss":kB,"anon":kB,"file":kB,"top":[[name,kB],...]}`
pub fn mem_json() -> String {
    {
        let g = MEMC.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((t, s)) = &*g {
            if t.elapsed().as_secs() < 30 {
                return s.clone();
            }
        }
    }
    let out = mem_read();
    *MEMC.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), out.clone()));
    out
}

fn mem_read() -> String {
    let Ok(txt) = std::fs::read_to_string("/proc/self/smaps") else { return "{\"rss\":0,\"anon\":0,\"file\":0,\"top\":[]}".to_string() };
    let mut by: HashMap<String, u64> = HashMap::new();
    let (mut rss, mut anon) = (0u64, 0u64);
    let mut name = String::new();
    for line in txt.lines() {
        let first = line.split_whitespace().next().unwrap_or("");
        if first.contains('-') && first.chars().next().map(|c| c.is_ascii_hexdigit()).unwrap_or(false) && !first.ends_with(':') {
            // Kopfzeile: Adresse Rechte Offset Gerät Inode [Pfad]
            let mut it = line.split_whitespace();
            let _ = (it.next(), it.next(), it.next(), it.next(), it.next());
            let path: Vec<&str> = it.collect();
            let p = path.join(" ");
            name = if p.is_empty() {
                "[anon]".to_string()
            } else if let Some(i) = p.rfind('/') {
                p[i + 1..].to_string()
            } else {
                p
            };
            // Namen, die nur eine Nummer oder eine Adresse tragen, zusammenfassen
            if name.len() > 40 {
                name.truncate(40);
            }
        } else if let Some(v) = line.strip_prefix("Rss:") {
            let kb: u64 = v.trim().trim_end_matches("kB").trim().parse().unwrap_or(0);
            rss += kb;
            *by.entry(name.clone()).or_insert(0) += kb;
        } else if let Some(v) = line.strip_prefix("Anonymous:") {
            anon += v.trim().trim_end_matches("kB").trim().parse::<u64>().unwrap_or(0);
        }
    }
    let mut rows: Vec<(String, u64)> = by.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1));
    rows.truncate(10);
    let list: Vec<String> = rows.iter().map(|(k, v)| format!("[{},{}]", crate::stats::json_str(k), v)).collect();
    format!("{{\"rss\":{},\"anon\":{},\"file\":{},\"top\":[{}]}}", rss, anon, rss.saturating_sub(anon), list.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_os = "linux")]
    fn adressen_werden_zusammengefasst_und_zeit_gemessen() {
        assert_eq!(req_key("GET", "/api/meta?x=1"), "/api/meta");
        assert_eq!(req_key("POST", "/api/plive/chunk"), "POST /api/plive/chunk");
        assert_eq!(req_key("GET", &format!("/api/blob/{}", "ab".repeat(48))), "/api/blob/:id");
        assert_eq!(req_key("GET", "/api/x/12345"), "/api/x/:id");
        {
            let _t = ReqTimer::start("GET", "/api/test-zeit");
            let t = Instant::now();
            while t.elapsed().as_millis() < 30 {}
        }
        let j = top_json();
        assert!(j.contains("/api/test-zeit"), "Adresse fehlt: {j}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn abgetastete_threads_werden_nach_ende_verbucht() {
        let a = std::thread::Builder::new().name("thr-test-x".into()).spawn(|| {
            let t = Instant::now();
            let mut x = 0u64;
            while t.elapsed().as_millis() < 300 {
                x = x.wrapping_add(1);
            }
            x
        });
        let h = a.unwrap();
        std::thread::sleep(std::time::Duration::from_millis(200));
        let seen = task_list();
        assert!(seen.values().any(|v| v.0 == "thr-test-x"));
        let _ = h.join();
        let now = task_list();
        account_exits(seen, &now);
        let j = top_json();
        assert!(j.contains("thr-test-x"), "beendeter Thread fehlt: {j}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn top_json_has_process_total() {
        let j = super::top_json();
        assert!(j.contains("\"proc\":") && j.contains("\"live\":"), "{j}");
        let t = super::proc_ticks().expect("proc stat");
        assert!(t < 1_000_000);
    }
}
