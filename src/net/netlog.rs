//! Langzeit-Protokoll der geschätzten Netzgröße: eine Zeile pro Stunde (`dht_netsize_log.tsv`: Zeit, Nodes).
//! Die kurze Liste in `dht.rs` (letzte 48 Stunden) bleibt für die Statusleiste; hier steht der Verlauf über Wochen und Monate.

use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};

const FILE: &str = "dht_netsize_log.tsv";
const MAX_LINES: usize = 20_000;
const MAX_BYTES: u64 = 420_000;
const EVERY: u64 = 55 * 60;
const MAX_POINTS: usize = 600;
static LAST: AtomicU64 = AtomicU64::new(0);

pub fn parse(text: &str) -> Vec<(u64, u32)> {
    let mut v = Vec::new();
    for l in text.lines() {
        let mut it = l.split('\t');
        if let (Some(a), Some(b)) = (it.next().and_then(|x| x.parse::<u64>().ok()), it.next().and_then(|x| x.parse::<u32>().ok())) {
            if v.last().map(|p: &(u64, u32)| p.0 < a).unwrap_or(true) {
                v.push((a, b));
            }
        }
    }
    v
}

fn read() -> Vec<(u64, u32)> {
    parse(&std::fs::read_to_string(FILE).unwrap_or_default())
}

/// Höchstens einmal pro Stunde eine Zeile anhängen.
pub fn append(ts: u64, n: u32) {
    if LAST.load(Ordering::Relaxed) == 0 {
        LAST.store(read().last().map(|p| p.0).unwrap_or(1), Ordering::Relaxed);
    }
    if ts < LAST.load(Ordering::Relaxed) + EVERY {
        return;
    }
    LAST.store(ts, Ordering::Relaxed);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(FILE) {
        let _ = writeln!(f, "{ts}\t{n}");
    }
    if std::fs::metadata(FILE).map(|m| m.len() > MAX_BYTES).unwrap_or(false) {
        let v = read();
        let keep = if v.len() > MAX_LINES { &v[v.len() - MAX_LINES..] } else { &v[..] };
        let text: String = keep.iter().map(|(t, n)| format!("{t}\t{n}\n")).collect();
        let _ = std::fs::write(FILE, text);
    }
}

fn avg(v: &[(u64, u32)]) -> u64 {
    if v.is_empty() {
        0
    } else {
        v.iter().map(|p| p.1 as u64).sum::<u64>() / v.len() as u64
    }
}

/// JSON für die Oberfläche. `days` = 0 heißt alles. Die Punkte werden auf höchstens 600 gemittelt; die höchste Spitze im Zeitraum bleibt dabei erhalten (sonst würde Mitteln sie flach drücken).
pub fn summary(points: &[(u64, u32)], now: u64, days: u64) -> String {
    if points.is_empty() {
        return "{\"ok\":true,\"count\":0,\"points\":[]}".to_string();
    }
    let since = if days == 0 { 0 } else { now.saturating_sub(days.min(3650) * 86400) };
    let sel: Vec<(u64, u32)> = points.iter().copied().filter(|p| p.0 >= since).collect();
    let last = *points.last().unwrap();
    let peak = points.iter().max_by_key(|p| (p.1, std::cmp::Reverse(p.0))).copied().unwrap();
    let d1: Vec<(u64, u32)> = points.iter().copied().filter(|p| p.0 >= now.saturating_sub(86400)).collect();
    let d7: Vec<(u64, u32)> = points.iter().copied().filter(|p| p.0 >= now.saturating_sub(7 * 86400)).collect();
    let mx = |v: &[(u64, u32)]| v.iter().map(|p| p.1).max().unwrap_or(0);
    let mn = |v: &[(u64, u32)]| v.iter().map(|p| p.1).min().unwrap_or(0);
    let bucket = ((sel.len() + MAX_POINTS - 1) / MAX_POINTS).max(1);
    let top = sel.iter().copied().max_by_key(|p| (p.1, std::cmp::Reverse(p.0)));
    let pts: Vec<String> = sel
        .chunks(bucket)
        .map(|c| match top.filter(|t| bucket > 1 && c.contains(t)) {
            Some(t) => format!("[{},{}]", t.0, t.1),
            None => format!("[{},{}]", c[c.len() - 1].0, avg(c)),
        })
        .collect();
    format!(
        "{{\"ok\":true,\"count\":{},\"first\":{},\"now\":{},\"now_ts\":{},\"peak\":{},\"peak_ts\":{},\"avg24\":{},\"max24\":{},\"min24\":{},\"avg7\":{},\"max7\":{},\"days\":{days},\"points\":[{}]}}",
        points.len(), points[0].0, last.1, last.0, peak.1, peak.0, avg(&d1), mx(&d1), mn(&d1), avg(&d7), mx(&d7), pts.join(",")
    )
}

pub fn json(days: u64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    summary(&read(), now, days)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lesen_und_zusammenfassen() {
        let v = parse("100\t10\n200\t30\nkaputt\n150\t99\n300\t20\n");
        assert_eq!(v, vec![(100, 10), (200, 30), (300, 20)]); // Zeile mit älterer Zeit fliegt raus
        let j = summary(&v, 300, 0);
        assert!(j.contains("\"count\":3") && j.contains("\"peak\":30") && j.contains("\"peak_ts\":200") && j.contains("\"now\":20"));
        assert!(j.contains("\"points\":[[100,10],[200,30],[300,20]]"));
        assert_eq!(summary(&[], 1, 0), "{\"ok\":true,\"count\":0,\"points\":[]}");
    }

    #[test]
    fn spitze_bleibt_beim_mitteln_erhalten() {
        let mut v: Vec<(u64, u32)> = (0..1500u64).map(|i| (1_000_000 + i * 3600, 100)).collect();
        v[701].1 = 400;
        let now = v.last().unwrap().0;
        let j = summary(&v, now, 0);
        assert!(j.contains(&format!("[{},400]", v[701].0)), "{j}");
        assert!(j.matches("],[").count() + 1 <= MAX_POINTS);
    }

    #[test]
    fn mittelung_und_zeitraum() {
        let v: Vec<(u64, u32)> = (0..1000u64).map(|i| (1_000_000 + i * 3600, 100 + (i % 10) as u32)).collect();
        let now = 1_000_000 + 999 * 3600;
        let j = summary(&v, now, 0);
        let n = j.matches("],[").count() + 1;
        assert!(n <= MAX_POINTS, "{n}");
        let d = summary(&v, now, 2);
        assert!(d.contains("\"days\":2") && d.matches("],[").count() + 1 <= 49);
        assert!(d.contains("\"avg24\":"));
    }
}
