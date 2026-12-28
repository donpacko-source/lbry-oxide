//! Verlauf des Zensus: was jede Zählung ergeben hat (census_days.tsv). Die letzte Woche steht einzeln da, davor ein Wert je Tag. Tage, an denen
//! dieser Node noch nicht gezählt hat, kommen aus den Berichten der anderen: der mittlere Wert von allen, die den Tag kennen.

use std::collections::BTreeMap;
use std::sync::Mutex;

const FILE: &str = "census_days.tsv";
const DAY: u64 = 86_400;
/// So lange bleibt jede Zählung einzeln stehen.
const FINE: u64 = 8 * DAY;
/// So viele Tage stehen im Bericht für andere.
const TELL: u64 = 60;
/// Mehr Tage nimmt der Node aus einem Bericht nicht an.
const MOST_DAYS: usize = 120;
/// Mehr Nodes kann es nicht geben, ohne dass etwas nicht stimmt.
const MOST_NODES: u32 = 1_000_000;

/// Ein Tag, wie er im Bericht steht: Tage seit 1970, in 24 Stunden gesehen, gerade an.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Day {
    pub day: u32,
    pub seen: u32,
    pub on: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    at: u64,
    seen: u32,
    on: u32,
    /// selbst gezählt
    own: bool,
}

pub fn to_line(l: &[Day]) -> String {
    l.iter().map(|d| format!("{}:{}:{}", d.day, d.seen, d.on)).collect::<Vec<_>>().join(",")
}

/// Unlesbares und Unmögliches fällt heraus.
pub fn from_line(v: &str) -> Vec<Day> {
    let one = |p: &str| {
        let mut f = p.split(':').map(|x| x.parse::<u32>().ok());
        let d = Day { day: f.next()??, seen: f.next()??, on: f.next()?? };
        (f.next().is_none() && d.on <= d.seen && d.seen <= MOST_NODES).then_some(d)
    };
    v.split(',').take(MOST_DAYS).filter_map(one).collect()
}

fn parse(t: &str) -> Vec<Point> {
    let mut v: Vec<Point> = t
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Some(Point { at: f.first()?.parse().ok()?, seen: f.get(1)?.parse().ok()?, on: f.get(2)?.parse().ok()?, own: f.get(3) == Some(&"o") })
        })
        .collect();
    v.sort_by_key(|p| p.at);
    v
}

fn text(v: &[Point]) -> String {
    v.iter().map(|p| format!("{}\t{}\t{}\t{}\n", p.at, p.seen, p.on, if p.own { "o" } else { "f" })).collect()
}

/// Je Tag ein Wert: gesehen laut der letzten Zählung, gerade an im Mittel aller. Eigene Zählungen gehen vor.
fn daily(v: &[Point]) -> BTreeMap<u64, Point> {
    let mut m: BTreeMap<u64, Vec<Point>> = BTreeMap::new();
    v.iter().for_each(|p| m.entry(p.at / DAY).or_default().push(*p));
    m.into_iter()
        .filter_map(|(d, mut l)| {
            if l.iter().any(|p| p.own) {
                l.retain(|p| p.own);
            }
            let on = l.iter().map(|p| p.on as u64).sum::<u64>();
            let last = l.last()?;
            Some((d, Point { on: ((on * 2 + l.len() as u64) / (2 * l.len() as u64)) as u32, ..*last }))
        })
        .collect()
}

/// Fasst zusammen, was älter als eine Woche ist.
fn thin(v: Vec<Point>, now: u64) -> Vec<Point> {
    let edge = now.saturating_sub(FINE) / DAY * DAY;
    let (old, new): (Vec<Point>, Vec<Point>) = v.into_iter().partition(|p| p.at < edge);
    daily(&old).into_values().chain(new).collect()
}

static S: Mutex<Option<Vec<Point>>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut Vec<Point>) -> (T, bool)) -> T {
    let mut g = S.lock().unwrap_or_else(|e| e.into_inner());
    let v = g.get_or_insert_with(|| parse(&std::fs::read_to_string(FILE).unwrap_or_default()));
    let (r, dirty) = f(v);
    if dirty {
        let tmp = format!("{FILE}.neu");
        if let Err(e) = std::fs::write(&tmp, text(v)).and_then(|_| std::fs::rename(&tmp, FILE)) {
            eprintln!("census: Verlauf nicht gespeichert: {e}");
        }
    }
    r
}

/// Ergebnis einer eigenen Zählung.
pub fn add(at: u64, seen: u32, on: u32) {
    with(|v| {
        v.push(Point { at, seen, on, own: true });
        v.sort_by_key(|p| p.at);
        *v = thin(std::mem::take(v), at);
        ((), true)
    })
}

/// Wann dieser Node zuletzt selbst gezählt hat. Zeiten aus der Zukunft (falsch gestellte Uhr) gelten nicht.
pub fn last(now: u64) -> Option<u64> {
    with(|v| (v.iter().rev().find(|p| p.own && p.at <= now).map(|p| p.at), false))
}

/// Tage, die dieser Node selbst gezählt hat, ohne den laufenden. Weitererzählt wird nichts, sonst machten falsche Zahlen die Runde.
pub fn own(now: u64) -> Vec<Day> {
    with(|v| {
        let mine: Vec<Point> = v.iter().filter(|p| p.own).copied().collect();
        let today = now / DAY;
        (daily(&mine).into_iter().filter(|(d, _)| *d < today && d + TELL >= today).map(|(d, p)| Day { day: d as u32, seen: p.seen, on: p.on }).collect(), false)
    })
}

fn median(v: &mut [u32]) -> u32 {
    v.sort_unstable();
    v[(v.len() - 1) / 2]
}

/// Was andere an Tagen gezählt haben, die hier fehlen.
fn learned(v: &[Point], told: &[&[Day]], now: u64) -> Vec<Point> {
    let today = now / DAY;
    let mine: std::collections::HashSet<u64> = v.iter().filter(|p| p.own).map(|p| p.at / DAY).collect();
    let mut m: BTreeMap<u64, (Vec<u32>, Vec<u32>)> = BTreeMap::new();
    for l in told {
        // Nennt einer denselben Tag zweimal, zählt er einmal
        let once: BTreeMap<u64, &Day> = l.iter().map(|d| (d.day as u64, d)).collect();
        for (d, x) in once.into_iter().filter(|(d, _)| *d < today && d + 2 * TELL >= today && !mine.contains(d)) {
            let e = m.entry(d).or_default();
            e.0.push(x.seen);
            e.1.push(x.on);
        }
    }
    let new: BTreeMap<u64, Point> = m.into_iter().map(|(d, (mut s, mut o))| (d, Point { at: d * DAY + DAY / 2, seen: median(&mut s), on: median(&mut o), own: false })).collect();
    let mut out: Vec<Point> = v.iter().filter(|p| p.own || !new.contains_key(&(p.at / DAY))).copied().collect();
    out.extend(new.into_values());
    out.sort_by_key(|p| p.at);
    out
}

pub fn learn<'a>(told: impl Iterator<Item = &'a [Day]>, now: u64) {
    let told: Vec<&[Day]> = told.filter(|l| !l.is_empty()).collect();
    if told.is_empty() {
        return;
    }
    with(|v| {
        let n = learned(v, &told, now);
        let dirty = n != *v;
        *v = n;
        ((), dirty)
    })
}

/// Für die Kurve: `week` jede Zählung der letzten sieben Tage, `days` ein Wert je Tag, jeweils [Zeit, gesehen, gerade an, selbst gezählt].
pub fn json(now: u64) -> String {
    with(|v| {
        let one = |p: &Point| format!("[{},{},{},{}]", p.at, p.seen, p.on, p.own as u8);
        let week: Vec<String> = v.iter().filter(|p| p.at + 7 * DAY >= now).map(one).collect();
        let days: Vec<String> = daily(v).values().map(one).collect();
        (format!("{{\"ok\":true,\"now\":{now},\"week\":[{}],\"days\":[{}]}}", week.join(","), days.join(",")), false)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(at: u64, seen: u32, on: u32, own: bool) -> Point {
        Point { at, seen, on, own }
    }

    #[test]
    fn hin_und_zurueck() {
        let l = vec![Day { day: 20_000, seen: 12, on: 9 }, Day { day: 20_001, seen: 13, on: 9 }];
        assert_eq!(to_line(&l), "20000:12:9,20001:13:9");
        assert_eq!(from_line(&to_line(&l)), l);
        assert_eq!(from_line("20000:3:4,x,20001:5,20002:5:5:5,20003:5:5,20004:9999999:1,"), vec![Day { day: 20_003, seen: 5, on: 5 }]);
        assert_eq!(from_line(&"1:2:1,".repeat(500)).len(), MOST_DAYS);
        let v = vec![p(100, 3, 2, true), p(200, 4, 4, false)];
        assert_eq!(parse(&text(&v)), v);
        assert_eq!(parse("Unsinn\n1\t2\n\n5\t1\t1\to\n"), vec![p(5, 1, 1, true)]);
    }

    #[test]
    fn nach_einer_woche_ein_wert_je_tag() {
        let now = 20_000 * DAY + 13 * 3600;
        let v: Vec<Point> = (0..60).map(|i| p(now - i * 6 * 3600, 10 + i as u32, i as u32 % 4, true)).rev().collect();
        let t = thin(v, now);
        let old: Vec<&Point> = t.iter().filter(|p| p.at < now - FINE - DAY).collect();
        assert!(!old.is_empty() && old.windows(2).all(|w| w[1].at / DAY == w[0].at / DAY + 1), "{old:?}");
        // „gerade an“ im Mittel von 0, 1, 2, 3 = 1,5, aufgerundet
        assert!(old[1..].iter().all(|p| p.on == 2), "{old:?}");
        assert!(t.iter().filter(|p| p.at >= now - 7 * DAY).count() == 29);
        assert_eq!(thin(t.clone(), now), t);
    }

    #[test]
    fn fehlende_tage_kommen_von_den_anderen() {
        let (t, now) = (20_000u64, 20_000 * DAY + 100);
        let d = |back: u64, seen, on| Day { day: (t - back) as u32, seen, on };
        let v = vec![p((t - 1) * DAY + 5, 7, 6, true)];
        let a = [d(3, 4, 4), d(2, 5, 3), d(1, 50, 50), d(0, 9, 9)];
        let b = [d(3, 6, 5), d(3, 6, 5)];
        let c = [d(3, 900, 900), d(500, 1, 1)];
        let n = learned(&v, &[&a, &b, &c], now);
        assert_eq!(n, vec![p((t - 3) * DAY + DAY / 2, 6, 5, false), p((t - 2) * DAY + DAY / 2, 5, 3, false), v[0]]);
        // Noch einmal dasselbe ändert nichts, und ein neuer mittlerer Wert ersetzt den alten
        assert_eq!(learned(&n, &[&a, &b, &c], now), n);
        assert_eq!(learned(&n, &[&[d(2, 8, 8)]], now)[1], p((t - 2) * DAY + DAY / 2, 8, 8, false));
        assert_eq!(daily(&n).len(), 3);
    }
}
