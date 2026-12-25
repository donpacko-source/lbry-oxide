//! Eigene Vorschaubilder für Veröffentlichungen. Ein Claim kennt nur die Adresse eines Bildes, nicht das Bild selbst.
//! Der Node legt das Bild in `thumbs-pub/` und liefert es öffentlich unter `/t/<name>` aus (auch am Gast-Port, ohne Gast-Link),
//! damit Odysee und andere es laden können. Der Name ist ein Teil des SHA-256 des Bildes, gleiches Bild = gleiche Adresse.
//! Angenommen werden nur JPEG, PNG und WebP, erkannt am Dateikopf (nie SVG, nie HTML).

use crate::claim::sha256;

const DIR: &str = "thumbs-pub";
/// Größte Bilddatei in Bytes. Die Oberfläche verkleinert vorher auf höchstens 1280 Pixel Breite.
pub const MAX_BYTES: usize = 1_500_000;
/// Höchstens so viele Bilder bleiben liegen (ältere werden nicht gelöscht, es gibt dann einen Fehler).
const MAX_FILES: usize = 3000;

/// Dateiendung nach Dateikopf: "jpg", "png" oder "webp".
pub fn kind(data: &[u8]) -> Option<&'static str> {
    if data.len() >= 3 && data[..3] == [0xFF, 0xD8, 0xFF] {
        Some("jpg")
    } else if data.len() >= 8 && data[..8] == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
        Some("png")
    } else if data.len() >= 12 && &data[..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

fn content_type(ext: &str) -> &'static str {
    match ext {
        "jpg" => "image/jpeg",
        "png" => "image/png",
        _ => "image/webp",
    }
}

/// Erlaubter Dateiname: 32 Hex-Zeichen, Punkt, jpg/png/webp. Alles andere (auch `..` und `/`) ist ungültig.
pub fn valid_name(name: &str) -> bool {
    let Some((stem, ext)) = name.split_once('.') else { return false };
    stem.len() == 32 && stem.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) && matches!(ext, "jpg" | "png" | "webp")
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Speichert ein Bild und gibt den Dateinamen zurück (z. B. `3fa9….jpg`).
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
    let ext = kind(data).ok_or("Nur JPEG, PNG oder WebP sind erlaubt")?;
    let name = format!("{}.{ext}", hex(&sha256(data)[..16]));
    std::fs::create_dir_all(dir).map_err(|e| format!("Ordner {dir}: {e}"))?;
    let fin = format!("{dir}/{name}");
    if std::path::Path::new(&fin).exists() {
        return Ok(name);
    }
    if std::fs::read_dir(dir).map(|d| d.count()).unwrap_or(0) >= MAX_FILES {
        return Err("Zu viele Vorschaubilder im Ordner thumbs-pub, bitte alte löschen".into());
    }
    let tmp = format!("{dir}/{name}.part");
    std::fs::write(&tmp, data).map_err(|e| format!("Schreiben (Platte voll?): {e}"))?;
    std::fs::rename(&tmp, &fin).map_err(|e| format!("Umbenennen: {e}"))?;
    Ok(name)
}

/// Liest ein gespeichertes Bild: (Inhalt, Content-Type). None bei ungültigem Namen oder fehlender Datei.
pub fn read(name: &str) -> Option<(Vec<u8>, &'static str)> {
    read_in(DIR, name)
}

fn read_in(dir: &str, name: &str) -> Option<(Vec<u8>, &'static str)> {
    if !valid_name(name) {
        return None;
    }
    let data = std::fs::read(format!("{dir}/{name}")).ok()?;
    let ext = name.rsplit('.').next()?;
    // Inhalt muss zur Endung passen (Schutz, falls jemand Dateien von Hand hineinlegt)
    if kind(&data)? != ext {
        return None;
    }
    Some((data, content_type(ext)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> String {
        let d = std::env::temp_dir().join(format!("pubthumb-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d.to_string_lossy().to_string()
    }

    fn jpg(n: u8) -> Vec<u8> {
        let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0];
        v.extend((0..200).map(|i| (i as u8).wrapping_add(n)));
        v
    }

    #[test]
    fn erkennt_nur_bilder() {
        assert_eq!(kind(&jpg(0)), Some("jpg"));
        assert_eq!(kind(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2]), Some("png"));
        let mut w = b"RIFF\x10\x00\x00\x00WEBPVP8 ".to_vec();
        w.extend([0u8; 8]);
        assert_eq!(kind(&w), Some("webp"));
        assert_eq!(kind(b"<svg xmlns='http://www.w3.org/2000/svg'><script>alert(1)</script></svg>"), None);
        assert_eq!(kind(b"<html><script>"), None);
        assert_eq!(kind(b"GIF89a"), None);
        assert_eq!(kind(&[]), None);
        assert_eq!(kind(&[0xFF, 0xD8]), None);
    }

    #[test]
    fn namen_sind_streng() {
        let ok = format!("{}.jpg", "ab12".repeat(8));
        assert!(valid_name(&ok));
        assert!(valid_name(&format!("{}.webp", "0".repeat(32))));
        for bad in ["", "..", "../x.jpg", "a.jpg", &format!("{}.svg", "a".repeat(32)), &format!("{}.jpg", "A".repeat(32)), &format!("{}/x.jpg", "a".repeat(31)), &format!("{}.jpg.php", "a".repeat(32)), &format!("{}.JPG", "a".repeat(32)), &format!("{}.jpg", "g".repeat(32))] {
            assert!(!valid_name(bad), "{bad}");
        }
    }

    #[test]
    fn speichern_und_lesen() {
        let d = tmp("a");
        let a = jpg(1);
        let n = store_in(&d, &a).unwrap();
        assert!(valid_name(&n) && n.ends_with(".jpg"));
        assert_eq!(store_in(&d, &a).unwrap(), n, "gleiches Bild, gleiche Adresse");
        assert_ne!(store_in(&d, &jpg(2)).unwrap(), n);
        let (data, ct) = read_in(&d, &n).unwrap();
        assert_eq!((data, ct), (a, "image/jpeg"));
        assert!(read_in(&d, "../../etc/passwd").is_none());
        assert!(read_in(&d, &format!("{}.jpg", "0".repeat(32))).is_none(), "fehlt");
        assert_eq!(std::fs::read_dir(&d).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().ends_with(".part")).count(), 0);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn lehnt_ab() {
        let d = tmp("b");
        assert!(store_in(&d, b"").is_err());
        assert!(store_in(&d, b"<svg onload=alert(1)>").is_err());
        let mut big = jpg(0);
        big.resize(MAX_BYTES + 1, 7);
        assert!(store_in(&d, &big).is_err());
        let mut ok = jpg(0);
        ok.resize(MAX_BYTES, 7);
        assert!(store_in(&d, &ok).is_ok());
        // Datei mit falschem Inhalt unter gültigem Namen wird nicht ausgeliefert
        let name = format!("{}.png", "c".repeat(32));
        std::fs::write(format!("{d}/{name}"), b"<html>").unwrap();
        assert!(read_in(&d, &name).is_none());
        let _ = std::fs::remove_dir_all(&d);
    }
}
