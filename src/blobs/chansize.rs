//! Kanalgrößen: zählt im Hintergrund, wie viele Videos ein Kanal hat und wie viel Platz sie belegen, und merkt sich das
//! dauerhaft (chansize.tsv). Alle Abos werden automatisch gezählt, andere Kanäle auf Anfrage der Oberfläche.
//! Nach einem Neustart ist die Zahl sofort da. Danach werden nur noch neue Videos nachgezählt (alle 6 Stunden),
//! eine komplette Neuzählung gibt es alle 14 Tage. Der Hub liefert je Abfrage höchstens 10.000 Treffer, darüber
//! wird per Zeit-Cursor weitergezählt. Nur Standardbibliothek.

use crate::hub::WINDOW;
use std::collections::{HashMap, VecDeque};
use std::io::Write;
use std::sync::Mutex;
use std::time::Duration;

const FILE: &str = "chansize.tsv";
const CKFILE: &str = "chansize.part";
const CK_MAX_AGE: u64 = 3 * 86400;
const MAX_RECS: usize = 3000;
const INCR_SECS: u64 = 6 * 3600;
const FULL_SECS: u64 = 14 * 86400;
const RETRY_SECS: u64 = 300;

#[derive(Clone, Default)]
struct Rec {
    cnt: u64,
    bytes: u64,
    local: u64,
    newest: u64,
    full_at: u64,
    upd: u64,
    /// 1 = nicht alle Einträge waren vom Hub abrufbar, Größe und Zahl sind hochgerechnet
    approx: u64,
    /// Anzahl Einträge ohne Größenangabe im Claim (z. B. echte Livestreams)
    zero: u64,
}

/// Zwischenstand einer laufenden Komplettzählung, damit sie nach Neustart oder Fehler weitermacht
#[derive(Clone, Default)]
struct Ck {
    acc: Rec,
    before: u64,
    off: u64,
    expected: u64,
    oldest: u64,
    at: u64,
}

#[derive(Default)]
struct S {
    ck: HashMap<String, Ck>,
    loaded: bool,
    recs: HashMap<String, Rec>,
    part: HashMap<String, Rec>,
    want: VecDeque<String>,
    cur: std::collections::HashSet<String>,
    retry_at: HashMap<String, u64>,
}

static ST: Mutex<Option<S>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut S) -> T) -> T {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.get_or_insert_with(S::default);
    if !s.loaded {
        s.loaded = true;
        load_ck(s);
        if let Ok(t) = std::fs::read_to_string(FILE) {
            for l in t.lines() {
                let f: Vec<&str> = l.split('\t').collect();
                if f.len() >= 7 && is_id(f[0]) {
                    let n = |i: usize| f[i].parse::<u64>().unwrap_or(0);
                    s.recs.insert(f[0].to_string(), Rec { cnt: n(1), bytes: n(2), local: n(3), newest: n(4), full_at: n(5), upd: n(6), approx: if f.len() > 7 { n(7) } else { 0 }, zero: if f.len() > 8 { n(8) } else { 0 } });
                }
            }
        }
    }
    f(s)
}

fn load_ck(s: &mut S) {
    if let Ok(t) = std::fs::read_to_string(CKFILE) {
        for l in t.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() >= 14 && is_id(f[0]) {
                let n = |i: usize| f[i].parse::<u64>().unwrap_or(0);
                let acc = Rec { cnt: n(1), bytes: n(2), local: n(3), newest: n(4), zero: n(5), ..Default::default() };
                s.ck.insert(f[0].to_string(), Ck { acc, before: n(6), off: n(7), expected: n(8), oldest: n(9), at: n(10) });
            }
        }
    }
}

fn save_ck(s: &S) {
    let tmp = format!("{CKFILE}.tmp");
    if let Ok(mut f) = std::fs::File::create(&tmp) {
        for (id, c) in &s.ck {
            let a = &c.acc;
            let _ = writeln!(f, "{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t0\t0\t0", a.cnt, a.bytes, a.local, a.newest, a.zero, c.before, c.off, c.expected, c.oldest, c.at);
        }
        drop(f);
        let _ = std::fs::rename(&tmp, CKFILE);
    }
}

fn is_id(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn now() -> u64 {
    crate::stats::now()
}

fn save(s: &S) {
    let tmp = format!("{FILE}.tmp");
    if let Ok(mut f) = std::fs::File::create(&tmp) {
        for (id, r) in &s.recs {
            let _ = writeln!(f, "{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", r.cnt, r.bytes, r.local, r.newest, r.full_at, r.upd, r.approx, r.zero);
        }
        drop(f);
        let _ = std::fs::rename(&tmp, FILE);
    }
}

/// Merkt einen Kanal zum Zählen vor (z. B. weil er gerade angesehen wird).
pub fn want(id: &str) {
    let id = id.trim().to_ascii_lowercase();
    if !is_id(&id) {
        return;
    }
    with(|s| {
        let fresh = s.recs.get(&id).map(|r| now().saturating_sub(r.upd) < INCR_SECS).unwrap_or(false);
        if !fresh && !s.cur.contains(&id) && !s.want.contains(&id) && s.want.len() < 50 {
            s.want.push_back(id);
            WAKE.notify_one();
        }
    });
}

/// Was von diesen Kanälen jetzt ganz auf dem Node liegt. Beim Zählen steht nur der Stand von damals in `Rec::local`.
/// Kanäle, zu denen die Bibliothek nichts weiß, fehlen in der Antwort.
fn local_now(ids: &[String]) -> HashMap<String, u64> {
    let of = crate::meta_store::of_channels(&ids.iter().map(|x| x.as_str()).collect());
    let mut out: HashMap<String, u64> = of.values().map(|c| (c.clone(), 0)).collect();
    if !of.is_empty() {
        for i in crate::streams::all().iter().filter(|i| i.complete()) {
            if let Some(c) = of.get(&i.sd_hash) {
                *out.entry(c.clone()).or_default() += i.size;
            }
        }
    }
    out
}

fn rec_json(s: &S, id: &str, local: &HashMap<String, u64>) -> String {
    let counting = s.cur.contains(id);
    let ckp = s.ck.get(id).map(|c| &c.acc);
    let part = if counting { s.part.get(id).or(ckp) } else { ckp };
    let pj = match part {
        Some(p) => format!("{{\"cnt\":{},\"bytes\":{}}}", p.cnt, p.bytes),
        None => "null".to_string(),
    };
    match s.recs.get(id) {
        Some(r) => format!(
            "{{\"cnt\":{},\"bytes\":{},\"local\":{},\"upd\":{},\"full_at\":{},\"approx\":{},\"zero\":{},\"counting\":{},\"part\":{}}}",
            r.cnt, r.bytes, local.get(id).copied().unwrap_or(r.local), r.upd, r.full_at, r.approx, r.zero, counting, pj
        ),
        None => format!("{{\"cnt\":0,\"bytes\":0,\"local\":0,\"upd\":0,\"full_at\":0,\"approx\":0,\"zero\":0,\"counting\":{counting},\"part\":{pj}}}"),
    }
}

/// Einträge in diesem Kanal, wenn er schon einmal ganz gezählt ist, und ob die Zahl hochgerechnet ist.
pub fn count(id: &str) -> Option<(u64, bool)> {
    with(|s| s.recs.get(id).filter(|r| r.cnt > 0).map(|r| (r.cnt, r.approx == 1)))
}

/// `ids`: kommagetrennte Kanal-IDs. Mit `want` werden unbekannte oder veraltete Kanäle zum Zählen vorgemerkt.
pub fn json(ids: &str, want_it: bool) -> String {
    let list: Vec<String> = ids.split(',').map(|x| x.trim().to_ascii_lowercase()).filter(|x| is_id(x)).take(250).collect();
    if want_it {
        for id in &list {
            want(id);
        }
    }
    let local = local_now(&list);
    with(|s| {
        let parts: Vec<String> = list.iter().map(|id| format!("\"{id}\":{}", rec_json(s, id, &local))).collect();
        format!("{{\"ok\":true,\"now\":{},\"sizes\":{{{}}}}}", now(), parts.join(","))
    })
}

static WAKE: std::sync::Condvar = std::sync::Condvar::new();

/// Wartet, bis die Oberfläche nach einem Kanal fragt, höchstens so lange.
fn rest(d: Duration) {
    let g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let _ = WAKE.wait_timeout_while(g, d, |s| s.as_ref().is_none_or(|s| s.want.is_empty()));
}

pub fn start() {
    for w in 0..crate::limits::workers() {
    crate::thr::spawn(move || {
        // Bis der Node in Ruhe läuft, zählt er nur, wonach jemand fragt
        let calm = std::time::Instant::now() + Duration::from_secs(45 + 4 * w as u64);
        loop {
            if crate::limits::pressure() {
                std::thread::sleep(Duration::from_secs(60));
                continue;
            }
            let early = calm.saturating_duration_since(std::time::Instant::now());
            match next_job(!early.is_zero()) {
                Some((id, full)) => {
                    let ok = run_job(&id, full);
                    with(|s| {
                        s.cur.remove(&id);
                        s.part.remove(&id);
                        if ok {
                            if s.ck.remove(&id).is_some() {
                                save_ck(s);
                            }
                        } else {
                            s.retry_at.insert(id.clone(), now() + RETRY_SECS);
                        }
                    });
                    std::thread::sleep(Duration::from_secs(3));
                }
                None => rest(if early.is_zero() { Duration::from_secs(30) } else { early }),
            }
        }
    });
    }
}

/// Der nächste Kanal: erst die, nach denen jemand fragt, dann die abonnierten (`asked`: nur die ersten).
fn next_job(asked: bool) -> Option<(String, bool)> {
    let t = now();
    let subs = if asked { Vec::new() } else { crate::subs_run::ids() };
    with(|s| {
        let pick = |s: &mut S, id: &str| -> Option<bool> {
            if s.retry_at.get(id).map(|&u| u > t).unwrap_or(false) {
                return None;
            }
            match s.recs.get(id) {
                None => Some(true),
                Some(r) if t.saturating_sub(r.full_at) > FULL_SECS => Some(true),
                Some(r) if t.saturating_sub(r.upd) > INCR_SECS => Some(false),
                _ => None,
            }
        };
        while let Some(id) = s.want.pop_front() {
            if s.cur.contains(&id) {
                continue;
            }
            if let Some(full) = pick(s, &id) {
                s.cur.insert(id.clone());
                return Some((id, full));
            }
        }
        let todo: Vec<&String> = subs.iter().filter(|x| is_id(x) && !s.cur.contains(*x)).collect();
        for id in todo {
            if let Some(full) = pick(s, id) {
                s.cur.insert(id.clone());
                return Some((id.clone(), full));
            }
        }
        None
    })
}

fn page(id: &str, off: u64, n: usize, before: u64) -> Option<crate::hub::Answer> {
    for k in 0..4u64 {
        if let Ok(a) = crate::hub::passing(|| crate::hub::channel_page(id, off, n, "release_time", before)) {
            return Some(a);
        }
        std::thread::sleep(Duration::from_secs(2 * (k + 1)));
    }
    None
}

fn is_local(sd: &str) -> bool {
    crate::streams::is_hash(sd) && matches!(crate::streams::info(sd), Some(i) if i.complete())
}

fn run_job(id: &str, full: bool) -> bool {
    if !full {
        if let Some(true) = incremental(id) {
            return true;
        }
        // Zu viele neue Videos oder Fehler: komplett zählen
    }
    full_count(id)
}

/// Zählt nur Videos, die neuer sind als das bisher neueste. Gibt Some(true) zurück, wenn das gereicht hat.
fn incremental(id: &str) -> Option<bool> {
    let base = with(|s| s.recs.get(id).cloned())?;
    let (mut add_c, mut add_b, mut add_l, mut add_z, mut newest) = (0u64, 0u64, 0u64, 0u64, base.newest);
    let mut off = 0u64;
    loop {
        let n = (WINDOW - off).min(20) as usize;
        if n == 0 {
            return Some(false);
        }
        let a = page(id, off, n, 0)?;
        if a.items.is_empty() {
            break;
        }
        let mut reached = false;
        for r in &a.items {
            let rt = r.info.release_time as u64;
            if rt > 0 && rt <= base.newest {
                reached = true;
                break;
            }
            add_c += 1;
            add_b += r.info.size as u64;
            if r.info.size == 0 {
                add_z += 1;
            }
            if is_local(&r.info.sd_hash.to_ascii_lowercase()) {
                add_l += r.info.size as u64;
            }
            newest = newest.max(rt);
        }
        if reached {
            break;
        }
        off += a.items.len() as u64;
        if off >= a.total {
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    with(|s| {
        s.recs.insert(
            id.to_string(),
            Rec { cnt: base.cnt + add_c, bytes: base.bytes + add_b, local: base.local + add_l, newest, full_at: base.full_at, upd: now(), approx: base.approx, zero: base.zero + add_z },
        );
        save(s);
    });
    Some(true)
}

fn full_count(id: &str) -> bool {
    let mut acc = Rec::default();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut expected: u64 = 0;
    let mut before = 0u64;
    let mut resume_off = 0u64;
    let mut resume_oldest = 0u64;
    if let Some(c) = with(|s| s.ck.get(id).cloned()) {
        if now().saturating_sub(c.at) < CK_MAX_AGE && c.acc.cnt > 0 {
            acc = c.acc;
            expected = c.expected;
            before = c.before;
            resume_off = c.off;
            resume_oldest = c.oldest;
            with(|s| {
                s.part.insert(id.to_string(), acc.clone());
            });
        }
    }
    let mut pages = 0u32;
    loop {
        let mut off = resume_off;
        let mut oldest = if resume_off > 0 { resume_oldest } else { 0 };
        let mut skip_expected = resume_off > 0;
        resume_off = 0;
        let mut window_full = false;
        loop {
            let n = (WINDOW - off).min(20) as usize;
            if n == 0 {
                window_full = true;
                break;
            }
            let Some(a) = page(id, off, n, before) else {
                with(|s| {
                    if acc.cnt > 0 {
                        s.ck.insert(id.to_string(), Ck { acc: acc.clone(), before, off, expected, oldest, at: now() });
                        save_ck(s);
                    }
                });
                return false;
            };
            if off == 0 {
                expected += a.total.min(WINDOW);
            } else if skip_expected {
                skip_expected = false;
            }
            if a.items.is_empty() {
                window_full = crate::hub::cut_off(a.total, off, true);
                if window_full {
                    expected = (expected + off).saturating_sub(a.total.min(WINDOW));
                }
                break;
            }
            for r in &a.items {
                let rt = r.info.release_time as u64;
                if !seen.insert(r.claim_id.clone()) {
                    continue; // gleiche Eintrag auf zwei Seiten (Hub sortiert bei gleicher Zeit unstetig)
                }
                acc.cnt += 1;
                acc.bytes += r.info.size as u64;
                if r.info.size == 0 {
                    acc.zero += 1;
                }
                if is_local(&r.info.sd_hash.to_ascii_lowercase()) {
                    acc.local += r.info.size as u64;
                }
                acc.newest = acc.newest.max(rt);
                if rt > 0 {
                    oldest = rt;
                }
            }
            off += a.items.len() as u64;
            pages += 1;
            let ckpt = pages % 25 == 0;
            with(|s| {
                s.part.insert(id.to_string(), acc.clone());
                if ckpt {
                    s.ck.insert(id.to_string(), Ck { acc: acc.clone(), before, off, expected, oldest, at: now() });
                    save_ck(s);
                }
            });
            if off >= a.total.min(WINDOW) {
                window_full = crate::hub::cut_off(a.total, off, false);
                break;
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        if window_full && oldest > 0 && (before == 0 || oldest + 1 < before) {
            before = oldest + 1;
            with(|s| {
                s.ck.insert(id.to_string(), Ck { acc: acc.clone(), before, off: 0, expected, oldest: 0, at: now() });
                save_ck(s);
            });
        } else {
            break;
        }
    }
    // Hat der Hub weniger Einträge geliefert, als er selbst meldet, rechnen wir hoch und markieren das.
    if expected > 0 && acc.cnt > 0 && acc.cnt * 100 < expected * 98 {
        acc.bytes = (acc.bytes as u128 * expected as u128 / acc.cnt as u128) as u64;
        acc.cnt = expected;
        acc.approx = 1;
    }
    acc.full_at = now();
    acc.upd = acc.full_at;
    with(|s| {
        if s.recs.len() >= MAX_RECS && !s.recs.contains_key(id) {
            if let Some(k) = s.recs.iter().min_by_key(|(_, r)| r.upd).map(|(k, _)| k.clone()) {
                s.recs.remove(&k);
            }
        }
        s.recs.insert(id.to_string(), acc);
        save(s);
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eine_frage_weckt_den_zaehler() {
        let id = "c0de".repeat(10);
        let t = std::time::Instant::now();
        rest(Duration::from_millis(30));
        assert!(t.elapsed() >= Duration::from_millis(30));
        let h = std::thread::spawn(|| rest(Duration::from_secs(30)));
        std::thread::sleep(Duration::from_millis(50));
        want(&id);
        h.join().unwrap();
        assert!(t.elapsed() < Duration::from_secs(10));
        assert_eq!(next_job(true), Some((id.clone(), true)));
        with(|s| s.cur.remove(&id));
    }
}
