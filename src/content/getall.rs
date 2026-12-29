//! „Alle Videos eines Kanals laden“: ein Hintergrundauftrag auf dem Node. Er blättert den Kanal per Zeit-Cursor
//! durch (auch jenseits der 10.000-Treffer-Grenze des Hubs) und lädt ein Video nach dem anderen.
//! Läuft weiter, wenn die Oberfläche geschlossen wird. Es läuft höchstens ein Auftrag zugleich.

use crate::hub::WINDOW;
use std::sync::Mutex;

const MAX_FAIL_IN_ROW: usize = 15;

#[derive(Default, Clone)]
struct State {
    running: bool,
    stop: bool,
    id: String,
    name: String,
    seen: u64,
    done: u64,
    skipped: u64,
    failed: u64,
    current: String,
    note: String,
}

static ST: Mutex<Option<State>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(State::default))
}

fn jstr(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => o.push(' '),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

pub fn status_json() -> String {
    let s = with(|s| s.clone());
    format!(
        "{{\"ok\":true,\"running\":{},\"id\":{},\"name\":{},\"seen\":{},\"done\":{},\"skipped\":{},\"failed\":{},\"current\":{},\"note\":{}}}",
        s.running,
        jstr(&s.id),
        jstr(&s.name),
        s.seen,
        s.done,
        s.skipped,
        s.failed,
        jstr(&s.current),
        jstr(&s.note)
    )
}

pub fn stop() {
    with(|s| {
        if s.running {
            s.stop = true;
            s.note = "wird beendet nach dem aktuellen Video".into();
        }
    });
}

pub fn start(id: &str, name: &str, tcp_port: u16) -> Result<(), String> {
    let id = id.trim().to_ascii_lowercase();
    if id.len() != 40 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Kanal-ID muss 40 Hex-Zeichen haben".into());
    }
    let ok = with(|s| {
        if s.running {
            return false;
        }
        *s = State { running: true, id: id.clone(), name: name.chars().take(80).collect(), ..State::default() };
        true
    });
    if !ok {
        return Err("Es läuft schon ein Auftrag „Alle laden“".into());
    }
    crate::thr::spawn(move || {
        run(&id, tcp_port);
        with(|s| {
            s.running = false;
            s.stop = false;
            s.current.clear();
        });
    });
    Ok(())
}

fn stopped() -> bool {
    with(|s| s.stop)
}

fn run(id: &str, tcp_port: u16) {
    let mut before: u64 = 0;
    let mut fails_in_row = 0usize;
    loop {
        let mut off: u64 = 0;
        let mut oldest: u64 = 0;
        let mut window_full = false;
        loop {
            if stopped() {
                with(|s| s.note = "angehalten".into());
                return;
            }
            let n = (WINDOW - off).min(20) as usize;
            if n == 0 {
                window_full = true;
                break;
            }
            let mut page = None;
            for k in 0..4u64 {
                match crate::hub::passing(|| crate::hub::channel_page_t(id, off, n, "release_time", before, "video")) {
                    Ok(a) => {
                        page = Some(a);
                        break;
                    }
                    Err(e) => {
                        with(|s| s.note = format!("Hub antwortet nicht: {e}"));
                        std::thread::sleep(std::time::Duration::from_secs(3 * (k + 1)));
                        if stopped() {
                            return;
                        }
                    }
                }
            }
            let Some(a) = page else {
                with(|s| s.note = "Hub antwortet nicht, Auftrag abgebrochen (später nochmal starten)".into());
                return;
            };
            with(|s| s.note.clear());
            if a.items.is_empty() {
                window_full = crate::hub::cut_off(a.total, off, true);
                break;
            }
            for r in &a.items {
                if stopped() {
                    with(|s| s.note = "angehalten".into());
                    return;
                }
                if r.info.release_time > 0 {
                    oldest = r.info.release_time as u64;
                }
                with(|s| s.seen += 1);
                let sd = r.info.sd_hash.to_ascii_lowercase();
                if !crate::streams::is_hash(&sd) || !r.info.media_type.starts_with("video/") || (r.info.fee.is_some() && !crate::pay::bought(&r.claim_id)) {
                    with(|s| s.skipped += 1);
                    continue;
                }
                crate::seen::forget(&sd); // ab jetzt soll es bleiben
                if matches!(crate::streams::info(&sd), Some(i) if i.complete()) {
                    with(|s| s.skipped += 1);
                    continue;
                }
                if !crate::stats::job_start(&sd) {
                    // läuft schon (vom Nutzer gestartet): überspringen
                    with(|s| s.skipped += 1);
                    continue;
                }
                with(|s| s.current = r.info.title.chars().take(100).collect());
                crate::network::download_job(tcp_port, sd.clone());
                if matches!(crate::streams::info(&sd), Some(i) if i.complete()) {
                    fails_in_row = 0;
                    with(|s| s.done += 1);
                } else if crate::pause::is(&sd) {
                    with(|s| s.skipped += 1);
                } else {
                    fails_in_row += 1;
                    with(|s| s.failed += 1);
                    if fails_in_row >= MAX_FAIL_IN_ROW {
                        with(|s| s.note = format!("{MAX_FAIL_IN_ROW} Videos nacheinander fehlgeschlagen (Speicher voll oder keine Peers?), Auftrag beendet"));
                        return;
                    }
                }
            }
            off += a.items.len() as u64;
            if off >= a.total.min(WINDOW) {
                window_full = crate::hub::cut_off(a.total, off, false);
                break;
            }
        }
        if window_full && oldest > 0 && (before == 0 || oldest + 1 < before) {
            before = oldest + 1;
        } else {
            break;
        }
    }
    with(|s| s.note = "fertig".into());
}
