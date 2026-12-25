//! Datei -> LBRY-Stream (Blobs + Stream-Beschreibung/SD-Blob), wie lbry-sdk `StreamDescriptor.create_stream`.
//!
//! - Datei in Stücke zu höchstens 2 097 151 Byte
//! - je Stück zufälliger IV, AES-128-CBC mit PKCS7 und ein gemeinsamer zufälliger 16-Byte-Schlüssel
//! - Blob-Hash = SHA-384 des verschlüsselten Stücks, `length` = Länge des verschlüsselten Stücks
//! - SD-Blob: JSON mit sortierten Schlüsseln ("key": ", " und ": " wie Python), letzter Eintrag ohne blob_hash, length 0
//! - stream_hash und sd_hash genau nach lbry-sdk (siehe Tests gegen dessen Ausgabe)
#![allow(dead_code)]

use crate::claim::to_hex;
use crate::lbrykeys::sha384;
use crate::vault::{random_bytes, Aes128};
use std::io::Read;

pub const PLAIN_MAX: usize = 2 * 1024 * 1024 - 1;

/// Größter erlaubter SD-Blob. Größere lehnen `save_blob` und alle anderen Clients ab.
pub const SD_MAX: usize = 2 * 1024 * 1024;
/// Höchstzahl Daten-Blobs je Stream. Ein Eintrag im SD-Blob braucht etwa 195 Byte, dazu kommen Name und Schlüssel (bis etwa 1,5 KB);
/// mit 10 700 Blobs bleiben rund 8 KB Abstand zur Grenze (siehe Test). Das sind etwa 20,9 GiB.
pub const MAX_PART_BLOBS: usize = 10_700;
pub const MAX_PART_BYTES: u64 = MAX_PART_BLOBS as u64 * PLAIN_MAX as u64;

/// Teilt `total` Byte in Teile von höchstens `part` Byte. Die Teilgröße wird auf volle Blobs abgerundet (jeder Teil außer dem
/// letzten besteht dann nur aus vollen Blobs) und auf [1 Blob, MAX_PART_BYTES] begrenzt. Ergebnis: Länge je Teil.
pub fn plan_parts(total: u64, part: u64) -> Vec<u64> {
    let blob = PLAIN_MAX as u64;
    let part = (part.clamp(blob, MAX_PART_BYTES) / blob) * blob;
    let mut out = Vec::new();
    let mut left = total;
    while left > 0 {
        let n = left.min(part);
        out.push(n);
        left -= n;
    }
    out
}

/// Dateiname eines Teils (1-basiert): `name.001`, `name.002` … Aneinanderhängen in dieser Reihenfolge ergibt die Originaldatei.
pub fn part_name(base: &str, i: usize, n: usize) -> String {
    let w = if n >= 1000 { 4 } else { 3 };
    format!("{base}.{i:0w$}")
}

/// Vorschlag für die Beschreibung eines Teils beim Veröffentlichen.
pub fn part_hint(base: &str, i: usize, n: usize, total: u64, whole_sha384: &str) -> String {
    format!(
        "Teil {i} von {n} der Datei {base}. Gesamtgröße {total} Byte, SHA-384 der ganzen Datei {whole_sha384}. \
Zusammensetzen: alle Teile in der Reihenfolge der Endungen aneinanderhängen (Linux und Mac: cat {base}.* > {base}, Windows: copy /b {base}.001+{base}.002 {base}, jeden Teil angeben)."
    )
}

#[derive(Debug)]
pub struct Stream {
    /// SHA-384 der unverschlüsselten Datei (hex), kommt als `source.hash` in den Claim.
    pub file_hash: String,
    pub sd_hash: String,
    pub stream_hash: String,
    pub sd_json: Vec<u8>,
    /// Anzahl Daten-Blobs (ohne SD-Blob)
    pub blobs: usize,
    /// Größe der Datei in Byte
    pub size: u64,
    pub key: String,
    /// Hashes der Daten-Blobs in Reihenfolge
    pub blob_hashes: Vec<String>,
}

// ------------------------------------------------------------------ Dateiname bereinigen (wie lbry-sdk)
fn is_illegal(c: char) -> bool {
    matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
}

fn is_ws(c: char) -> bool {
    c == ' ' || c == '\t'
}

/// Nachbau von re.sub(RE_ILLEGAL_FILENAME_CHARS, '', s) aus lbry/stream/descriptor.py.
fn strip_illegal(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    let at_end = |j: usize| j == n || (j + 1 == n && c[j] == '\n');
    let mut out = String::new();
    let mut i = 0;
    while i < n {
        // 1) Folge unerlaubter Zeichen
        if is_illegal(c[i]) {
            while i < n && is_illegal(c[i]) {
                i += 1;
            }
            continue;
        }
        // 2) Steuerzeichen 0..31
        if (c[i] as u32) < 0x20 {
            while i < n && (c[i] as u32) < 0x20 {
                i += 1;
            }
            continue;
        }
        // 3) Punkte am Ende (mit Leerraum davor/danach)
        {
            let mut j = i;
            while j < n && is_ws(c[j]) {
                j += 1;
            }
            let d0 = j;
            while j < n && c[j] == '.' {
                j += 1;
            }
            if j > d0 {
                while j < n && is_ws(c[j]) {
                    j += 1;
                }
                if at_end(j) {
                    i = j;
                    continue;
                }
            }
        }
        // 4) Leerraum am Anfang oder am Ende
        if is_ws(c[i]) {
            let mut j = i;
            while j < n && is_ws(c[j]) {
                j += 1;
            }
            if i == 0 || at_end(j) {
                i = j;
                continue;
            }
        }
        // 5) verbotene Namen (ganze Zeichenfolge)
        if i == 0 {
            let whole: String = c.iter().collect();
            let w = whole.as_str();
            let bad = matches!(w, "CON" | "PRN" | "AUX" | "NUL")
                || (w.len() == 4 && (w.starts_with("COM") || w.starts_with("LPT")) && matches!(w.as_bytes()[3], b'1'..=b'9'));
            if bad {
                i = n;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

/// Python os.path.splitext (POSIX)
fn splitext(p: &str) -> (String, String) {
    let sep = p.rfind('/').map(|x| x as isize).unwrap_or(-1);
    let dot = p.rfind('.').map(|x| x as isize).unwrap_or(-1);
    if dot > sep {
        let bytes = p.as_bytes();
        let mut fi = sep + 1;
        while fi < dot {
            if bytes[fi as usize] != b'.' {
                return (p[..dot as usize].to_string(), p[dot as usize..].to_string());
            }
            fi += 1;
        }
    }
    (p.to_string(), String::new())
}

pub fn sanitize_file_name(dirty: &str) -> String {
    let (name, ext) = splitext(dirty);
    let mut name = strip_illegal(&name);
    let ext = strip_illegal(&ext);
    if name.is_empty() {
        name = "lbry_download".to_string();
    }
    if ext.chars().count() > 1 {
        name.push_str(&ext);
    }
    name
}

// ------------------------------------------------------------------ Verschlüsselung
/// AES-128-CBC mit PKCS7-Auffüllung.
pub fn encrypt_blob(key: &[u8; 16], iv: &[u8; 16], plain: &[u8]) -> Vec<u8> {
    let aes = Aes128::new(key);
    let pad = 16 - plain.len() % 16;
    let mut data = plain.to_vec();
    data.extend(std::iter::repeat(pad as u8).take(pad));
    let mut prev = *iv;
    let mut out = Vec::with_capacity(data.len());
    for chunk in data.chunks(16) {
        let mut b = [0u8; 16];
        for i in 0..16 {
            b[i] = chunk[i] ^ prev[i];
        }
        prev = aes.encrypt_block(&b);
        out.extend_from_slice(&prev);
    }
    out
}

fn hex_str(b: &[u8]) -> String {
    to_hex(b)
}

struct Entry {
    hash: Option<String>,
    num: usize,
    iv: String,
    length: usize,
}

fn stream_hash(hex_name: &str, key_hex: &str, hex_suggested: &str, entries: &[Entry]) -> String {
    let mut all = Vec::new();
    for e in entries {
        let mut h = Vec::new();
        if e.length != 0 {
            h.extend_from_slice(e.hash.as_deref().unwrap_or("").as_bytes());
        }
        h.extend_from_slice(e.num.to_string().as_bytes());
        h.extend_from_slice(e.iv.as_bytes());
        h.extend_from_slice(e.length.to_string().as_bytes());
        all.extend_from_slice(&sha384(&h));
    }
    let blobs_digest = sha384(&all);
    let mut x = Vec::new();
    x.extend_from_slice(hex_name.as_bytes());
    x.extend_from_slice(key_hex.as_bytes());
    x.extend_from_slice(hex_suggested.as_bytes());
    x.extend_from_slice(&blobs_digest);
    hex_str(&sha384(&x))
}

/// SD-Blob als JSON wie `json.dumps(..., sort_keys=True)`.
fn sd_json(hex_name: &str, key_hex: &str, hex_suggested: &str, sh: &str, entries: &[Entry]) -> Vec<u8> {
    let items: Vec<String> = entries
        .iter()
        .map(|e| match &e.hash {
            Some(h) if e.length != 0 => format!("{{\"blob_hash\": \"{}\", \"blob_num\": {}, \"iv\": \"{}\", \"length\": {}}}", h, e.num, e.iv, e.length),
            _ => format!("{{\"blob_num\": {}, \"iv\": \"{}\", \"length\": {}}}", e.num, e.iv, e.length),
        })
        .collect();
    format!(
        "{{\"blobs\": [{}], \"key\": \"{}\", \"stream_hash\": \"{}\", \"stream_name\": \"{}\", \"stream_type\": \"lbryfile\", \"suggested_file_name\": \"{}\"}}",
        items.join(", "),
        key_hex,
        sh,
        hex_name,
        hex_suggested
    )
    .into_bytes()
}

/// Liest bis zu `max` Byte (weniger nur am Dateiende).
fn read_full(r: &mut dyn Read, max: usize) -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; max];
    let mut n = 0;
    while n < max {
        match r.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(format!("Datei lesen: {e}")),
        }
    }
    buf.truncate(n);
    Ok(buf)
}

/// Baut den Stream. `sink(hash, bytes)` bekommt jeden Blob (zuerst die Daten-Blobs, am Ende den SD-Blob).
pub fn build(
    file_name: &str,
    reader: &mut dyn Read,
    key: [u8; 16],
    next_iv: &mut dyn FnMut() -> Result<[u8; 16], String>,
    sink: &mut dyn FnMut(&str, &[u8]) -> Result<(), String>,
) -> Result<Stream, String> {
    build_max(file_name, reader, key, next_iv, sink, MAX_PART_BLOBS)
}

/// Wie `build`, mit eigener Höchstzahl Blobs (die Prüfung greift, sobald ein Stream zu groß würde, nicht erst am Ende).
pub fn build_max(
    file_name: &str,
    reader: &mut dyn Read,
    key: [u8; 16],
    next_iv: &mut dyn FnMut() -> Result<[u8; 16], String>,
    sink: &mut dyn FnMut(&str, &[u8]) -> Result<(), String>,
    max_blobs: usize,
) -> Result<Stream, String> {
    let base = file_name.rsplit('/').next().unwrap_or(file_name);
    if base.is_empty() {
        return Err("Dateiname fehlt".into());
    }
    let hex_name = hex_str(base.as_bytes());
    let suggested = sanitize_file_name(base);
    let hex_suggested = hex_str(suggested.as_bytes());
    let key_hex = hex_str(&key);
    let mut entries: Vec<Entry> = Vec::new();
    let mut hashes = Vec::new();
    let mut size = 0u64;
    let mut fh = crate::lbrykeys::Sha384::new();
    loop {
        let plain = read_full(reader, PLAIN_MAX)?;
        if plain.is_empty() {
            break;
        }
        if entries.len() >= max_blobs {
            return Err(format!("Die Datei ist für einen einzelnen Stream zu groß (höchstens {max_blobs} Blobs, etwa {} GiB). Sie muss in Teile aufgeteilt werden.", (max_blobs as u64 * PLAIN_MAX as u64) >> 30));
        }
        size += plain.len() as u64;
        fh.update(&plain);
        let iv = next_iv()?;
        let enc = encrypt_blob(&key, &iv, &plain);
        let hash = hex_str(&sha384(&enc));
        sink(&hash, &enc)?;
        hashes.push(hash.clone());
        entries.push(Entry { hash: Some(hash), num: entries.len(), iv: hex_str(&iv), length: enc.len() });
    }
    if entries.is_empty() {
        return Err("Die Datei ist leer".into());
    }
    let n_data = entries.len();
    let tiv = next_iv()?;
    entries.push(Entry { hash: None, num: n_data, iv: hex_str(&tiv), length: 0 });
    let sh = stream_hash(&hex_name, &key_hex, &hex_suggested, &entries);
    let sd = sd_json(&hex_name, &key_hex, &hex_suggested, &sh, &entries);
    if sd.len() > SD_MAX {
        return Err("Die Stream-Beschreibung wäre größer als 2 MiB (Datei zu groß oder Name zu lang)".into());
    }
    let sd_hash = hex_str(&sha384(&sd));
    sink(&sd_hash, &sd)?;
    Ok(Stream { file_hash: hex_str(&fh.finish()), sd_hash, stream_hash: sh, sd_json: sd, blobs: n_data, size, key: key_hex, blob_hashes: hashes })
}

pub fn random_key() -> Result<[u8; 16], String> {
    let v = random_bytes(16)?;
    let mut k = [0u8; 16];
    k.copy_from_slice(&v);
    Ok(k)
}

pub fn random_iv() -> Result<[u8; 16], String> {
    random_key()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn pattern(n: usize) -> Vec<u8> {
        (0..n).map(|i| ((i * 7 + 3) & 0xff) as u8).collect()
    }

    pub fn ref_ivs() -> impl FnMut() -> Result<[u8; 16], String> {
        let mut i = 0u32;
        move || {
            let mut b = [0u8; 16];
            for j in 0..16 {
                b[j] = ((i * 16 + j as u32 + 0x40) & 0xff) as u8;
            }
            i += 1;
            Ok(b)
        }
    }

    #[test]
    fn dateinamen_wie_lbry_sdk() {
        let t = include_str!("sanitize_vectors.txt");
        let mut n = 0;
        for l in t.lines() {
            let (name, want) = l.split_once('\t').unwrap();
            let name = name.replace("<TAB>", "\t");
            assert_eq!(sanitize_file_name(&name), want, "Name {name:?}");
            n += 1;
        }
        assert!(n >= 30);
    }

    #[test]
    fn streams_stimmen_mit_lbry_sdk_ueberein() {
        let t = include_str!("mkstream_vectors.txt");
        let key: [u8; 16] = std::array::from_fn(|i| i as u8);
        let mut n = 0;
        for l in t.lines() {
            let f: Vec<&str> = l.splitn(5, '\t').collect();
            let (name, size, sd_hash, stream_hash, sd) = (f[0], f[1].parse::<usize>().unwrap(), f[2], f[3], f[4]);
            let data = pattern(size);
            let mut stored = std::collections::HashMap::new();
            let s = build(name, &mut &data[..], key, &mut ref_ivs(), &mut |h, b| {
                stored.insert(h.to_string(), b.to_vec());
                Ok(())
            })
            .unwrap();
            assert_eq!(String::from_utf8_lossy(&s.sd_json), sd, "SD {name}");
            assert_eq!(s.stream_hash, stream_hash, "stream_hash {name}");
            assert_eq!(s.sd_hash, sd_hash, "sd_hash {name}");
            assert_eq!(s.size, size as u64);
            assert_eq!(s.file_hash, to_hex(&sha384(&data)), "Dateihash {name}");
            // jedes Blob liegt unter seinem Hash
            for h in &s.blob_hashes {
                assert_eq!(&to_hex(&sha384(&stored[h])), h);
            }
            n += 1;
        }
        assert_eq!(n, 3);
    }

    #[test]
    fn teile_planen_und_benennen() {
        let b = PLAIN_MAX as u64;
        assert_eq!(plan_parts(10, 1000), vec![10]);
        assert_eq!(plan_parts(0, 1000), Vec::<u64>::new());
        // Teilgröße wird auf volle Blobs abgerundet und nie unter 1 Blob gesetzt
        assert_eq!(plan_parts(5 * b, 2 * b + 5), vec![2 * b, 2 * b, b]);
        assert_eq!(plan_parts(3 * b, 1), vec![b, b, b]);
        // nie über der Höchstgröße
        let p = plan_parts(3 * MAX_PART_BYTES + 7, u64::MAX);
        assert_eq!(p, vec![MAX_PART_BYTES, MAX_PART_BYTES, MAX_PART_BYTES, 7]);
        assert_eq!(p.iter().sum::<u64>(), 3 * MAX_PART_BYTES + 7);
        assert_eq!(part_name("modell.gguf", 1, 7), "modell.gguf.001");
        assert_eq!(part_name("x", 12, 1500), "x.0012");
        assert!(part_hint("a.bin", 2, 3, 99, "ab12").contains("Teil 2 von 3"));
    }

    #[test]
    fn hoechstgroesse_haelt_den_sd_blob_unter_2_mib() {
        // Schlechtester Fall: Name mit 255 Zeichen (doppelt als Hex), alle Einträge mit 5-stelliger Nummer und 7-stelliger Länge
        let name = "ä".repeat(120);
        let hex_name = hex_str(name.as_bytes());
        let entries: Vec<Entry> = (0..MAX_PART_BLOBS)
            .map(|i| Entry { hash: Some("ab".repeat(48)), num: 10_000 + i, iv: "cd".repeat(16), length: 2_097_152 })
            .collect();
        let sd = sd_json(&hex_name, &"ef".repeat(16), &hex_name, &"12".repeat(48), &entries);
        assert!(sd.len() + 8000 < SD_MAX, "SD-Blob {} Byte, Grenze {}", sd.len(), SD_MAX);
        // Ein Stück mehr als das Dreifache der Höchstzahl überschreitet die Grenze deutlich
        assert!(MAX_PART_BYTES > 20 * (1u64 << 30) && MAX_PART_BYTES < 21 * (1u64 << 30));
    }

    #[test]
    fn zu_grosse_streams_werden_frueh_abgelehnt() {
        let data = pattern(3 * PLAIN_MAX + 10); // 4 Blobs
        let mut ivs = ref_ivs();
        let mut seen = 0;
        let r = build_max("g.bin", &mut &data[..], [1u8; 16], &mut ivs, &mut |_, _| { seen += 1; Ok(()) }, 3);
        let e = r.unwrap_err();
        assert!(e.contains("zu groß") && e.contains("aufgeteilt"), "{e}");
        assert_eq!(seen, 3); // nach dem dritten Blob abgebrochen, der vierte wird gar nicht erst geschrieben
        let mut ivs = ref_ivs();
        assert!(build_max("g.bin", &mut &data[..], [1u8; 16], &mut ivs, &mut |_, _| Ok(()), 4).is_ok());
    }

    #[test]
    fn leere_datei_und_zufall() {
        let e = build("x.bin", &mut &b""[..], [0; 16], &mut ref_ivs(), &mut |_, _| Ok(())).unwrap_err();
        assert!(e.contains("leer"));
        // zufällige Schlüssel/IVs sind verschieden
        assert_ne!(random_key().unwrap(), random_key().unwrap());
        // Sink-Fehler wird weitergereicht
        assert!(build("x.bin", &mut &b"abc"[..], [0; 16], &mut ref_ivs(), &mut |_, _| Err("voll".into())).is_err());
    }
}
