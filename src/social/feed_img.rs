//! Bilder für Feed-Beiträge. Ein Beitrag trägt nur den SHA-256 des Bildes (und ist damit signiert); das Bild selbst
//! liegt in `feed/img/<hash>` und wird bei Bedarf von Nachbarn geholt: über das Protokoll `lbry-feed-img/1` auf dem
//! iroh-Endpunkt des Nodes (eine Anfrage `GET <hash>`, Antwort = die Bytes oder nichts). Kein LBC, keine Wallet.
//! Erlaubt sind JPEG, PNG und WebP (am Dateikopf erkannt, nie SVG/HTML). Die Oberfläche verkleinert vorher und gibt
//! das Bild als JPEG ab, dabei fallen Kamera-Metadaten (zum Beispiel der Aufnahmeort) weg.

use crate::claim::{sha256, to_hex};
use iroh::{
    endpoint::Connection,
    protocol::{AcceptError, ProtocolHandler},
    Endpoint, EndpointId,
};
use std::time::Duration;

pub const ALPN: &[u8] = b"lbry-feed-img/1";
pub const MAX_BYTES: usize = 1_000_000;
const DIR: &str = "feed/img";
/// Gesamtgröße des Bilderordners; darüber werden die ältesten Dateien gelöscht.
const MAX_TOTAL: u64 = 300 * 1024 * 1024;

fn is_hash(h: &str) -> bool {
    h.len() == 64 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn content_type(data: &[u8]) -> Option<&'static str> {
    match crate::pubthumb::kind(data)? {
        "jpg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

/// Bild ablegen (Hash wird aus den Bytes berechnet). Rückgabe: der Hash in Hex.
pub fn store(data: &[u8]) -> Result<String, String> {
    store_in(DIR, data)
}

fn store_in(dir: &str, data: &[u8]) -> Result<String, String> {
    if data.is_empty() {
        return Err("Leeres Bild".into());
    }
    if data.len() > MAX_BYTES {
        return Err(format!("Bild zu groß (höchstens {} KB)", MAX_BYTES / 1000));
    }
    content_type(data).ok_or("Nur JPEG, PNG oder WebP sind erlaubt")?;
    let h = to_hex(&sha256(data));
    std::fs::create_dir_all(dir).map_err(|e| format!("Ordner {dir}: {e}"))?;
    let fin = format!("{dir}/{h}");
    if !std::path::Path::new(&fin).exists() {
        let tmp = format!("{dir}/{h}.part");
        std::fs::write(&tmp, data).map_err(|e| format!("Schreiben (Platte voll?): {e}"))?;
        std::fs::rename(&tmp, &fin).map_err(|e| format!("Umbenennen: {e}"))?;
        prune_in(dir, MAX_TOTAL);
    }
    Ok(h)
}

/// Gespeichertes Bild lesen: (Bytes, Content-Type). Prüft Hash und Dateikopf.
pub fn read(hash: &str) -> Option<(Vec<u8>, &'static str)> {
    read_in(DIR, hash)
}

fn read_in(dir: &str, hash: &str) -> Option<(Vec<u8>, &'static str)> {
    if !is_hash(hash) {
        return None;
    }
    let data = std::fs::read(format!("{dir}/{hash}")).ok()?;
    if data.len() > MAX_BYTES || to_hex(&sha256(&data)) != hash {
        return None;
    }
    let ct = content_type(&data)?;
    Some((data, ct))
}

fn prune_in(dir: &str, max_total: u64) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut v: Vec<(std::time::SystemTime, u64, std::path::PathBuf)> = rd
        .flatten()
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            Some((m.modified().ok()?, m.len(), e.path()))
        })
        .collect();
    let mut total: u64 = v.iter().map(|x| x.1).sum();
    if total <= max_total {
        return;
    }
    v.sort();
    for (_, len, path) in v {
        if total <= max_total {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(len);
        }
    }
}

// ---------------------------------------------------------------- Protokoll

#[derive(Debug, Clone)]
pub struct ImgProto;

impl ProtocolHandler for ImgProto {
    async fn accept(&self, conn: Connection) -> Result<(), AcceptError> {
        // Mehrere Anfragen je Verbindung, aber nicht unbegrenzt
        for _ in 0..40 {
            let Ok((mut send, mut recv)) = conn.accept_bi().await else { break };
            let Ok(req) = recv.read_to_end(128).await else { break };
            let hash = String::from_utf8_lossy(&req).trim().strip_prefix("GET ").unwrap_or("").to_string();
            if let Some((data, _)) = read(&hash) {
                let _ = send.write_all(&data).await;
            }
            let _ = send.finish();
        }
        Ok(())
    }
}

/// Bild bei einem Nachbarn holen. Prüft Hash und Dateikopf, bevor es gespeichert wird.
async fn fetch_from(ep: &Endpoint, id: EndpointId, hash: &str) -> Option<Vec<u8>> {
    let conn = tokio::time::timeout(Duration::from_secs(8), ep.connect(id, ALPN)).await.ok()?.ok()?;
    let (mut send, mut recv) = conn.open_bi().await.ok()?;
    send.write_all(format!("GET {hash}").as_bytes()).await.ok()?;
    send.finish().ok()?;
    let data = tokio::time::timeout(Duration::from_secs(20), recv.read_to_end(MAX_BYTES + 1)).await.ok()?.ok()?;
    conn.close(0u32.into(), b"fertig");
    if data.is_empty() || data.len() > MAX_BYTES || to_hex(&sha256(&data)) != hash || content_type(&data).is_none() {
        return None;
    }
    Some(data)
}

/// Bild holen: erst von der Platte, sonst bei den Nachbarn (blockierend, höchstens etwa 25 Sekunden).
pub fn fetch(hash: &str) -> Option<(Vec<u8>, &'static str)> {
    if let Some(r) = read(hash) {
        return Some(r);
    }
    if !is_hash(hash) {
        return None;
    }
    let (ep, handle) = crate::feed_net::endpoint_and_handle()?;
    let peers = crate::feed_net::all_neighbors();
    if peers.is_empty() {
        return None;
    }
    let h = hash.to_string();
    let got = handle.block_on(async move {
        let mut set = tokio::task::JoinSet::new();
        for p in peers.into_iter().take(6) {
            let (ep, h) = (ep.clone(), h.clone());
            set.spawn(async move { fetch_from(&ep, p.parse().ok()?, &h).await });
        }
        while let Some(r) = set.join_next().await {
            if let Ok(Some(d)) = r {
                set.abort_all();
                return Some(d);
            }
        }
        None
    })?;
    store(&got).ok()?;
    read(hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpeg() -> Vec<u8> {
        let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0];
        v.extend((0..200u8).collect::<Vec<u8>>());
        v
    }

    fn tmp(n: &str) -> String {
        let d = std::env::temp_dir().join(format!("feedimg-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d.to_string_lossy().to_string()
    }

    #[test]
    fn ablegen_und_lesen() {
        let d = tmp("a");
        let h = store_in(&d, &jpeg()).unwrap();
        assert_eq!(h.len(), 64);
        assert_eq!(read_in(&d, &h).unwrap().1, "image/jpeg");
        // gleicher Inhalt = gleicher Hash
        assert_eq!(store_in(&d, &jpeg()).unwrap(), h);
        // Datei von Hand verändert -> wird nicht ausgeliefert
        std::fs::write(format!("{d}/{h}"), b"\xFF\xD8\xFFxxx").unwrap();
        assert!(read_in(&d, &h).is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn nur_bilder_und_grenzen() {
        let d = tmp("b");
        assert!(store_in(&d, b"<svg onload=alert(1)>").is_err());
        assert!(store_in(&d, b"GIF89a....").is_err());
        assert!(store_in(&d, b"").is_err());
        let mut big = jpeg();
        big.resize(MAX_BYTES + 1, 0);
        assert!(store_in(&d, &big).is_err());
        assert!(read_in(&d, "../../etc/passwd").is_none());
        assert!(!is_hash("zz"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn aufraeumen_loescht_aelteste() {
        let d = tmp("c");
        std::fs::create_dir_all(&d).unwrap();
        for i in 0..5u8 {
            std::fs::write(format!("{d}/f{i}"), vec![i; 1000]).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        prune_in(&d, 2500);
        let left: Vec<String> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        assert_eq!(left.len(), 2);
        assert!(left.contains(&"f4".to_string()));
        let _ = std::fs::remove_dir_all(&d);
    }
}
