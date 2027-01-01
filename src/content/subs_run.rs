//! Abos im laufenden Node: fragt regelmäßig den Hub nach neuen Videos der abonnierten Kanäle
//! und lädt sie, mehrere zugleich. Dateien im Arbeitsordner: subscriptions.txt, sub_seen.txt,
//! noannounce.txt (SD-Hashes, die zwar geladen, aber nicht im DHT angekündigt werden).

use crate::subs::{self, Sub};
use crate::{hub, network, stats};
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

const SUBS: &str = "subscriptions.txt";
const SEEN: &str = "sub_seen.txt";
const NOANN: &str = "noannounce.txt";
const MAX_SUBS: usize = 200;
const PAGE: usize = 12;
const MAX_DL_PER_CHECK: usize = 10;

struct State {
    subs: Vec<Sub>,
    seen: HashSet<String>,
    busy: bool,
    status: String,
    fails: std::collections::HashMap<String, u32>,
}

static ST: OnceLock<Mutex<State>> = OnceLock::new();
static PORT: OnceLock<u16> = OnceLock::new();

fn st() -> std::sync::MutexGuard<'static, State> {
    let m = ST.get_or_init(|| {
        let subs = std::fs::read_to_string(SUBS).map(|t| subs::parse(&t)).unwrap_or_default();
        let seen = std::fs::read_to_string(SEEN)
            .map(|t| t.lines().map(|l| l.trim().to_string()).filter(|l| subs::is_hex40(l)).collect())
            .unwrap_or_default();
        Mutex::new(State { subs, seen, busy: false, status: String::new(), fails: Default::default() })
    });
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn save_subs(s: &State) {
    let _ = std::fs::write(SUBS, subs::serialize(&s.subs));
}

fn append_seen(ids: &[String]) {
    use std::io::Write;
    if ids.is_empty() {
        return;
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(SEEN) {
        for i in ids {
            let _ = writeln!(f, "{i}");
        }
    }
}

/// SD-Hashes, die nicht angekündigt werden sollen.
pub fn no_announce() -> HashSet<String> {
    std::fs::read_to_string(NOANN)
        .map(|t| t.lines().map(|l| l.trim().to_ascii_lowercase()).filter(|l| subs::is_hex96(l)).collect())
        .unwrap_or_default()
}

/// Alles, was der Node niemandem anbietet: das und was nur angesehen wurde, solange der Nutzer es nicht weitergibt.
pub fn not_offered() -> HashSet<String> {
    let mut v = no_announce();
    v.extend(crate::seen::hidden());
    v
}

/// Einzelnen Stream zum Anbieten freigeben (`on`) oder vom Ankündigen ausnehmen. `false`, wenn der Hash ungültig ist.
pub fn set_offer(sd: &str, on: bool) -> bool {
    let sd = sd.trim().to_ascii_lowercase();
    if !subs::is_hex96(&sd) {
        return false;
    }
    let mut set = no_announce();
    let changed = if on { set.remove(&sd) } else { set.insert(sd) };
    if changed {
        let mut v: Vec<String> = set.into_iter().collect();
        v.sort();
        let mut t = v.join("\n");
        if !t.is_empty() {
            t.push('\n');
        }
        let _ = std::fs::write(NOANN, t);
    }
    true
}

fn mark_no_announce(sd: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(NOANN) {
        let _ = writeln!(f, "{sd}");
    }
}

pub fn start(tcp_port: u16) {
    let _ = PORT.set(tcp_port);
    let minutes: u64 = std::env::var("LBRY_SUB_MINUTES").ok().and_then(|v| v.parse().ok()).unwrap_or(15).clamp(1, 1440);
    crate::thr::spawn(move || {
        std::thread::sleep(Duration::from_secs(60));
        loop {
            let _ = check_all();
            std::thread::sleep(Duration::from_secs(minutes * 60));
        }
    });
}

/// Neueste Videos eines Kanals nach zwei Sortierungen vereint (Veröffentlichungsdatum und Zeitpunkt
/// des Claims in der Kette), damit ein abweichendes `release_time` kein neues Video versteckt.
fn latest(id: &str) -> Result<hub::Answer, String> {
    let mut a = hub::channel(id, 0, PAGE)?;
    if let Ok(b) = hub::channel_by(id, 0, PAGE, "creation_height") {
        for r in b.items {
            if !a.items.iter().any(|x| x.claim_id == r.claim_id) {
                a.items.push(r);
            }
        }
    }
    Ok(a)
}

/// Fügt ein Abo hinzu. Das bisher Vorhandene gilt als gesehen, außer den `backfill` neuesten Videos.
pub fn add(id: &str, name: &str, auto: bool, announce: bool, backfill: usize) -> Result<(), String> {
    let id = id.trim().to_ascii_lowercase();
    if !subs::is_hex40(&id) {
        return Err("Kanal-ID muss 40 Hex-Zeichen haben".into());
    }
    if st().subs.iter().any(|s| s.id == id) {
        return Err("schon abonniert".into());
    }
    if st().subs.len() >= MAX_SUBS {
        return Err("zu viele Abos".into());
    }
    let first = latest(&id)?;
    let ids: Vec<String> = first.items.iter().map(|r| r.claim_id.clone()).collect();
    let base = subs::baseline(&ids, backfill.min(PAGE));
    let mut s = st();
    for b in &base {
        s.seen.insert(b.clone());
    }
    append_seen(&base);
    s.subs.push(Sub { id, name: subs::clean_name(name), auto, announce, last_check: stats::now(), last_new: 0 });
    save_subs(&s);
    drop(s);
    if backfill > 0 && auto {
        crate::thr::spawn(|| {
            let _ = check_all();
        });
    }
    Ok(())
}

pub fn remove(id: &str) {
    let mut s = st();
    s.subs.retain(|x| x.id != id.to_ascii_lowercase());
    save_subs(&s);
}

pub fn set_flags(id: &str, auto: Option<bool>, announce: Option<bool>) {
    let mut s = st();
    let id = id.to_ascii_lowercase();
    if let Some(x) = s.subs.iter_mut().find(|x| x.id == id) {
        if let Some(a) = auto {
            x.auto = a;
        }
        if let Some(a) = announce {
            x.announce = a;
        }
    }
    save_subs(&s);
}

/// Abos prüfen, wenn das letzte Mal schon länger her ist als sonst zwischen zwei Prüfungen.
pub fn catch_up() {
    let now = stats::now();
    let late = {
        let s = st();
        !s.busy && s.subs.iter().any(|x| now.saturating_sub(x.last_check) > 15 * 60)
    };
    if late {
        let _ = check_all();
    }
}

pub fn check_now() {
    crate::thr::spawn(|| {
        let _ = check_all();
    });
}

fn check_all() -> Result<(), String> {
    {
        let mut s = st();
        if s.busy {
            return Ok(());
        }
        s.busy = true;
        s.status = "prüfe Abos".into();
    }
    let ids: Vec<(String, String, bool, bool)> =
        st().subs.iter().map(|x| (x.id.clone(), x.name.clone(), x.auto, x.announce)).collect();
    let port = PORT.get().copied().unwrap_or(4444);
    let mut downloaded = 0usize;
    let slots = crate::getall::Slots::default();
    for (id, name, auto, announce) in ids {
        let mut new_count = 0u32;
        let mut ok = false;
        let res = latest(&id);
        if let Err(e) = &res {
            println!("abo: {name}: Hub-Fehler: {e}");
        }
        if let Ok(ans) = res {
            ok = true;
            let newest: Vec<String> = ans.items.iter().map(|r| r.claim_id.clone()).collect();
            let fresh = {
                let s = st();
                subs::new_claims(&s.seen, &newest)
            };
            new_count = fresh.len() as u32;
            println!("abo: {name}: {} Videos gelesen (gesamt {}), {} neu", ans.items.len(), ans.total, new_count);
            crate::notes::videos(&id, &name, &ans.items.iter().filter(|r| fresh.contains(&r.claim_id)).collect::<Vec<_>>());
            for cid in &fresh {
                let Some(r) = ans.items.iter().find(|r| &r.claim_id == cid) else { continue };
                let sd = r.info.sd_hash.to_ascii_lowercase();
                if auto {
                    crate::seen::forget(&sd); // schon angesehen: ab jetzt soll es bleiben
                }
                if auto && r.info.fee.is_none() && !crate::settings::viewer() && subs::is_hex96(&sd) && !network::Network::have(&sd) {
                    if downloaded >= MAX_DL_PER_CHECK || crate::droid::hold() {
                        continue; // bleibt ungesehen, nächste Runde
                    }
                    downloaded += 1;
                    if !announce {
                        mark_no_announce(&sd);
                    }
                    println!("abo: lade {} von {name}", &sd[..12]);
                    let (cid, name) = (cid.clone(), name.clone());
                    slots.run(move || {
                        st().status = format!("lade neues Video von {name}");
                        if stats::job_start(&sd) {
                            network::download_job(port, sd.clone());
                        }
                        let done = crate::streams::info(&sd).map(|i| i.complete()).unwrap_or(false);
                        if !done && !crate::pause::is(&sd) {
                            // nicht als gesehen markieren: nächste Runde versucht es erneut (höchstens 6 Mal)
                            let mut s = st();
                            let n = s.fails.entry(cid.clone()).or_insert(0);
                            *n += 1;
                            println!("abo: {} unvollständig, Versuch {}", &sd[..12], *n);
                            if *n < 6 {
                                return;
                            }
                        }
                        st().seen.insert(cid.clone());
                        append_seen(std::slice::from_ref(&cid));
                    });
                    continue;
                }
                let mut s = st();
                s.seen.insert(cid.clone());
                drop(s);
                append_seen(std::slice::from_ref(cid));
            }
        }
        let mut s = st();
        if let Some(x) = s.subs.iter_mut().find(|x| x.id == id) {
            if ok {
                x.last_check = stats::now();
                x.last_new = new_count;
            }
        }
        save_subs(&s);
    }
    drop(slots); // wartet, bis alle fertig sind
    let mut s = st();
    s.busy = false;
    s.status = String::new();
    Ok(())
}

/// Kanal-IDs aller Abos (für den Größenzähler).
pub fn ids() -> Vec<String> {
    st().subs.iter().map(|x| x.id.clone()).collect()
}

pub fn json() -> String {
    let s = st();
    let items: Vec<String> = s
        .subs
        .iter()
        .map(|x| {
            format!(
                "{{\"id\":{},\"name\":{},\"auto\":{},\"announce\":{},\"last_check\":{},\"last_new\":{}}}",
                stats::json_str(&x.id),
                stats::json_str(&x.name),
                x.auto,
                x.announce,
                x.last_check,
                x.last_new
            )
        })
        .collect();
    format!(
        "{{\"ok\":true,\"busy\":{},\"status\":{},\"now\":{},\"subs\":[{}]}}",
        s.busy,
        stats::json_str(&s.status),
        stats::now(),
        items.join(",")
    )
}
