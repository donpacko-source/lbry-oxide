//! „Alle Videos eines Kanals laden“: ein Hintergrundauftrag auf dem Node. Er blättert den Kanal per Zeit-Cursor
//! durch (auch jenseits der 10.000-Treffer-Grenze des Hubs) und lädt mehrere Videos zugleich.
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
    fails_in_row: usize,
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
            s.note = "wird beendet, sobald die angefangenen Videos fertig sind".into();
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

/// Lädt ein Video und zählt das Ergebnis.
fn one(sd: &str, tcp_port: u16) {
    crate::network::download_job(tcp_port, sd.to_string());
    let done = matches!(crate::streams::info(sd), Some(i) if i.complete());
    with(|s| {
        if done {
            s.fails_in_row = 0;
            s.done += 1;
        } else if crate::pause::is(sd) {
            s.skipped += 1;
        } else {
            s.fails_in_row += 1;
            s.failed += 1;
        }
    });
}

/// Mehrere Downloads zugleich: Einer allein wartet die meiste Zeit auf die Antworten der Server.
#[derive(Default)]
pub struct Slots(std::sync::Arc<(Mutex<usize>, std::sync::Condvar)>);

impl Slots {
    fn wait(&self, below: usize) -> std::sync::MutexGuard<'_, usize> {
        let g = self.0 .0.lock().unwrap_or_else(|e| e.into_inner());
        self.0 .1.wait_while(g, |n| *n >= below).unwrap_or_else(|e| e.into_inner())
    }

    /// Wartet, bis ein Platz frei ist.
    pub fn ready(&self) {
        drop(self.wait(Self::most()));
    }

    fn most() -> usize {
        if crate::limits::phone() { 2 } else { 3 }
    }

    /// Startet `f`, sobald ein Platz frei ist.
    pub fn run(&self, f: impl FnOnce() + Send + 'static) {
        struct Leave(std::sync::Arc<(Mutex<usize>, std::sync::Condvar)>);
        impl Drop for Leave {
            fn drop(&mut self) {
                *self.0 .0.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
                self.0 .1.notify_all();
            }
        }
        *self.wait(Self::most()) += 1;
        let leave = Leave(self.0.clone());
        crate::thr::spawn(move || {
            let _leave = leave;
            f()
        });
    }
}

/// Wartet, bis alles fertig ist.
impl Drop for Slots {
    fn drop(&mut self) {
        drop(self.wait(1));
    }
}

fn run(id: &str, tcp_port: u16) {
    let mut before: u64 = 0;
    let slots = Slots::default(); // wartet am Ende, auch beim Abbruch, bis die angefangenen fertig sind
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
                slots.ready();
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
                slots.run(move || one(&sd, tcp_port));
                if with(|s| s.fails_in_row) >= MAX_FAIL_IN_ROW {
                    with(|s| s.note = format!("{MAX_FAIL_IN_ROW} Videos nacheinander fehlgeschlagen (Speicher voll oder keine Peers?), Auftrag beendet"));
                    return;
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::sync::Arc;

    #[test]
    fn hoechstens_drei_zugleich_und_am_ende_ist_alles_fertig() {
        let (now, top, done) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        {
            let s = Slots::default();
            for i in 0..8 {
                let (now, top, done) = (now.clone(), top.clone(), done.clone());
                s.run(move || {
                    top.fetch_max(now.fetch_add(1, SeqCst) + 1, SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(30));
                    now.fetch_sub(1, SeqCst);
                    done.fetch_add(1, SeqCst);
                    if i == 2 {
                        panic!("auch ein Absturz gibt den Platz frei");
                    }
                });
            }
        }
        assert_eq!((top.load(SeqCst), done.load(SeqCst)), (3, 8));
    }
}
