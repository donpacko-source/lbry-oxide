#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Antwort auf `blob_data_payment_rate`. Das Protokoll kennt RATE_ACCEPTED, RATE_TOO_LOW (nur bei negativem Satz)
/// und RATE_UNSET. Ein echter lbrynet-Client erwartet RATE_ACCEPTED, sonst lehnt er den Peer ab und versucht es später neu.
const RATE_ACCEPTED: &str = "RATE_ACCEPTED";

fn is_zero_u64(n: &u64) -> bool {
    *n == 0
}

/// Eine Bestellung. lbrynet: Hash plus Satz als Zahl, nicht als Text.
#[derive(Debug, Serialize, Deserialize)]
pub struct BlobRequest {
    #[serde(default)]
    pub blob_data_payment_rate: f64,
    pub requested_blob: String,
}

/// Vorfrage: welche dieser Hashes liegen bei dir?
#[derive(Debug, Serialize, Deserialize)]
pub struct BlobAvailability {
    pub available_blobs: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IncomingBlob {
    pub blob_hash: String,
    #[serde(default)]
    pub length: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error: String,
}

/// Was auf dem Peer-Socket ankommt (ohne die Rohbytes).
#[derive(Debug)]
pub enum PeerMsg {
    RequestBlob(String),
    RequestBlobs(Vec<String>),
    /// Antwort. `length == 0` oder `error` nicht leer = dieser Peer hat ihn nicht.
    Incoming(IncomingBlob),
    Available(Vec<String>),
    /// Reflector-Handshake. Auf dem Peer-Socket ignorieren.
    Hello,
    Other,
}

#[derive(Debug, Serialize, Deserialize)]
struct WireRequest {
    #[serde(default)]
    requested_blob: String,
    #[serde(default)]
    requested_blobs: Vec<String>,
    #[serde(default)]
    version: i32,
}

#[derive(Debug, Serialize, Deserialize)]
struct WireIncoming {
    #[serde(default)]
    blob_hash: String,
    #[serde(default)]
    length: u64,
    /// Nur bei Fehler senden. lbrynet wertet schon das Vorhandensein des
    /// Feldes als Fehlerantwort (dann blob_hash = None).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    error: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct WireReply {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    available_blobs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    incoming_blob: Option<WireIncoming>,
    /// Akzeptiert String oder Zahl. lbrynet mischt beides.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "rate_any")]
    blob_data_payment_rate: Option<String>,
    /// Alte eigene Antwort, flach. Weiter lesen, nicht mehr schreiben.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    blob_hash: String,
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    length: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    error: String,
}

fn rate_any<'de, D>(de: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Option::<serde_json::Value>::deserialize(de)?;
    Ok(match v {
        Some(serde_json::Value::String(s)) => Some(s),
        Some(serde_json::Value::Number(n)) => Some(n.to_string()),
        _ => None,
    })
}

impl BlobRequest {
    pub fn new(hash: &str) -> Self {
        Self {
            blob_data_payment_rate: 0.0,
            requested_blob: hash.to_string(),
        }
    }

    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|e| e.to_string())
    }
}

impl IncomingBlob {
    pub fn from_len(hash: &str, length: u64) -> Self {
        Self {
            blob_hash: hash.to_string(),
            length,
            error: String::new(),
        }
    }

    pub fn missing(hash: &str) -> Self {
        Self {
            blob_hash: hash.to_string(),
            length: 0,
            error: "blob not found".to_string(),
        }
    }
}

pub fn encode_request(hash: &str) -> Result<Vec<u8>, String> {
    let line = BlobRequest::new(hash).to_json()?;
    Ok(line.into_bytes())
}

pub fn decode_request(bytes: &[u8]) -> Result<BlobRequest, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let text = text.trim();
    serde_json::from_str(text).map_err(|e| e.to_string())
}

/// JSON und direkt danach die Rohbytes. Kein Newline dazwischen:
/// ein `\n` würde sonst das erste Blob-Byte.
pub fn encode_blob_reply(hash: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = encode_blob_head(hash, data.len() as u64)?;
    out.extend_from_slice(data);
    Ok(out)
}

/// Nur der Kopf der Antwort. Direkt danach müssen genau `length` Rohbytes folgen.
pub fn encode_blob_head(hash: &str, length: u64) -> Result<Vec<u8>, String> {
    let reply = WireReply {
        available_blobs: vec![hash.to_string()],
        incoming_blob: Some(WireIncoming {
            blob_hash: hash.to_string(),
            length,
            error: String::new(),
        }),
        blob_data_payment_rate: Some(RATE_ACCEPTED.to_string()),
        blob_hash: String::new(),
        length: 0,
        error: String::new(),
    };
    serde_json::to_vec(&reply).map_err(|e| e.to_string())
}

pub fn encode_miss(hash: &str) -> Result<Vec<u8>, String> {
    let reply = WireReply {
        available_blobs: Vec::new(),
        incoming_blob: Some(WireIncoming {
            blob_hash: hash.to_string(),
            length: 0,
            error: "blob not found".to_string(),
        }),
        blob_data_payment_rate: Some(RATE_ACCEPTED.to_string()),
        blob_hash: String::new(),
        length: 0,
        error: String::new(),
    };
    serde_json::to_vec(&reply).map_err(|e| e.to_string())
}

pub fn encode_available(hashes: &[String]) -> Result<Vec<u8>, String> {
    let reply = WireReply {
        available_blobs: hashes.to_vec(),
        incoming_blob: None,
        blob_data_payment_rate: Some(RATE_ACCEPTED.to_string()),
        blob_hash: String::new(),
        length: 0,
        error: String::new(),
    };
    serde_json::to_vec(&reply).map_err(|e| e.to_string())
}

pub fn parse_value(v: &Value) -> Result<PeerMsg, String> {
    if let Some(obj) = v.as_object() {
        if obj.contains_key("version")
            && !obj.contains_key("requested_blob")
            && !obj.contains_key("incoming_blob")
        {
            return Ok(PeerMsg::Hello);
        }
    }
    let wire: WireReply = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
    if let Some(inc) = wire.incoming_blob {
        return Ok(PeerMsg::Incoming(IncomingBlob {
            blob_hash: inc.blob_hash,
            length: inc.length,
            error: inc.error,
        }));
    }
    if !wire.blob_hash.is_empty() {
        return Ok(PeerMsg::Incoming(IncomingBlob {
            blob_hash: wire.blob_hash,
            length: wire.length,
            error: wire.error,
        }));
    }
    let req: WireRequest = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
    if !req.requested_blob.is_empty() {
        return Ok(PeerMsg::RequestBlob(req.requested_blob));
    }
    if !req.requested_blobs.is_empty() {
        return Ok(PeerMsg::RequestBlobs(req.requested_blobs));
    }
    if !wire.available_blobs.is_empty() {
        return Ok(PeerMsg::Available(wire.available_blobs));
    }
    Ok(PeerMsg::Other)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PeerHello {
    pub version: i32,
}

impl PeerHello {
    pub fn v1() -> Self {
        Self { version: 1 }
    }

    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|e| e.to_string())
    }
}

pub fn encode_hello() -> Result<Vec<u8>, String> {
    let line = PeerHello::v1().to_json()?;
    Ok(line.into_bytes())
}

pub fn decode_hello(bytes: &[u8]) -> Result<PeerHello, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    serde_json::from_str(text.trim()).map_err(|e| e.to_string())
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SdBlobEntry {
    #[serde(default)]
    pub blob_hash: String,
    pub length: u64,
    pub blob_num: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub iv: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SdBlob {
    #[serde(default)]
    pub stream_name: String,
    #[serde(default)]
    pub stream_type: String,
    pub blobs: Vec<SdBlobEntry>,
    #[serde(default)]
    pub stream_hash: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub suggested_file_name: String,
}

impl SdBlob {
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|e| e.to_string())
    }
}

pub fn decode_sd(bytes: &[u8]) -> Result<SdBlob, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    serde_json::from_str(text.trim()).map_err(|e| e.to_string())
}

pub fn write_sd_file(name: &str, blob_hash: &str, length: u64) -> Result<String, String> {
    let sd = SdBlob {
        stream_name: name.to_string(),
        stream_type: "lbryfile".into(),
        stream_hash: blob_hash.to_string(),
        key: String::new(),
        suggested_file_name: String::new(),
        blobs: vec![SdBlobEntry {
            blob_hash: blob_hash.to_string(),
            length,
            blob_num: 0,
            iv: String::new(),
        }],
    };
    let _ = std::fs::create_dir_all("streams");
    let path = format!("streams/{}.sd.json", name);
    std::fs::write(&path, sd.to_json()?).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn publish_sd_as_blob(path: &str) -> Result<String, String> {
    let raw = std::fs::read(path).map_err(|e| e.to_string())?;
    let h = crate::blob::hash_hex(&raw);
    crate::shelf::store(&h, &raw, false).map_err(|e| e.to_string())?;
    Ok(h)
}

/// Datei in Stücke ≤ 2 MiB. Jedes Stück unter seinem SHA-384 nach blobs/.
/// SD-JSON listet sie, letzter Eintrag length 0. SD-Hash = SHA-384 dieser Bytes.
/// Klartext. key/iv fehlen. stream_hash ist unserer, nicht der von lbrynet.
pub fn split_file(path: &str) -> Result<String, String> {
    const MAX: usize = 2 * 1024 * 1024;
    let name = std::path::Path::new(path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("datei")
        .to_string();
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut entries = Vec::new();
    let mut num = 0u32;
    loop {
        let mut buf = vec![0u8; MAX];
        let mut n = 0;
        while n < MAX {
            match std::io::Read::read(&mut f, &mut buf[n..]) {
                Ok(0) => break,
                Ok(k) => n += k,
                Err(e) => return Err(e.to_string()),
            }
        }
        if n == 0 {
            break;
        }
        let piece = &buf[..n];
        let h = crate::blob::hash_hex(piece);
        crate::shelf::store(&h, piece, false).map_err(|e| e.to_string())?;
        crate::blobindex::added(&h, piece.len() as u64);
        entries.push(SdBlobEntry {
            blob_hash: h,
            length: n as u64,
            blob_num: num,
            iv: String::new(),
        });
        num += 1;
    }
    if entries.is_empty() {
        return Err("datei leer".to_string());
    }
    let piece_ids: String = entries.iter().map(|e| e.blob_hash.as_str()).collect();
    entries.push(SdBlobEntry {
        blob_hash: String::new(),
        length: 0,
        blob_num: num,
        iv: String::new(),
    });
    let sd = SdBlob {
        stream_name: name.clone(),
        stream_type: "lbryfile".into(),
        stream_hash: crate::blob::hash_hex(piece_ids.as_bytes()),
        key: String::new(),
        suggested_file_name: String::new(),
        blobs: entries,
    };
    let raw = sd.to_json()?;
    let sd_hash = crate::blob::hash_hex(raw.as_bytes());
    let _ = std::fs::create_dir_all("streams");
    std::fs::write(format!("streams/{name}.sd.json"), &raw).map_err(|e| e.to_string())?;
    crate::shelf::store(&sd_hash, raw.as_bytes(), false).map_err(|e| e.to_string())?;
    crate::blobindex::added(&sd_hash, raw.len() as u64);
    Ok(sd_hash)
}

/// Endung der Nebendatei, solange eine Datei noch zusammengesetzt wird
pub const PART: &str = ".part";

/// Setzt eine Datei aus ihren Blobs zusammen, jeden geprüft und entschlüsselt (`plain_blob`). Geschrieben wird Stück für Stück in eine
/// Nebendatei, die erst zum Schluss ihren Namen bekommt: Im Speicher liegt nie mehr als ein Blob, und etwas Halbes sieht nie fertig aus.
pub fn assemble_sd(sd_hash: &str, out_path: &str) -> Result<u64, String> {
    static NR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let sd_hash = sd_hash.trim();
    let raw = crate::shelf::read(sd_hash).map_err(|e| e.to_string())?;
    let sd = decode_sd(&raw)?;
    drop(raw);
    let mut entries: Vec<&SdBlobEntry> = sd.blobs.iter().filter(|e| e.length > 0 && !e.blob_hash.trim().is_empty()).collect();
    entries.sort_by_key(|e| e.blob_num);
    let out = std::path::Path::new(out_path);
    let dir = out.parent().unwrap_or(std::path::Path::new(""));
    let _ = std::fs::create_dir_all(dir);
    // Eigener kurzer Name: Der Name der Datei selbst kann schon so lang sein, wie das Dateisystem es zulässt
    let nr = NR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let part = dir.join(format!("{}-{}-{nr}{PART}", sd_hash.get(..8).unwrap_or(sd_hash), std::process::id()));
    let write = || -> Result<u64, String> {
        use std::io::Write;
        let mut f = std::fs::File::create(&part).map_err(|e| e.to_string())?;
        let mut n = 0;
        for e in entries {
            let plain = plain_blob(&sd, e)?;
            f.write_all(&plain).map_err(|e| e.to_string())?;
            n += plain.len() as u64;
        }
        Ok(n)
    };
    let r = write().and_then(|n| std::fs::rename(&part, out).map(|_| n).map_err(|e| e.to_string()));
    if r.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    r
}

/// Ein einzelner Blob eines Streams, geprüft (Länge, Hash) und entschlüsselt. Für das Abspielen während des Ladens.
pub fn plain_blob(sd: &SdBlob, entry: &SdBlobEntry) -> Result<Vec<u8>, String> {
    let key = decode_hex(&sd.key)?;
    if !key.is_empty() && key.len() != 16 && key.len() != 32 {
        return Err(format!("key {} Byte, braucht 16 oder 32", key.len()));
    }
    let part = crate::shelf::read(&entry.blob_hash).map_err(|err| err.to_string())?;
    if part.len() as u64 != entry.length {
        return Err(format!("länge {} != {}", part.len(), entry.length));
    }
    if crate::blob::hash_hex(&part) != entry.blob_hash.trim() {
        return Err("hash passt nicht".to_string());
    }
    if key.is_empty() {
        Ok(part)
    } else {
        let iv = decode_hex(&entry.iv)?;
        decrypt_piece(&part, &key, &iv)
    }
}

fn decode_hex(s: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(Vec::new());
    }
    if s.len() % 2 != 0 {
        return Err("hex ungerade".to_string());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}

/// AES-CBC, PKCS7. Schlüssel 16 oder 32 Byte, IV 16 Byte.
fn decrypt_piece(data: &[u8], key: &[u8], iv: &[u8]) -> Result<Vec<u8>, String> {
    if iv.len() != 16 {
        return Err(format!("iv {} Byte, braucht 16", iv.len()));
    }
    if data.is_empty() || data.len() % 16 != 0 {
        return Err("cipher nicht durch 16 teilbar".to_string());
    }
    match key.len() {
        16 => decrypt_aes128(data, key, iv),
        32 => decrypt_aes256(data, key, iv),
        n => Err(format!("key {n} Byte, braucht 16 oder 32")),
    }
}

fn decrypt_aes128(data: &[u8], key: &[u8], iv: &[u8]) -> Result<Vec<u8>, String> {
    use aes::Aes128;
    use cbc::Decryptor;
    use cbc::cipher::{BlockDecryptMut, KeyIvInit, block_padding::Pkcs7};
    let dec = Decryptor::<Aes128>::new_from_slices(key, iv).map_err(|e| e.to_string())?;
    let mut buf = data.to_vec();
    let plain = dec
        .decrypt_padded_mut::<Pkcs7>(&mut buf)
        .map_err(|e| format!("{e:?}"))?;
    Ok(plain.to_vec())
}

fn decrypt_aes256(data: &[u8], key: &[u8], iv: &[u8]) -> Result<Vec<u8>, String> {
    use aes::Aes256;
    use cbc::Decryptor;
    use cbc::cipher::{BlockDecryptMut, KeyIvInit, block_padding::Pkcs7};
    let dec = Decryptor::<Aes256>::new_from_slices(key, iv).map_err(|e| e.to_string())?;
    let mut buf = data.to_vec();
    let plain = dec
        .decrypt_padded_mut::<Pkcs7>(&mut buf)
        .map_err(|e| format!("{e:?}"))?;
    Ok(plain.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_wird_json() {
        let r = BlobRequest::new("abc");
        let s = r.to_json().expect("json");
        assert!(s.contains("requested_blob"));
        assert!(s.contains("abc"));
    }

    #[test]
    fn incoming_kopf() {
        let k = IncomingBlob::from_len("def", 42);
        assert_eq!(k.blob_hash, "def");
        assert_eq!(k.length, 42);
        let _ = BlobAvailability {
            available_blobs: vec!["def".into()],
        };
    }

    #[test]
    fn zeile_hin_und_zurueck() {
        let raw = encode_request("xyz").expect("enc");
        let r = decode_request(&raw).expect("dec");
        assert_eq!(r.requested_blob, "xyz");
    }

    #[test]
    fn hello_version_eins() {
        let raw = encode_hello().expect("enc");
        let h = decode_hello(&raw).expect("dec");
        assert_eq!(h.version, 1);
    }

    #[test]
    fn antwort_enthaelt_incoming_und_bytes() {
        let raw = encode_blob_reply("abc", b"xyz").expect("enc");
        // Die Antwort ist verschachteltes JSON, danach folgen die rohen Bytes: das Ende steht vor den 3 Datenbytes.
        let head = &raw[..raw.len() - 3];
        let v: serde_json::Value = serde_json::from_slice(head).expect("json");
        match parse_value(&v).unwrap() {
            PeerMsg::Incoming(k) => {
                assert_eq!(k.blob_hash, "abc");
                assert_eq!(k.length, 3);
            }
            _ => panic!("kein incoming"),
        }
        assert_eq!(&raw[raw.len() - 3..], b"xyz");
    }

    #[test]
    fn sd_wird_blob() {
        let p = write_sd_file("send.txt", "87367b4d", 35895).expect("sd");
        let h = publish_sd_as_blob(&p).expect("blob");
        assert_eq!(h.len(), 96);
    }

    #[test]
    fn sd_datei() {
        let p = write_sd_file("send_datei.txt", "87367b4d", 35895).expect("write");
        let raw = std::fs::read(&p).expect("read");
        let sd = decode_sd(&raw).expect("dec");
        assert_eq!(sd.stream_type, "lbryfile");
        assert_eq!(sd.blobs[0].length, 35895);
    }

    #[test]
    fn sd_hin_und_zurueck() {
        let sd = SdBlob {
            stream_name: "send.txt".into(),
            stream_type: "lbryfile".into(),
            stream_hash: "abc".into(),
            key: String::new(),
            suggested_file_name: String::new(),
            blobs: vec![SdBlobEntry {
                blob_hash: "87367b4d".into(),
                length: 35895,
                blob_num: 0,
                iv: String::new(),
            }],
        };
        let raw = sd.to_json().expect("enc");
        let back = decode_sd(raw.as_bytes()).expect("dec");
        assert_eq!(back.blobs[0].length, 35895);
    }

    /// Zusammensetzen: ungleich große Stücke in falscher Reihenfolge, und ein kaputtes Stück lässt die alte Datei stehen
    #[test]
    fn zusammensetzen_stueck_fuer_stueck() {
        let key = [7u8; 16];
        let mut klar = Vec::new();
        let mut blobs = Vec::new();
        for (i, len) in [5000usize, 16, 70_001].into_iter().enumerate() {
            let teil: Vec<u8> = (0..len).map(|n| (n * 31 + i * 7) as u8).collect();
            let iv = [i as u8 + 1; 16];
            let c = crate::mkstream::encrypt_blob(&key, &iv, &teil);
            let h = crate::blob::hash_hex(&c);
            crate::shelf::store(&h, &c, false).unwrap();
            blobs.insert(0, SdBlobEntry { blob_hash: h, length: c.len() as u64, blob_num: i as u32, iv: hex::encode(iv) });
            klar.extend(teil);
        }
        blobs.push(SdBlobEntry { blob_hash: String::new(), length: 0, blob_num: 3, iv: "00".repeat(16) });
        let mut sd = SdBlob { stream_name: "a.bin".into(), stream_type: "lbryfile".into(), stream_hash: String::new(), key: hex::encode(key), suggested_file_name: String::new(), blobs };
        let ablegen = |sd: &SdBlob| {
            let j = sd.to_json().unwrap();
            let h = crate::blob::hash_hex(j.as_bytes());
            crate::shelf::store(&h, j.as_bytes(), false).unwrap();
            h
        };
        let d = std::env::temp_dir().join(format!("zusammen_{}", std::process::id()));
        let ziel = d.join("ä".repeat(120)); // 240 Byte Name, für einen Anhang ist da kaum noch Platz
        let z = ziel.to_str().unwrap();
        assert_eq!(assemble_sd(&ablegen(&sd), z), Ok(klar.len() as u64));
        assert_eq!(std::fs::read(&ziel).unwrap(), klar);
        sd.blobs[1].length += 16;
        assert!(assemble_sd(&ablegen(&sd), z).is_err());
        assert_eq!(std::fs::read(&ziel).unwrap(), klar);
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1, "keine Nebendatei bleibt liegen");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
