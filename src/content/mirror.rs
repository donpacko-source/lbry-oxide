//! GitHub-Projekte im Blick behalten. Der Node sieht zweimal am Tag nach, ob es ein neues Release oder neuen Quellcode gibt, und
//! merkt sich den Stand in `mirrors.tsv`. Veröffentlicht wird hier nichts, das macht der Nutzer in der Oberfläche.

use crate::stats::json_str as q;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

const FILE: &str = "mirrors.tsv";
const MAX: usize = 50;
const EVERY: u64 = 12 * 3600;
static LOCK: Mutex<()> = Mutex::new(());
static ON: AtomicBool = AtomicBool::new(false);
static LOOP: AtomicBool = AtomicBool::new(false);

/// repo, letztes Release, letzter Stand, geprüft um, Fehler
#[derive(Clone, Default, Debug, PartialEq)]
struct Row {
    repo: String,
    tag: String,
    commit: String,
    checked: u64,
    err: String,
}

fn parse(t: &str) -> Vec<Row> {
    t.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split('\t').collect();
            (p.len() == 5 && !p[0].is_empty()).then(|| Row { repo: p[0].into(), tag: p[1].into(), commit: p[2].into(), checked: p[3].parse().unwrap_or(0), err: p[4].into() })
        })
        .collect()
}

fn text(v: &[Row]) -> String {
    let c = |s: &str| s.replace(['\t', '\n', '\r'], " ");
    v.iter().map(|r| format!("{}\t{}\t{}\t{}\t{}\n", c(&r.repo), c(&r.tag), c(&r.commit), r.checked, c(&r.err))).collect()
}

fn load() -> Vec<Row> {
    parse(&std::fs::read(FILE).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default())
}

fn edit(f: impl FnOnce(&mut Vec<Row>) -> Result<(), String>) -> Result<(), String> {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut v = load();
    f(&mut v)?;
    let tmp = format!("{FILE}.tmp");
    std::fs::write(&tmp, text(&v)).and_then(|_| std::fs::rename(&tmp, FILE)).map_err(|e| format!("Schreiben: {e}"))
}

pub fn json() -> String {
    let items: Vec<String> = load().iter().map(|r| format!("{{\"repo\":{},\"tag\":{},\"commit\":{},\"checked\":{},\"err\":{}}}", q(&r.repo), q(&r.tag), q(&r.commit), r.checked, q(&r.err))).collect();
    format!("{{\"ok\":true,\"on\":{},\"items\":[{}]}}", ON.load(Ordering::Relaxed), items.join(","))
}

fn look(repo: &str, old: &Row) -> Row {
    let mut r = Row { repo: repo.into(), checked: crate::stats::now(), ..old.clone() };
    r.err.clear();
    match crate::gitrepo::remote_head(repo).and_then(|c| crate::relbatch::latest(repo).map(|t| (c, t))) {
        Ok((c, t)) => (r.commit, r.tag) = (c, t),
        Err(e) => r.err = e,
    }
    r
}

pub fn add(repo: &str) -> Result<String, String> {
    let (o, n) = crate::relbatch::repo_of(repo).ok_or("Gib das Projekt als name/projekt ein, zum Beispiel lbryio/lbcd")?;
    let name = format!("{o}/{n}");
    let v = load();
    if v.iter().any(|r| r.repo.eq_ignore_ascii_case(&name)) {
        return Err("Dieses Projekt steht schon in der Liste".into());
    }
    if v.len() >= MAX {
        return Err("Mehr als 50 Projekte gehen nicht".into());
    }
    let r = look(&name, &Row::default());
    if !r.err.is_empty() {
        return Err(r.err);
    }
    edit(|v| {
        v.push(r);
        Ok(())
    })?;
    start();
    Ok(json())
}

pub fn del(repo: &str) -> Result<String, String> {
    edit(|v| {
        v.retain(|r| r.repo != repo);
        Ok(())
    })?;
    Ok(json())
}

/// Alle Einträge ansehen, deren letzte Prüfung älter als `age` Sekunden ist.
fn round(age: u64) {
    if ON.swap(true, Ordering::Relaxed) {
        return;
    }
    let now = crate::stats::now();
    for old in load().into_iter().filter(|r| r.checked + age <= now) {
        let new = look(&old.repo, &old);
        let _ = edit(|v| {
            if let Some(r) = v.iter_mut().find(|r| r.repo == new.repo) {
                *r = new.clone();
            }
            Ok(())
        });
        std::thread::sleep(Duration::from_secs(2));
    }
    ON.store(false, Ordering::Relaxed);
}

pub fn check() -> String {
    if !ON.load(Ordering::Relaxed) {
        crate::thr::spawn(|| round(0));
        std::thread::sleep(Duration::from_millis(100));
    }
    json()
}

/// Läuft nur, solange etwas in der Liste steht.
pub fn start() {
    if load().is_empty() || LOOP.swap(true, Ordering::Relaxed) {
        return;
    }
    crate::thr::spawn(|| {
        loop {
            std::thread::sleep(Duration::from_secs(900));
            if load().is_empty() {
                break;
            }
            if crate::settings::node_on() && !crate::anon::on() {
                round(EVERY);
            }
        }
        LOOP.store(false, Ordering::Relaxed);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liste_hin_und_zurueck() {
        let r = Row { repo: "a/b".into(), tag: "v1".into(), commit: "ab".into(), checked: 7, err: "x\ty".into() };
        let v = parse(&(text(&[r.clone()]) + "müll\n\t\t\t\t\n"));
        assert_eq!(v, vec![Row { err: "x y".into(), ..r }]);
    }
}
