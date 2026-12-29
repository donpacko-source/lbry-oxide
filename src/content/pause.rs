//! Angehaltene Downloads: Was schon da ist, bleibt liegen, und es geht erst weiter, wenn der Nutzer fortsetzt. Auch nach einem Neustart.
//!
//! Wer von selbst lädt (Abos, Sichern, ganze Kanäle), fragt vorher `stats::job_start`, und das sagt für Angehaltenes Nein. Weiter geht es
//! mit `/api/get/<Hash>` an derselben Stelle.
//!
//! `paused.tsv`: eine Zeile je Video, SD-Hash, seit wann, Stücke da, Stücke gesamt.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;

const FILE: &str = "paused.tsv";
/// So steht es bei den Aufträgen in `/api/status`
const STATE: &str = "angehalten";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Held {
    at: u64,
    have: usize,
    total: usize,
}

type Map = BTreeMap<String, Held>;
static HELD: Mutex<Option<Map>> = Mutex::new(None);

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn parse(t: &str) -> Map {
    t.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let [sd, at, have, total] = f[..] else { return None };
            crate::streams::is_hash(sd).then_some(())?;
            Some((sd.to_string(), Held { at: at.parse().ok()?, have: have.parse().ok()?, total: total.parse().ok()? }))
        })
        .collect()
}

fn render(m: &Map) -> String {
    m.iter().map(|(sd, h)| format!("{sd}\t{}\t{}\t{}\n", h.at, h.have, h.total)).collect()
}

fn with<R>(f: impl FnOnce(&mut Map) -> R) -> R {
    let mut g = HELD.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(|| if cfg!(test) { Map::new() } else { parse(&std::fs::read_to_string(FILE).unwrap_or_default()) }))
}

/// Ändert die Liste und schreibt sie nur, wenn sich etwas getan hat.
fn change(f: impl FnOnce(&mut Map) -> bool) {
    with(|m| {
        if f(m) && !cfg!(test) {
            let tmp = format!("{FILE}.tmp");
            if let Err(e) = std::fs::write(&tmp, render(m)).and_then(|_| std::fs::rename(&tmp, FILE)) {
                log::warn!("{FILE}: {e}");
            }
        }
    });
}

pub fn is(sd: &str) -> bool {
    with(|m| m.contains_key(sd))
}

/// Hält einen Download an. Das Stück, das gerade unterwegs ist, kommt noch an.
pub fn pause(sd: &str) -> Result<(), String> {
    if !crate::streams::is_hash(sd) {
        return Err("Hash muss 96 Hex-Zeichen haben".into());
    }
    let i = crate::streams::info(sd);
    if i.as_ref().is_some_and(|i| i.complete()) {
        return Err("Schon vollständig geladen".into());
    }
    if i.is_none() && !crate::stats::running_hashes().iter().any(|h| h == sd) {
        return Err("Das lädt gerade nicht".into());
    }
    let (have, total) = i.map_or((0, 0), |i| (i.have, i.total));
    change(|m| m.insert(sd.to_string(), Held { at: now(), have, total }).is_none());
    crate::network::cancel_stream(sd, false);
    crate::stats::job_drop(sd);
    if !cfg!(test) {
        let sd = sd.to_string();
        crate::thr::spawn(move || {
            std::thread::sleep(Duration::from_secs(4));
            if let Some(i) = crate::streams::info(&sd) {
                change(|m| {
                    let Some(h) = m.get_mut(&sd) else { return false };
                    let new = Held { have: i.have, total: i.total, ..*h };
                    std::mem::replace(h, new) != new
                });
            }
        });
    }
    Ok(())
}

/// Es geht weiter, oder das Video ist gelöscht.
pub fn forget(sd: &str) {
    change(|m| m.remove(sd).is_some());
}

/// Angehaltene als Aufträge für `/api/status`, die jüngsten zuerst.
pub fn jobs() -> Vec<String> {
    let t = now();
    with(|m| {
        let mut l: Vec<_> = m.iter().collect();
        l.sort_by_key(|x| std::cmp::Reverse(x.1.at));
        l.iter().map(|(sd, h)| format!("{{\"hash\":\"{sd}\",\"state\":\"{STATE}\",\"running\":false,\"have\":{},\"total\":{},\"ago\":{}}}", h.have, h.total, t.saturating_sub(h.at))).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datei_hin_und_zurueck() {
        let (a, b) = ("ab".repeat(48), "cd".repeat(48));
        let m: Map = [(a.clone(), Held { at: 5, have: 3, total: 9 }), (b.clone(), Held { at: 7, have: 0, total: 0 })].into();
        assert_eq!(parse(&render(&m)), m);
        assert_eq!(parse(&format!("{a}\t5\t3\nkurz\t1\t2\t3\n{b}\tx\t1\t2\n\n")), Map::new());
    }

    /// Angehaltenes lädt niemand von selbst weiter, erst nach `forget`.
    #[test]
    fn angehalten_heisst_angehalten() {
        let sd = "5a".repeat(48);
        assert_eq!(pause(&sd).unwrap_err(), "Das lädt gerade nicht");
        assert!(pause("kurz").is_err() && crate::stats::job_start(&sd));
        crate::stats::job_part(&sd, 2, 8);
        pause(&sd).unwrap();
        assert!(is(&sd) && !crate::stats::running_hashes().contains(&sd) && !crate::stats::job_start(&sd));
        let all = crate::stats::snapshot_fields();
        assert!(all.contains(&format!("{{\"hash\":\"{sd}\",\"state\":\"angehalten\",\"running\":false")), "{all}");
        forget(&sd);
        assert!(!is(&sd) && crate::stats::job_start(&sd));
        crate::stats::job_drop(&sd);
    }
}
