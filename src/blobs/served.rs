//! Dauerhafter Verlauf der ausgelieferten Blobs: pro Stunde Blobs, Bytes, echte Verbindungen, Scanner und
//! "nicht vorhanden"-Antworten. Gespeichert in served.tsv (bleibt über Neustarts erhalten, höchstens 800 Tage).
//! Alle 30 s werden die Zähler des Nodes abgeglichen und die Zuwächse der laufenden Stunde zugeschlagen.
//! Die erste Zeile `#last` hält fest, wann zuletzt etwas ausgeliefert wurde. Ältere Versionen überlesen sie.

use std::collections::BTreeMap;
use std::sync::Mutex;

const FILE: &str = "served.tsv";
const KEEP_HOURS: u64 = 800 * 24;

#[derive(Default)]
struct H {
    loaded: bool,
    rows: BTreeMap<u64, [u64; 5]>,
    last: [u64; 5],
    /// zuletzt etwas ausgeliefert (Unix-Sekunden), 0 = noch nie
    at: u64,
    dirty: bool,
}

static ST: Mutex<Option<H>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut H) -> T) -> T {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let h = g.get_or_insert_with(H::default);
    if !h.loaded {
        h.loaded = true;
        if let Ok(t) = std::fs::read_to_string(FILE) {
            read(h, &t);
        }
    }
    f(h)
}

fn read(h: &mut H, text: &str) {
    for l in text.lines() {
        if let Some(t) = l.strip_prefix("#last\t") {
            h.at = t.trim().parse().unwrap_or(0);
        }
        let f: Vec<u64> = l.split('\t').filter_map(|x| x.parse().ok()).collect();
        if f.len() >= 6 {
            h.rows.insert(f[0], [f[1], f[2], f[3], f[4], f[5]]);
        }
    }
    // Aus der Zeit vor `#last`: die letzte Stunde mit einer Auslieferung, auf die Stunde genau
    if h.at == 0 {
        h.at = h.rows.iter().rev().find(|(_, r)| r[0] > 0).map_or(0, |(t, _)| t * 3600);
    }
}

fn text(h: &H) -> String {
    let mut o = format!("#last\t{}\n", h.at);
    for (t, r) in &h.rows {
        o.push_str(&format!("{t}\t{}\t{}\t{}\t{}\t{}\n", r[0], r[1], r[2], r[3], r[4]));
    }
    o
}

fn save(h: &mut H) {
    let tmp = format!("{FILE}.tmp");
    if std::fs::write(&tmp, text(h)).and_then(|_| std::fs::rename(&tmp, FILE)).is_ok() {
        h.dirty = false;
    }
}

/// Gleicht die Zähler ab; `tot` = [Blobs, Bytes, echte Verbindungen, Scanner, nicht vorhanden] seit Programmstart.
fn tick(h: &mut H, tot: [u64; 5], at: u64, now: u64) {
    let hour = now / 3600;
    let d = fresh(h, tot);
    h.last = tot;
    h.at = h.at.max(at);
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

/// Was seit dem letzten Abgleich dazugekommen ist.
fn fresh(h: &H, tot: [u64; 5]) -> [u64; 5] {
    std::array::from_fn(|i| if tot[i] >= h.last[i] { tot[i] - h.last[i] } else { tot[i] })
}

/// Die letzten 24 Stunden, auch über einen Neustart hinweg, und alles seit Beginn des Verlaufs.
#[derive(Default, Debug, PartialEq)]
pub struct Day {
    /// Blobs, Bytes, echte Verbindungen, Scanner, nicht vorhanden
    pub sum: [u64; 5],
    pub total: [u64; 5],
    /// Je Stunde Blobs und Bytes, die laufende zuletzt
    pub hours: [[u64; 2]; 24],
    /// Zuletzt etwas ausgeliefert, 0 = noch nie
    pub last: u64,
    /// Beginn des Verlaufs
    pub since: u64,
}

impl Day {
    pub fn json(&self) -> String {
        let [b, y, p, s, m] = self.sum;
        format!("{{\"blobs\":{b},\"bytes\":{y},\"peers\":{p},\"scanner\":{s},\"missed\":{m},\"all_blobs\":{},\"all_bytes\":{},\"since\":{}}}", self.total[0], self.total[1], self.since)
    }
}

fn day_of(h: &H, tot: [u64; 5], at: u64, now: u64) -> Day {
    let hour = now / 3600;
    let mut d = Day { last: h.at.max(at), since: h.rows.keys().next().map_or(0, |k| k * 3600), ..Day::default() };
    let new = fresh(h, tot);
    for (t, r) in h.rows.iter().map(|(t, r)| (*t, *r)).chain([(hour, new)]) {
        for i in 0..5 {
            d.total[i] += r[i];
        }
        let Some(k) = (t + 23).checked_sub(hour).filter(|k| *k < 24) else { continue };
        for i in 0..5 {
            d.sum[i] += r[i];
        }
        d.hours[k as usize][0] += r[0];
        d.hours[k as usize][1] += r[1];
    }
    d
}

pub fn day() -> Day {
    // Die Zähler erst innerhalb der Sperre lesen: Ein Abgleich dazwischen ließe sie sonst wie nach einem Neustart aussehen
    with(|h| day_of(h, crate::stats::totals(), crate::stats::last_delivery(), crate::stats::now()))
}

pub fn start() {
    crate::thr::spawn(|| {
        // Zähler des Nodes beginnen bei 0; bereits gespeicherte Stunden bleiben unberührt.
        let mut n = 0u32;
        loop {
            crate::resources::sleep_aligned(30);
            let (tot, at, now) = (crate::stats::totals(), crate::stats::last_delivery(), crate::stats::now());
            with(|h| {
                tick(h, tot, at, now);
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
mod tests {
    use super::*;
    #[test]
    fn deltas_and_restart() {
        let mut h = H::default();
        tick(&mut h, [2, 100, 1, 0, 0], 36_004, 3600 * 10 + 5);
        tick(&mut h, [5, 300, 2, 1, 0], 36_030, 3600 * 10 + 35);
        assert_eq!(h.rows[&10], [5, 300, 2, 1, 0]);
        // Neustart: Zähler fangen wieder bei 0 an
        tick(&mut h, [1, 10, 0, 0, 1], 0, 3600 * 11 + 1);
        assert_eq!(h.rows[&10], [5, 300, 2, 1, 0]);
        assert_eq!(h.rows[&11], [1, 10, 0, 0, 1]);
        assert_eq!(h.at, 36_030, "der Zeitpunkt überlebt den Neustart");
    }

    #[test]
    fn die_letzten_24_stunden_gelten_ueber_einen_neustart_hinweg() {
        // Verlauf aus einer Version ohne `#last`, nach dem Neustart hat noch niemand etwas geholt
        let mut h = H::default();
        read(&mut h, "76\t9\t900\t1\t1\t0\n77\t4\t400\t2\t5\t1\n99\t3\t30\t1\t0\t0\n");
        let now = 100 * 3600 + 60;
        let d = day_of(&h, [0; 5], 0, now);
        assert_eq!((d.sum, d.total, d.last, d.since), ([7, 430, 3, 5, 1], [16, 1330, 4, 6, 1], 99 * 3600, 76 * 3600), "76 ist länger als 24 Stunden her");
        assert_eq!((d.hours[0], d.hours[22], d.hours[23]), ([4, 400], [3, 30], [0, 0]));
        // Was noch nicht abgeglichen ist, zählt sofort und nach dem Abgleich nicht doppelt
        let d = day_of(&h, [2, 50, 1, 0, 0], now, now);
        assert_eq!((d.sum, d.hours[23], d.last), ([9, 480, 4, 5, 1], [2, 50], now));
        tick(&mut h, [2, 50, 1, 0, 0], now, now);
        assert_eq!(day_of(&h, [2, 50, 1, 0, 0], now, now), d);
        // Speichern und wieder lesen. Eine ältere Version überliest die erste Zeile
        let t = text(&h);
        let mut n = H::default();
        read(&mut n, &t);
        assert_eq!((&n.rows, n.at), (&h.rows, now));
        assert_eq!(t.lines().filter(|l| l.split('\t').filter_map(|x| x.parse::<u64>().ok()).count() >= 6).count(), 4);
        assert_eq!(day_of(&H::default(), [0; 5], 0, now), Day::default());
    }
}
