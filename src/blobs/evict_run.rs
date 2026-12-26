//! Löscht bei vollem Speicher die ältesten kompletten Videos (nur wenn die Einstellung `evict_oldest` an ist).
//! Geschützt sind unvollständige Videos, alle, die gerade geladen werden, und was `pins::guarded` nennt.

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
    crate::network::Network::used_invalidate();
    let used = crate::network::Network::used_bytes();
    let over = used.saturating_add(extra).saturating_sub(limit_bytes);
    if over == 0 {
        return false;
    }
    // Etwas Luft schaffen, damit nicht bei jedem Blob neu gelöscht wird.
    let margin = (limit_bytes / 50).min(512 * 1024 * 1024);
    let need = over.saturating_add(margin);
    let running = crate::stats::running_hashes();
    let safe = crate::pins::guarded();
    let cands: Vec<crate::evict::Cand> = crate::streams::all()
        .into_iter()
        .filter(|i| i.complete() && !running.contains(&i.sd_hash) && !safe.contains(&i.sd_hash))
        .map(|i| {
            let rt = crate::meta_store::release_time(&i.sd_hash);
            let age_key = if rt > 0 { rt } else { file_time(&crate::shelf::path(&i.sd_hash)) };
            crate::evict::Cand { sd: i.sd_hash.clone(), age_key, bytes: i.size }
        })
        .collect();
    let pick = crate::evict::pick(cands, need);
    if pick.is_empty() {
        return false;
    }
    let mut freed = 0u64;
    for sd in pick {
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
