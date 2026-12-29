//! Software-Projekte: welchen du folgst, und die Warteschlange „Alle Versionen sichern“.
//!
//!  * `projects.tsv`: Kanal-ID, Projekt, Kanalname, zuletzt gesehene Version. Rein lokal, kostet nichts.
//!  * `projects_queue.tsv`: SD-Hash, Größe, Titel. Der Node lädt die Dateien nacheinander, auch nach einem Neustart. Das
//!    Speicher-Limit gilt, es wird nichts anderes dafür gelöscht.

use crate::stats::json_str as q;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Mutex;
use std::time::Duration;

const FILE: &str = "projects.tsv";
const QUEUE: &str = "projects_queue.tsv";
const MAX: usize = 300;
const TRIES: u32 = 3;

static LOCK: Mutex<()> = Mutex::new(());
static PORT: AtomicU16 = AtomicU16::new(0);

#[derive(Default)]
struct Run {
    on: bool,
    current: String,
    note: String,
    failed: u64,
}
static RUN: Mutex<Run> = Mutex::new(Run { on: false, current: String::new(), note: String::new(), failed: 0 });

fn run<T>(f: impl FnOnce(&mut Run) -> T) -> T {
    f(&mut RUN.lock().unwrap_or_else(|e| e.into_inner()))
}

fn clean(s: &str, max: usize) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).take(max).collect::<String>().trim().to_string()
}

fn rows(path: &str, cols: usize) -> Vec<Vec<String>> {
    let t = std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    t.lines().map(|l| l.split('\t').map(String::from).collect::<Vec<_>>()).filter(|r| r.len() == cols).collect()
}

fn write(path: &str, r: &[Vec<String>]) -> Result<(), String> {
    let t: String = r.iter().map(|x| x.join("\t") + "\n").collect();
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, t).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| format!("Schreiben: {e}"))
}

fn same(r: &[String], cid: &str, project: &str) -> bool {
    r[0] == cid && r[1].to_lowercase() == project.to_lowercase()
}

/// Folgen oder die gesehene Version merken.
fn put(v: &mut Vec<Vec<String>>, cid: &str, project: &str, channel: &str, seen: &str) -> Result<(), String> {
    let (cid, project) = (cid.trim().to_ascii_lowercase(), clean(project, 60));
    if !crate::subs::is_hex40(&cid) || project.is_empty() {
        return Err("Projekt ungültig".into());
    }
    let new = vec![cid.clone(), project.clone(), clean(channel, 120), clean(seen, 60)];
    match v.iter().position(|r| same(r, &cid, &project)) {
        Some(i) => v[i] = new,
        None if v.len() >= MAX => return Err("Mehr als 300 Projekte gehen nicht".into()),
        None => v.push(new),
    }
    Ok(())
}

pub fn add(cid: &str, project: &str, channel: &str, seen: &str) -> Result<String, String> {
    {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut v = rows(FILE, 4);
        put(&mut v, cid, project, channel, seen)?;
        write(FILE, &v)?;
    }
    Ok(json())
}

pub fn del(cid: &str, project: &str) -> Result<String, String> {
    {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut v = rows(FILE, 4);
        v.retain(|r| !same(r, cid, project));
        write(FILE, &v)?;
    }
    Ok(json())
}

pub fn json() -> String {
    let (v, w) = {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        (rows(FILE, 4), rows(QUEUE, 3))
    };
    let items: Vec<String> = v.iter().map(|r| format!("{{\"cid\":{},\"project\":{},\"channel\":{},\"seen\":{}}}", q(&r[0]), q(&r[1]), q(&r[2]), q(&r[3]))).collect();
    let (cur, note, failed) = run(|r| (r.current.clone(), r.note.clone(), r.failed));
    format!("{{\"ok\":true,\"items\":[{}],\"left\":{},\"current\":{},\"note\":{},\"failed\":{failed}}}", items.join(","), w.len(), q(&cur), q(&note))
}

/// Wie viele Nodes kündigen diese Datei gerade im DHT an? Antwort 10 Minuten gemerkt.
pub fn holders(sd: &str) -> Result<String, String> {
    static MEM: Mutex<Vec<(String, u64, usize)>> = Mutex::new(Vec::new());
    let sd = sd.trim().to_ascii_lowercase();
    if !crate::streams::is_hash(&sd) {
        return Err("Hash muss 96 Hex-Zeichen haben".into());
    }
    let now = crate::stats::now();
    let hit = MEM.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|x| x.0 == sd && x.1 + 600 > now).map(|x| x.2);
    let n = match hit {
        Some(n) => n,
        None => {
            if !crate::dht::wait_ready(Duration::from_secs(8)) {
                return Err("Das LBRY-Netz ist gerade nicht erreichbar".into());
            }
            let n = crate::dht::count_peers(&sd);
            let mut g = MEM.lock().unwrap_or_else(|e| e.into_inner());
            g.retain(|x| x.0 != sd && x.1 + 600 > now);
            g.push((sd, now, n));
            n
        }
    };
    Ok(format!("{{\"ok\":true,\"n\":{n}}}"))
}

/// Gültige Zeilen "sd \t Größe \t Titel", ohne Doppelte.
fn parse_keep(text: &str) -> Vec<Vec<String>> {
    let mut seen = std::collections::HashSet::new();
    text.lines()
        .filter_map(|l| {
            let mut p = l.splitn(3, '\t');
            let (sd, size, title) = (p.next()?.trim().to_ascii_lowercase(), p.next()?.trim().parse::<u64>().ok()?, clean(p.next().unwrap_or(""), 160));
            (crate::streams::is_hash(&sd) && size > 0 && seen.insert(sd.clone())).then(|| vec![sd, size.to_string(), title])
        })
        .take(1000)
        .collect()
}

fn size(r: &[String]) -> u64 {
    r[1].parse().unwrap_or(0)
}

/// Platz bis kurz vor das Speicher-Limit, damit dafür nie etwas anderes gelöscht wird.
fn free() -> u64 {
    let lim = crate::config::NodeConfig::limit_gb() << 30;
    (lim - lim / 100).saturating_sub(crate::seen::used_by_others())
}

fn complete(sd: &str) -> bool {
    matches!(crate::streams::info(sd), Some(i) if i.complete())
}

/// Was hier gesichert ist, löscht der Node nicht von selbst (pins.rs).
fn protect(v: &[Vec<String>]) {
    crate::pins::protect(v.iter().map(|r| (r[0].as_str(), size(r), r[2].as_str())));
}

/// Dateien sichern: was fehlt, kommt in die Warteschlange.
pub fn keep(text: &str) -> Result<String, String> {
    if crate::settings::viewer() || !crate::settings::node_on() {
        return Err("Im Zuschauer-Modus behält der Node nichts. Schalte ihn zuerst um.".into());
    }
    let (there, new): (Vec<_>, Vec<_>) = parse_keep(text).into_iter().partition(|r| complete(&r[0]));
    if !there.is_empty() {
        protect(&there);
    }
    if new.is_empty() {
        return Ok(json());
    }
    {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut v = rows(QUEUE, 3);
        v.extend(new.into_iter().filter(|r| !v.iter().any(|x| x[0] == r[0])).collect::<Vec<_>>());
        let need = v.iter().fold(0u64, |a, r| a.saturating_add(size(r)));
        if need > free() || !crate::resources::room_for(need) {
            return Err("Dafür reicht der Speicher nicht. Erhöhe das Limit oder lösche etwas.".into());
        }
        write(QUEUE, &v)?;
    }
    run(|r| r.failed = 0);
    work();
    Ok(json())
}

/// Warteschlange leeren. Was gerade lädt, läuft noch zu Ende.
pub fn cancel() -> Result<String, String> {
    {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        write(QUEUE, &[])?;
    }
    Ok(json())
}

pub fn start(port: u16) {
    PORT.store(port, Ordering::Relaxed);
    if !rows(QUEUE, 3).is_empty() {
        work();
    }
}

fn drop_row(sd: &str) {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut v = rows(QUEUE, 3);
    v.retain(|r| r[0] != sd);
    let _ = write(QUEUE, &v);
}

/// Ein Thread, solange etwas ansteht.
fn work() {
    if run(|r| std::mem::replace(&mut r.on, true)) {
        return;
    }
    crate::thr::spawn(|| {
        let mut tries: std::collections::HashMap<String, u32> = Default::default();
        loop {
            // Unter derselben Sperre prüfen und beenden, damit kein neuer Auftrag dazwischen liegen bleibt
            let next = {
                let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
                let v = rows(QUEUE, 3);
                let n = v.iter().min_by_key(|r| tries.get(&r[0]).copied().unwrap_or(0)).cloned();
                if n.is_none() {
                    run(|r| (r.on, r.current, r.note) = (false, String::new(), String::new()));
                }
                n
            };
            let Some(r) = next else { return };
            let wait = |t: &str, s: u64| {
                run(|x| (x.current, x.note) = (String::new(), t.to_string()));
                std::thread::sleep(Duration::from_secs(s));
            };
            if complete(&r[0]) {
                protect(&[r.clone()]);
                drop_row(&r[0]);
                continue;
            }
            if crate::settings::viewer() || !crate::settings::node_on() {
                wait("Wartet, bis der Node eingeschaltet ist", 10);
                continue;
            }
            if size(&r) > free() {
                wait("Wartet auf freien Speicher", 60);
                continue;
            }
            if !crate::stats::job_start(&r[0]) {
                wait(if crate::pause::is(&r[0]) { "Angehalten" } else { "Lädt schon" }, 5);
                continue;
            }
            run(|x| (x.current, x.note) = (r[2].clone(), "Lädt".into()));
            crate::network::download_job(PORT.load(Ordering::Relaxed), r[0].clone());
            if complete(&r[0]) {
                protect(&[r.clone()]);
                drop_row(&r[0]);
                continue;
            }
            let n = tries.entry(r[0].clone()).or_insert(0);
            *n += 1;
            if *n >= TRIES {
                drop_row(&r[0]);
                run(|x| x.failed += 1);
            }
            std::thread::sleep(Duration::from_secs(10));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folgen_und_sichern() {
        let cid = "ab".repeat(20);
        let mut v = Vec::new();
        put(&mut v, &cid, " Mein\tTool ", "@k", "1.0").unwrap();
        put(&mut v, &cid.to_uppercase(), "mein tool", "@k", "1.1").unwrap();
        assert_eq!(v, vec![vec![cid.clone(), "mein tool".into(), "@k".into(), "1.1".into()]]);
        assert!(put(&mut v, "xy", "a", "", "").is_err() && put(&mut v, &cid, " \n", "", "").is_err());
        let (a, b) = ("a".repeat(96), "b".repeat(96));
        let k = parse_keep(&format!("{a}\t10\tEins\tzwei\n{a}\t10\tdoppelt\n{b}\t0\tleer\nmüll\n{b}\t7"));
        assert_eq!(k, vec![vec![a, "10".into(), "Eins zwei".into()], vec![b, "7".into(), String::new()]]);
    }
}
