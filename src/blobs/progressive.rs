//! Abspielen, während ein Stream noch geladen wird: reine Rechenhilfen (Größe, Blob-Lage, Bereichsanfragen).
//! Ein LBRY-Stream besteht aus Blobs mit höchstens 2 MiB verschlüsselter Größe. Jeder Blob außer dem letzten
//! enthält genau 2 097 151 Byte Klartext (AES-CBC mit PKCS7 füllt 2 MiB auf). Dadurch liegt jede Position
//! im Video eindeutig in einem Blob, ohne die davor gelesen zu haben.

/// Klartext eines vollen Blobs.
pub const PLAIN_FULL: u64 = 2_097_151;

/// Gesamtgröße des Videos. Der letzte Blob hat 1 bis 16 Byte Füllung. Eine passende Größenangabe aus dem
/// Claim wird genommen, sonst die obere Schranke (höchstens 15 Byte zu viel).
pub fn total_len(n_blobs: usize, last_enc_len: u64, hint: Option<u64>) -> u64 {
    if n_blobs == 0 || last_enc_len == 0 {
        return 0;
    }
    let base = (n_blobs as u64 - 1) * PLAIN_FULL;
    let lo = base + last_enc_len.saturating_sub(16);
    let hi = base + last_enc_len.saturating_sub(1);
    match hint {
        Some(h) if h >= lo && h <= hi => h,
        _ => hi,
    }
}

/// Blob-Nummer (0-basiert) und Versatz darin für eine Position im Klartext.
pub fn locate(pos: u64) -> (usize, usize) {
    ((pos / PLAIN_FULL) as usize, (pos % PLAIN_FULL) as usize)
}

/// "Range"-Kopf auswerten. Ergebnis: Anfang, Ende (einschließlich), ob Teilantwort. `Err`, wenn nicht erfüllbar.
pub fn parse_range(header: Option<&str>, total: u64) -> Result<(u64, u64, bool), ()> {
    if total == 0 {
        return Err(());
    }
    let (mut start, mut end, mut partial) = (0u64, total - 1, false);
    if let Some(spec) = header.and_then(|r| r.trim().strip_prefix("bytes=")) {
        let mut it = spec.splitn(2, '-');
        let a = it.next().unwrap_or("").trim();
        let b = it.next().unwrap_or("").trim();
        if a.is_empty() {
            if let Ok(n) = b.parse::<u64>() {
                start = total.saturating_sub(n);
                partial = true;
            }
        } else if let Ok(a) = a.parse::<u64>() {
            start = a;
            if let Ok(b) = b.parse::<u64>() {
                end = b.min(total - 1);
            }
            partial = true;
        }
    }
    if start >= total || start > end {
        return Err(());
    }
    Ok((start, end, partial))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groesse_und_lage() {
        // ein Blob: Größe 1000 verschlüsselt -> Klartext 984..=999
        assert_eq!(total_len(1, 1000, None), 999);
        assert_eq!(total_len(1, 1000, Some(990)), 990);
        assert_eq!(total_len(1, 1000, Some(5000)), 999); // unplausible Angabe wird verworfen
        assert_eq!(total_len(1, 1000, Some(10)), 999);
        // drei Blobs
        assert_eq!(total_len(3, 2_097_152, Some(3 * PLAIN_FULL)), 3 * PLAIN_FULL);
        assert_eq!(total_len(0, 10, None), 0);
        assert_eq!(locate(0), (0, 0));
        assert_eq!(locate(PLAIN_FULL - 1), (0, (PLAIN_FULL - 1) as usize));
        assert_eq!(locate(PLAIN_FULL), (1, 0));
        assert_eq!(locate(2 * PLAIN_FULL + 5), (2, 5));
    }

    #[test]
    fn bereichsanfragen() {
        assert_eq!(parse_range(None, 100), Ok((0, 99, false)));
        assert_eq!(parse_range(Some("bytes=0-"), 100), Ok((0, 99, true)));
        assert_eq!(parse_range(Some("bytes=10-19"), 100), Ok((10, 19, true)));
        assert_eq!(parse_range(Some("bytes=90-500"), 100), Ok((90, 99, true)));
        assert_eq!(parse_range(Some("bytes=-30"), 100), Ok((70, 99, true)));
        assert_eq!(parse_range(Some("bytes=100-"), 100), Err(()));
        assert_eq!(parse_range(Some("bytes=50-10"), 100), Err(()));
        assert_eq!(parse_range(None, 0), Err(()));
        assert_eq!(parse_range(Some("müll"), 10), Ok((0, 9, false)));
    }

    #[test]
    fn aufteilung_ueber_blobgrenzen() {
        // ein Bereich über die Grenze von Blob 0 zu Blob 1 wird in zwei Stücke geschnitten
        let total = 3 * PLAIN_FULL;
        let (s, e, _) = parse_range(Some(&format!("bytes={}-{}", PLAIN_FULL - 10, PLAIN_FULL + 9)), total).unwrap();
        let mut pos = s;
        let mut parts = Vec::new();
        while pos <= e {
            let (idx, off) = locate(pos);
            let take = (PLAIN_FULL - off as u64).min(e - pos + 1);
            parts.push((idx, off, take));
            pos += take;
        }
        assert_eq!(parts, vec![(0, (PLAIN_FULL - 10) as usize, 10), (1, 0, 10)]);
    }
}
