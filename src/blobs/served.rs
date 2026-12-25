//! Dauerhafter Verlauf der ausgelieferten Blobs: pro Stunde Blobs, Bytes, echte Verbindungen, Scanner und
//! "nicht vorhanden"-Antworten. Gespeichert in served.tsv (bleibt über Neustarts erhalten, höchstens 800 Tage).
//! Alle 30 s werden die Zähler des Nodes abgeglichen und die Zuwächse der laufenden Stunde zugeschlagen.

use std::collections::BTreeMap;
use std::io::Write;
use std::sync::Mutex;

const FILE: &str = "served.tsv";
const KEEP_HOURS: u64 = 800 * 24;

#[derive(Default)]
struct H {
    loaded: bool,
    rows: BTreeMap<u64, [u64; 5]>,
    last: [u64; 5],
    dirty: bool,
}

static ST: Mutex<Option<H>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut H) -> T) -> T {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let h = g.get_or_insert_with(H::default);
    if !h.loaded {
        h.loaded = true;
        if let Ok(t) = std::fs::read_to_string(FILE) {
            for l in t.lines() {
                let f: Vec<u64> = l.split('\t').filter_map(|x| x.parse().ok()).collect();
                if f.len() >= 6 {
                    h.rows.insert(f[0], [f[1], f[2], f[3], f[4], f[5]]);
                }
            }
        }
    }
    f(h)
}

fn save(h: &mut H) {
    let tmp = format!("{FILE}.tmp");
    if let Ok(mut f) = std::fs::File::create(&tmp) {
        for (t, r) in &h.rows {
            let _ = writeln!(f, "{t}\t{}\t{}\t{}\t{}\t{}", r[0], r[1], r[2], r[3], r[4]);
        }
        drop(f);
        let _ = std::fs::rename(&tmp, FILE);
        h.dirty = false;
    }
}

/// Gleicht die Zähler ab; `tot` = [Blobs, Bytes, echte Verbindungen, Scanner, nicht vorhanden] seit Programmstart.
fn tick(h: &mut H, tot: [u64; 5], now: u64) {
    let hour = now / 3600;
    let mut d = [0u64; 5];
    for i in 0..5 {
        d[i] = if tot[i] >= h.last[i] { tot[i] - h.last[i] } else { tot[i] };
    }
    h.last = tot;
    if d.iter().any(|&x| x > 0) {
        let r = h.rows.entry(hour).or_default();
        for i in 0..5 {
            r[i] += d[i];
        }
        h.dirty = true;
    }
    let old = hour.saturating_sub(KEEP_HOURS);
    let drop: Vec<u64> = h.rows.range(..old).map(|(k, _)| *k).collect();
    for k in drop {
        h.rows.remove(&k);
        h.dirty = true;
    }
}

pub fn start() {
    crate::thr::spawn(|| {
        // Zähler des Nodes beginnen bei 0; bereits gespeicherte Stunden bleiben unberührt.
        let mut n = 0u32;
        loop {
            crate::resources::sleep_aligned(30);
            let tot = crate::stats::totals();
            let now = crate::stats::now();
            with(|h| {
                tick(h, tot, now);
                n += 1;
                if h.dirty && n % 4 == 0 {
                    save(h);
                }
            });
        }
    });
}

/// `res` = "h" (Stunden) oder "d" (Tage, UTC); `n` = Anzahl Stunden bzw. Tage, jeweils bis jetzt.
/// Zeilen: [Beginn (Unix), Blobs, Bytes, Verbindungen, Scanner, nicht vorhanden]; leere Zeiträume fehlen.
pub fn json(res: &str, n: u64) -> String {
    let now = crate::stats::now();
    let daily = res == "d";
    let n = n.clamp(1, 800);
    with(|h| {
        // laufende Stunde nicht verlieren, auch wenn der 30-s-Takt noch nicht lief
        let hour = now / 3600;
        let (from, step) = if daily { ((now / 86400 + 1 - n) * 86400, 86400u64) } else { ((hour + 1 - n.min(hour + 1)) * 3600, 3600u64) };
        let mut out: BTreeMap<u64, [u64; 5]> = BTreeMap::new();
        for (t, r) in h.rows.range(from / 3600..) {
            let key = if daily { (t * 3600) / 86400 * 86400 } else { t * 3600 };
            let e = out.entry(key).or_default();
            for i in 0..5 {
                e[i] += r[i];
            }
        }
        let _ = step;
        let mut total = [0u64; 5];
        for r in h.rows.values() {
            for i in 0..5 {
                total[i] += r[i];
            }
        }
        let first = h.rows.keys().next().map(|k| k * 3600).unwrap_or(0);
        let rows: Vec<String> = out.iter().map(|(t, r)| format!("[{t},{},{},{},{},{}]", r[0], r[1], r[2], r[3], r[4])).collect();
        format!(
            "{{\"ok\":true,\"now\":{now},\"res\":\"{}\",\"since\":{first},\"total\":[{},{},{},{},{}],\"rows\":[{}]}}",
            if daily { "d" } else { "h" },
            total[0], total[1], total[2], total[3], total[4],
            rows.join(",")
        )
    })
}

#[cfg(test)]
mod stats {
    pub fn totals() -> [u64; 5] { [0; 5] }
    pub fn now() -> u64 { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deltas_and_restart() {
        let mut h = H::default();
        tick(&mut h, [2, 100, 1, 0, 0], 3600 * 10 + 5);
        tick(&mut h, [5, 300, 2, 1, 0], 3600 * 10 + 35);
        assert_eq!(h.rows[&10], [5, 300, 2, 1, 0]);
        // Neustart: Zähler fangen wieder bei 0 an
        tick(&mut h, [1, 10, 0, 0, 1], 3600 * 11 + 1);
        assert_eq!(h.rows[&10], [5, 300, 2, 1, 0]);
        assert_eq!(h.rows[&11], [1, 10, 0, 0, 1]);
    }
}
