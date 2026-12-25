//! Rettungsliste: die am stärksten unterstützten Streams aus den Hubs, als CSV (sortiert, mit Summe in GB).
//!
//! Aufruf (im Arbeitsordner des Nodes):
//!   lbry-oxide --rescue-list DATEI.csv [--per-slice N] [--from-year J] [--to-year J] [--max-gb G]
//! Der Hub liefert je Abfrage nur etwa 10.000 Treffer, deshalb wird die Zeit in Quartale geschnitten und je Quartal
//! die Spitze (`--per-slice`, Standard 400) geholt. Danach wird alles nach Unterstützung sortiert.

use std::io::Write;

// --- helpers start
/// Tage seit 1970-01-01 für ein Datum (proleptisch gregorianisch).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Unix-Sekunden für den Beginn des Monats `m` im Jahr `y`.
fn month_start(y: i64, m: i64) -> u64 {
    (days_from_civil(y, m, 1) * 86400).max(0) as u64
}

/// Quartalsfenster (von, bis) von Jahr `from` bis einschließlich Jahr `to`, aufsteigend.
fn quarter_slices(from: i64, to: i64) -> Vec<(u64, u64)> {
    let mut v = Vec::new();
    for y in from..=to {
        for q in 0..4 {
            let m = 1 + q * 3;
            let (ny, nm) = if m + 3 > 12 { (y + 1, 1) } else { (y, m + 3) };
            v.push((month_start(y, m), month_start(ny, nm)));
        }
    }
    v
}

/// Feld für CSV: in Anführungszeichen, Zeilenumbrüche und Semikolons entschärft.
fn csv_field(s: &str) -> String {
    let t: String = s.chars().map(|c| if c == '\n' || c == '\r' || c == '\t' { ' ' } else { c }).collect();
    format!("\"{}\"", t.replace('"', "\"\""))
}

#[derive(Clone)]
struct Row {
    claim_id: String,
    name: String,
    channel_id: String,
    title: String,
    sd_hash: String,
    size: u64,
    effective: u64,
    support: u64,
    release: u64,
}

/// Sortiert nach Unterstützung absteigend (bei Gleichstand kleinere Dateien zuerst), entfernt doppelte Claims
/// und schneidet bei `max_bytes` ab (0 = nicht abschneiden).
fn rank(mut rows: Vec<Row>, max_bytes: u64) -> Vec<Row> {
    rows.sort_by(|a, b| b.effective.cmp(&a.effective).then(a.size.cmp(&b.size)));
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    let mut sum = 0u64;
    for r in rows {
        if !seen.insert(r.claim_id.clone()) {
            continue;
        }
        if max_bytes > 0 && sum + r.size > max_bytes {
            continue;
        }
        sum += r.size;
        out.push(r);
    }
    out
}
// --- helpers end

pub fn run(args: &[String]) {
    let out = args.first().filter(|a| !a.starts_with("--")).cloned().unwrap_or_else(|| "rescue_list.csv".to_string());
    let mut per_slice: u64 = 400;
    let mut from_year: i64 = 2018;
    let mut to_year: i64 = 2026;
    let mut max_gb: u64 = 0;
    let mut i = 0;
    while i < args.len() {
        let next = args.get(i + 1);
        match args[i].as_str() {
            "--per-slice" => per_slice = next.and_then(|v| v.parse().ok()).unwrap_or(per_slice),
            "--from-year" => from_year = next.and_then(|v| v.parse().ok()).unwrap_or(from_year),
            "--to-year" => to_year = next.and_then(|v| v.parse().ok()).unwrap_or(to_year),
            "--max-gb" => max_gb = next.and_then(|v| v.parse().ok()).unwrap_or(0),
            _ => {}
        }
        i += 1;
    }
    let slices = quarter_slices(from_year, to_year);
    eprintln!("Rettungsliste: {} Quartale, je bis zu {} Streams, Ausgabe {}", slices.len(), per_slice, out);
    let mut rows: Vec<Row> = Vec::new();
    for (si, (from, to)) in slices.iter().enumerate() {
        let mut offset = 0u64;
        let mut got = 0u64;
        let mut fails = 0;
        while offset < per_slice {
            match crate::hub::top_by_amount(*from, *to, offset, 20) {
                Ok(a) => {
                    fails = 0;
                    if a.items.is_empty() && a.rejected == 0 {
                        break;
                    }
                    for r in &a.items {
                        if r.info.sd_hash.len() != 96 || r.info.size == 0 {
                            continue;
                        }
                        rows.push(Row {
                            claim_id: r.claim_id.clone(),
                            name: r.name.clone(),
                            channel_id: r.info.channel_id.clone().unwrap_or_default(),
                            title: r.info.title.clone(),
                            sd_hash: r.info.sd_hash.clone(),
                            size: r.info.size,
                            effective: r.meta.effective_amount,
                            support: r.meta.support_amount,
                            release: r.info.release_time,
                        });
                        got += 1;
                    }
                    offset += 20;
                    if a.total > 0 && offset >= a.total {
                        break;
                    }
                }
                Err(e) => {
                    fails += 1;
                    eprintln!("  Quartal {}: Fehler ({}): {}", si + 1, fails, e);
                    if fails >= 3 {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_secs(3));
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
        eprintln!("Quartal {}/{} fertig: {} Streams (gesamt {})", si + 1, slices.len(), got, rows.len());
    }
    let ranked = rank(rows, max_gb * 1_000_000_000);
    let mut f = match std::fs::File::create(&out) {
        Ok(f) => std::io::BufWriter::new(f),
        Err(e) => {
            eprintln!("Datei {out} nicht schreibbar: {e}");
            return;
        }
    };
    let _ = writeln!(f, "rank,support_lbc,own_plus_support_lbc,size_bytes,cum_gb,release_time,claim_id,channel_id,sd_hash,name,title");
    let mut cum = 0u64;
    for (n, r) in ranked.iter().enumerate() {
        cum += r.size;
        let _ = writeln!(
            f,
            "{},{:.2},{:.2},{},{:.3},{},{},{},{},{},{}",
            n + 1,
            r.support as f64 / 1e8,
            r.effective as f64 / 1e8,
            r.size,
            cum as f64 / 1e9,
            r.release,
            r.claim_id,
            r.channel_id,
            r.sd_hash,
            csv_field(&r.name),
            csv_field(&r.title)
        );
    }
    let _ = f.flush();
    eprintln!("Fertig: {} Streams, zusammen {:.1} GB, in {}", ranked.len(), cum as f64 / 1e9, out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datum_stimmt() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11017);
        assert_eq!(month_start(2026, 12), 1796083200);
    }
    #[test]
    fn quartale_lueckenlos() {
        let q = quarter_slices(2019, 2020);
        assert_eq!(q.len(), 8);
        for w in q.windows(2) {
            assert_eq!(w[0].1, w[1].0);
        }
        assert_eq!(q[0].0, month_start(2019, 1));
        assert_eq!(q[7].1, month_start(2021, 1));
    }
    #[test]
    fn csv_entschaerft() {
        assert_eq!(csv_field("a\"b\nc"), "\"a\"\"b c\"");
    }
    fn row(id: &str, size: u64, eff: u64) -> Row {
        Row { claim_id: id.into(), name: "n".into(), channel_id: String::new(), title: "t".into(), sd_hash: String::new(), size, effective: eff, support: eff, release: 0 }
    }
    #[test]
    fn rangfolge_und_abschnitt() {
        let r = rank(vec![row("a", 100, 5), row("b", 100, 9), row("a", 100, 5), row("c", 300, 7)], 250);
        let ids: Vec<&str> = r.iter().map(|x| x.claim_id.as_str()).collect();
        assert_eq!(ids, vec!["b", "a"]);
        let r = rank(vec![row("a", 100, 5), row("b", 100, 9)], 0);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].claim_id, "b");
    }
}
