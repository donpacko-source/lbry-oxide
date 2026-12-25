//! Grobe Ortung von IPv4-Adressen für die Netz-Ansicht (Globus).
//!
//! Datenquelle: DB-IP "IP to City Lite" (CC BY 4.0, https://db-ip.com). Der Node lädt die Datei selbst
//! (curl + gzip), baut daraus einen kompakten Binärindex und schlägt Adressen lokal nach. Es verlässt
//! keine Adresse den Rechner. Der Index wird per Dateizugriff durchsucht, nicht im Speicher gehalten.
//!
//! Format des Index (`geo/ipcity.bin`): Sätze zu 16 Byte, sortiert: Start (u32), Ende (u32),
//! Breite (i32, Grad mal 10000), Länge (i32, Grad mal 10000), alles Big-Endian.

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::Ipv4Addr;
use std::path::Path;
use std::time::Duration;
use std::sync::atomic::{AtomicU8, Ordering};

pub const INDEX: &str = "geo/ipcity.bin";
const REC: u64 = 16;
const MAX_AGE_DAYS: u64 = 35;

static STATE: AtomicU8 = AtomicU8::new(0);

/// "aus" | "lädt" | "bereit" | "fehlt" für die Anzeige.
pub fn state() -> &'static str {
    match STATE.load(Ordering::Relaxed) {
        1 => "lädt",
        2 => "bereit",
        3 => "fehlt",
        _ => "aus",
    }
}

pub fn ready() -> bool {
    STATE.load(Ordering::Relaxed) == 2
}

/// Zerlegt eine CSV-Zeile (Felder können in Anführungszeichen stehen und Kommas enthalten).
pub fn split_csv(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut q = false;
    let mut it = line.trim_end_matches(['\r', '\n']).chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' if q && it.peek() == Some(&'"') => {
                cur.push('"');
                it.next();
            }
            '"' => q = !q,
            ',' if !q => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out
}

/// Eine Zeile der DB-IP-Datei: `ip_start,ip_end,continent,country,stateprov,city,latitude,longitude`.
/// Nur IPv4, nur Zeilen mit gültigem Ort.
pub fn parse_line(line: &str) -> Option<(u32, u32, i32, i32)> {
    let f = split_csv(line);
    if f.len() < 8 || f[0].contains(':') {
        return None;
    }
    let a: Ipv4Addr = f[0].trim().parse().ok()?;
    let b: Ipv4Addr = f[1].trim().parse().ok()?;
    let lat: f64 = f[6].trim().parse().ok()?;
    let lon: f64 = f[7].trim().parse().ok()?;
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) || (lat == 0.0 && lon == 0.0) {
        return None;
    }
    let (a, b) = (u32::from(a), u32::from(b));
    if b < a {
        return None;
    }
    Some((a, b, (lat * 10000.0).round() as i32, (lon * 10000.0).round() as i32))
}

/// Baut den Index aus den CSV-Zeilen. Nebeneinanderliegende Bereiche mit gleichem Ort werden
/// zusammengelegt. Unsortierte oder überlappende Zeilen werden übersprungen. Gibt die Satzzahl zurück.
pub fn build_index<R: BufRead, W: Write>(r: R, w: &mut W) -> std::io::Result<u64> {
    let mut n = 0u64;
    let mut cur: Option<(u32, u32, i32, i32)> = None;
    let mut last_end: Option<u32> = None;
    let put = |w: &mut W, t: (u32, u32, i32, i32)| -> std::io::Result<()> {
        w.write_all(&t.0.to_be_bytes())?;
        w.write_all(&t.1.to_be_bytes())?;
        w.write_all(&t.2.to_be_bytes())?;
        w.write_all(&t.3.to_be_bytes())
    };
    for line in r.lines() {
        let line = line?;
        let Some(t) = parse_line(&line) else { continue };
        if let Some(e) = last_end {
            if t.0 <= e {
                continue;
            }
        }
        last_end = Some(t.1);
        match cur {
            Some(c) if c.1.checked_add(1) == Some(t.0) && c.2 == t.2 && c.3 == t.3 => cur = Some((c.0, t.1, c.2, c.3)),
            Some(c) => {
                put(w, c)?;
                n += 1;
                cur = Some(t);
            }
            None => cur = Some(t),
        }
    }
    if let Some(c) = cur {
        put(w, c)?;
        n += 1;
    }
    Ok(n)
}

/// Sucht `ip` im Index (Binärsuche über Dateizugriffe). Ergebnis: Breite und Länge in Grad.
pub fn lookup_in<R: Read + Seek>(f: &mut R, len: u64, ip: u32) -> Option<(f32, f32)> {
    let n = len / REC;
    let (mut lo, mut hi) = (0u64, n);
    let mut buf = [0u8; 16];
    while lo < hi {
        let mid = (lo + hi) / 2;
        f.seek(SeekFrom::Start(mid * REC)).ok()?;
        f.read_exact(&mut buf).ok()?;
        let s = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]);
        let e = u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]);
        if ip < s {
            hi = mid;
        } else if ip > e {
            lo = mid + 1;
        } else {
            let lat = i32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]) as f32 / 10000.0;
            let lon = i32::from_be_bytes([buf[12], buf[13], buf[14], buf[15]]) as f32 / 10000.0;
            return Some((lat, lon));
        }
    }
    None
}

/// Ort einer öffentlichen IPv4-Adresse, auf `step` Grad gerundet (0,25 Grad sind etwa 28 km).
/// Private und reservierte Adressen haben keinen Ort.
pub fn locate(ip: Ipv4Addr, step: f32) -> Option<(f32, f32)> {
    if !ready() || ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified() || ip.is_broadcast() || ip.is_multicast() {
        return None;
    }
    let mut f = File::open(INDEX).ok()?;
    let len = f.metadata().ok()?.len();
    let (la, lo) = lookup_in(&mut f, len, u32::from(ip))?;
    let r = |x: f32| (x / step).round() * step;
    Some((r(la), r(lo)))
}

/// Jahr und Monat aus der Unix-Zeit (Tage seit 1970 in bürgerliches Datum).
pub fn year_month(secs: u64) -> (i64, u32) {
    let z = (secs / 86400) as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m as u32)
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn index_fresh() -> bool {
    std::fs::metadata(INDEX)
        .ok()
        .filter(|m| m.len() >= REC * 1000)
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.elapsed().ok())
        .map(|d| d.as_secs() < MAX_AGE_DAYS * 86400)
        .unwrap_or(false)
}

fn download_and_build(y: i64, m: u32) -> Result<u64, String> {
    let url = format!("https://download.db-ip.com/free/dbip-city-lite-{y}-{m:02}.csv.gz");
    let gz = "geo/dbip.csv.gz";
    // Weiterleitungen (bis 3) nur auf https; die Datei läuft stückweise auf die Platte.
    let mut cur = url.clone();
    let mut done = false;
    for _ in 0..=3 {
        let mut r = crate::http::Request::get(&cur);
        r.timeout = Duration::from_secs(900);
        r.max_body = 1_500_000_000;
        let mut f = std::io::BufWriter::new(File::create(gz).map_err(|e| e.to_string())?);
        let res = crate::http::send_stream(&r, None, &mut |b: &[u8]| {
            // Fehlerseiten nicht als Datei speichern: erst nach dem Kopf entscheidet der Status (siehe unten)
            f.write_all(b).map_err(|e| e.to_string())?;
            Ok(true)
        });
        let _ = f.flush();
        match res {
            Ok(h) if (200..300).contains(&h.status) => {
                done = true;
                break;
            }
            Ok(h) if (300..400).contains(&h.status) => {
                let loc = h.header("location").ok_or("Weiterleitung ohne Ziel")?.to_string();
                let next = crate::http::resolve_location(&cur, &loc)?;
                if !next.starts_with("https://") {
                    let _ = std::fs::remove_file(gz);
                    return Err("Weiterleitung nicht erlaubt".into());
                }
                cur = next;
            }
            _ => break,
        }
    }
    if !done {
        let _ = std::fs::remove_file(gz);
        return Err(format!("Download {y}-{m:02} fehlgeschlagen"));
    }
    // Entpacken im Programm (flate2, reines Rust): kein gzip-Programm noetig, auch unter Windows.
    let out = flate2::read::MultiGzDecoder::new(File::open(gz).map_err(|e| e.to_string())?);
    let tmp = format!("{INDEX}.tmp");
    let mut w = std::io::BufWriter::new(File::create(&tmp).map_err(|e| e.to_string())?);
    let n = build_index(BufReader::new(out), &mut w).map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())?;
    drop(w);
    let _ = std::fs::remove_file(gz);
    if n < 1000 {
        let _ = std::fs::remove_file(&tmp);
        return Err("Datei unbrauchbar (zu wenige Einträge)".into());
    }
    std::fs::rename(&tmp, INDEX).map_err(|e| e.to_string())?;
    Ok(n)
}

/// Sorgt für einen aktuellen Index (läuft im Hintergrund, blockiert nichts). Ohne Download bleibt die
/// Netz-Ansicht beim Ring. `LBRY_GEO=off` schaltet die Ortung ganz ab.
pub fn ensure() {
    if std::env::var("LBRY_GEO").map(|v| v.trim().eq_ignore_ascii_case("off")).unwrap_or(false) {
        return;
    }
    let _ = std::fs::create_dir_all("geo");
    if index_fresh() {
        STATE.store(2, Ordering::Relaxed);
        return;
    }
    let had_old = Path::new(INDEX).exists();
    if had_old {
        STATE.store(2, Ordering::Relaxed); // alter Index ist besser als keiner
    } else {
        STATE.store(1, Ordering::Relaxed);
    }
    let (y, m) = year_month(now_secs());
    let (py, pm) = if m == 1 { (y - 1, 12) } else { (y, m - 1) };
    for (yy, mm) in [(y, m), (py, pm)] {
        match download_and_build(yy, mm) {
            Ok(_) => {
                STATE.store(2, Ordering::Relaxed);
                return;
            }
            Err(e) => eprintln!("geoip: {e}"),
        }
    }
    if !had_old {
        STATE.store(3, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const CSV: &str = "1.0.0.0,1.0.0.255,OC,AU,Queensland,\"South Brisbane\",-27.4766,153.017\r\n\
1.0.1.0,1.0.3.255,AS,CN,Fujian,Fuzhou,26.0614,119.306\n\
2001:db8::,2001:db8::ffff,EU,DE,Hesse,Frankfurt,50.1,8.68\n\
5.9.0.0,5.9.255.255,EU,DE,Saxony,\"Falkenstein, Vogtland\",50.4779,12.3713\n\
5.10.0.0,5.10.0.255,EU,DE,Saxony,\"Falkenstein, Vogtland\",50.4779,12.3713\n\
5.10.1.0,5.10.1.255,EU,DE,Saxony,\"Falkenstein, Vogtland\",50.4779,12.3713\n\
5.10.0.128,5.10.0.200,EU,DE,x,y,1.0,1.0\n\
8.8.8.0,8.8.8.255,NA,US,California,Mountain View,37.386,-122.084\n\
9.9.9.0,9.9.9.255,NA,US,x,y,0,0\n";

    fn idx() -> Vec<u8> {
        let mut out = Vec::new();
        build_index(Cursor::new(CSV), &mut out).unwrap();
        out
    }

    fn find(ix: &[u8], ip: &str) -> Option<(f32, f32)> {
        let mut c = Cursor::new(ix.to_vec());
        lookup_in(&mut c, ix.len() as u64, u32::from(ip.parse::<Ipv4Addr>().unwrap()))
    }

    #[test]
    fn csv_mit_anfuehrungszeichen_und_komma() {
        let f = split_csv("a,\"b, c\",\"d\"\"e\",f\n");
        assert_eq!(f, vec!["a", "b, c", "d\"e", "f"]);
    }

    #[test]
    fn zeilen_ipv6_und_nullort_fliegen_raus() {
        assert!(parse_line("2001:db8::,2001:db8::ffff,EU,DE,Hesse,Frankfurt,50.1,8.68").is_none());
        assert!(parse_line("9.9.9.0,9.9.9.255,NA,US,x,y,0,0").is_none());
        assert!(parse_line("kaputt").is_none());
        let t = parse_line("8.8.8.0,8.8.8.255,NA,US,California,Mountain View,37.386,-122.084").unwrap();
        assert_eq!((t.2, t.3), (373860, -1220840));
    }

    #[test]
    fn index_sucht_richtig() {
        let ix = idx();
        // 5.9.0.0/16 und die beiden gleichen /24 dahinter bleiben getrennte Bereiche, aber 5.10.0.0 + 5.10.1.0 werden eins
        assert_eq!(ix.len() % 16, 0);
        let (la, lo) = find(&ix, "8.8.8.8").unwrap();
        assert!((la - 37.386).abs() < 0.001 && (lo + 122.084).abs() < 0.001);
        let (la, _) = find(&ix, "1.0.2.7").unwrap();
        assert!((la - 26.0614).abs() < 0.001);
        assert!(find(&ix, "1.0.0.7").unwrap().0 < 0.0); // Australien
        assert!(find(&ix, "5.10.1.200").is_some());
        assert!(find(&ix, "5.10.0.150").is_some());
        assert!(find(&ix, "7.7.7.7").is_none());
        assert!(find(&ix, "9.9.9.9").is_none());
        assert!(find(&ix, "0.0.0.1").is_none());
        assert!(find(&ix, "255.255.255.255").is_none());
    }

    #[test]
    fn gleiche_nachbarn_werden_zusammengelegt_und_ueberlappung_uebersprungen() {
        let ix = idx();
        // Sätze: AU, CN, ein Bereich für 5.9.0.0 bis 5.10.1.255 (Nachbarn mit gleichem Ort zusammengelegt), US.
        // Die überlappende Zeile bei 5.10.0.128 wird übersprungen.
        assert_eq!(ix.len() / 16, 4);
        let (la, _) = find(&ix, "5.10.0.150").unwrap();
        assert!((la - 50.4779).abs() < 0.001);
    }

    #[test]
    fn leerer_index_findet_nichts() {
        assert!(find(&[], "8.8.8.8").is_none());
    }

    #[test]
    fn jahr_monat() {
        assert_eq!(year_month(0), (1970, 1));
        assert_eq!(year_month(1_763_078_400), (2025, 11)); // 14.11.2025
        assert_eq!(year_month(1_793_000_000), (2026, 10));
        assert_eq!(year_month(951_782_400), (2000, 2)); // Schaltjahr
    }
}
