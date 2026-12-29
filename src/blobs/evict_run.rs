//! Schafft bei vollem Speicher Platz. Zuerst geht, was nur angesehen wurde (seen.rs). Reicht das nicht, die ältesten kompletten Videos, aber
//! nur, wenn die Einstellung `evict_oldest` an ist. Geschützt ist, was gerade geladen wird, und was `pins::guarded` nennt.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::UNIX_EPOCH;

pub fn enabled() -> bool {
    crate::settings::get("evict_oldest").as_deref() == Some("1")
}

/// Macht Platz für `extra` Bytes. `true`, wenn etwas gelöscht wurde. Läuft nie doppelt gleichzeitig.
pub fn make_room(limit_bytes: u64, extra: u64) -> bool {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::SeqCst) {
        return false;
    }
    let freed = run(limit_bytes, extra);
    crate::network::Network::used_invalidate();
    BUSY.store(false, Ordering::SeqCst);
    freed
}

fn file_time(path: &std::path::Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn run(limit_bytes: u64, extra: u64) -> bool {
    use crate::evict::{pick, Cand};
    crate::network::Network::used_invalidate();
    let used = crate::network::Network::used_bytes();
    let over = used.saturating_add(extra).saturating_sub(limit_bytes);
    let short = crate::resources::short_by(extra);
    if over == 0 && short == 0 {
        return false;
    }
    // Etwas Luft schaffen, damit nicht bei jedem Blob neu gelöscht wird.
    let margin = (limit_bytes / 50).min(512 * 1024 * 1024);
    let need = over.max(short).saturating_add(margin);
    let running = crate::stats::running_hashes();
    let safe = crate::pins::guarded();
    let seen = crate::seen::all();
    let now = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (mut watched, mut rest) = (Vec::new(), Vec::new());
    for i in crate::streams::all().iter().filter(|i| i.have > 0 && !running.contains(&i.sd_hash) && !safe.contains(&i.sd_hash)) {
        match seen.get(&i.sd_hash) {
            Some(t) if now.saturating_sub(*t) >= crate::seen::IDLE => {
                watched.push(Cand { age_key: *t, bytes: i.size / i.total.max(1) as u64 * i.have as u64, sd: i.sd_hash.clone() });
            }
            Some(_) => {}
            None if i.complete() => {
                let rt = crate::meta_store::release_time(&i.sd_hash);
                let age_key = if rt > 0 { rt } else { file_time(&crate::shelf::path(&i.sd_hash)) };
                rest.push(Cand { sd: i.sd_hash.clone(), age_key, bytes: i.size });
            }
            None => {}
        }
    }
    let mut pick_now = pick(watched.clone(), need);
    if pick_now.is_empty() {
        pick_now = pick(watched.clone(), over.max(short));
    }
    if pick_now.is_empty() && enabled() && over > 0 {
        // Alles Angesehene und dazu so viele der ältesten Videos, wie noch fehlt
        let have: u64 = watched.iter().map(|c| c.bytes).sum();
        let more = pick(rest, need - have.min(need));
        if !more.is_empty() {
            pick_now = watched.into_iter().map(|c| c.sd).chain(more).collect();
        }
    }
    if pick_now.is_empty() {
        return false;
    }
    let mut freed = 0u64;
    for sd in pick_now {
        match crate::streams::delete_as(&sd, "limit") {
            Ok((n, b)) => {
                freed += b;
                println!("evict: Stream {sd} gelöscht ({n} Blobs, {b} Bytes)");
            }
            Err(e) => eprintln!("evict: {sd}: {e}"),
        }
        if freed >= need {
            break;
        }
    }
    freed > 0
}
