//! Alte Wallet-Dateien (LBRY Desktop / lbry-sdk) lesen und fremde Kanal-Schlüssel sicher ablegen.
//!
//! Zwei Arten von Kanal-Schlüsseln:
//!  * abgeleitet: Konto/2/n, stecken in den Wörtern (siehe `wallet_run`), hier nicht gespeichert.
//!  * alt: zufällig erzeugt, stehen in der Wallet-Datei je Konto unter `certificates` als PEM (dort immer unverschlüsselt).
//!
//! Alte Schlüssel liegen bei uns in `<wallet>.chankeys`, je Zeile: öffentlicher Schlüssel, iv, ct, tag (hex, Tabulator).
//! AES-256-CTR + HMAC-SHA512 (erst verschlüsseln, dann authentifizieren). Die beiden Schlüssel dafür kommen aus dem
//! Hauptschlüssel des Kontos: ohne die Wörter ist die Datei wertlos, ein Passwortwechsel ändert nichts an ihr.

use crate::claim::{from_hex, sha256d, to_hex};
use crate::lbrykeys::{hmac_sha512, public_from_private, Account};

// ------------------------------------------------------------------ PEM/DER
/// Ein DER-Element: (Kennung, Inhalt, Rest dahinter).
fn der(b: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&tag, r) = b.split_first()?;
    let (&l0, r) = r.split_first()?;
    let (len, r) = if l0 < 0x80 {
        (l0 as usize, r)
    } else {
        let n = (l0 & 0x7f) as usize;
        if n == 0 || n > 3 || r.len() < n {
            return None;
        }
        (r[..n].iter().fold(0usize, |a, x| a << 8 | *x as usize), &r[n..])
    };
    if r.len() < len {
        return None;
    }
    Some((tag, &r[..len], &r[len..]))
}

/// ECPrivateKey (RFC 5915): SEQUENCE { INTEGER 1, OCTET STRING Schlüssel, ... }
fn sec1(b: &[u8]) -> Option<[u8; 32]> {
    let (t, seq, _) = der(b)?;
    let (tv, ver, r) = der(seq)?;
    let (tk, key, _) = der(r)?;
    if t != 0x30 || tv != 2 || ver != [1] || tk != 4 || key.is_empty() || key.len() > 32 {
        return None;
    }
    let mut o = [0u8; 32];
    o[32 - key.len()..].copy_from_slice(key);
    Some(o)
}

/// PKCS#8: SEQUENCE { INTEGER 0, SEQUENCE { Verfahren }, OCTET STRING { ECPrivateKey } }
fn pkcs8(b: &[u8]) -> Option<[u8; 32]> {
    let (t, seq, _) = der(b)?;
    let (tv, _, r) = der(seq)?;
    let (ta, _, r) = der(r)?;
    let (tk, inner, _) = der(r)?;
    if t != 0x30 || tv != 2 || ta != 0x30 || tk != 4 {
        return None;
    }
    sec1(inner)
}

/// Privater Schlüssel aus einem PEM-Text ("EC PRIVATE KEY" oder "PRIVATE KEY"), nur Kurve secp256k1.
pub fn key_from_pem(pem: &str) -> Result<[u8; 32], String> {
    const OID: [u8; 7] = [0x06, 0x05, 0x2b, 0x81, 0x04, 0x00, 0x0a];
    let bad = || "Kanal-Schlüssel nicht lesbar".to_string();
    let p = pem.trim();
    if !p.starts_with("-----BEGIN") {
        return Err(bad());
    }
    // Es können Blöcke wie "EC PARAMETERS" davor stehen: den Block mit "PRIVATE KEY" nehmen.
    let mut b64 = String::new();
    let mut on = false;
    for l in p.lines().map(|l| l.trim()) {
        if l.starts_with("-----BEGIN") {
            on = l.contains("PRIVATE KEY") && !l.contains("ENCRYPTED");
        } else if l.starts_with("-----END") {
            if on {
                break;
            }
        } else if on {
            b64.push_str(l);
        }
    }
    let d = crate::claim::base64_decode(&b64).map_err(|_| bad())?;
    if !d.windows(OID.len()).any(|w| w == OID) {
        return Err(bad());
    }
    let k = sec1(&d).or_else(|| pkcs8(&d)).ok_or_else(bad)?;
    public_from_private(&k)?; // 0 und Werte über der Gruppenordnung abweisen
    Ok(k)
}

// ------------------------------------------------------------------ Wallet-Datei
/// `aes_decrypt` des lbry-sdk: base64(iv + AES-256-CBC, PKCS7), Schlüssel = doppeltes SHA-256 des Passworts.
pub fn sdk_decrypt(pw: &str, text: &str) -> Result<String, String> {
    use cbc::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
    let bad = || "Das Passwort der alten Wallet-Datei stimmt nicht (oder die Datei ist beschädigt)".to_string();
    let d = crate::claim::base64_decode(text.trim()).map_err(|_| bad())?;
    if d.len() < 32 || d.len() % 16 != 0 {
        return Err(bad());
    }
    let key = sha256d(pw.as_bytes());
    let dec = cbc::Decryptor::<aes::Aes256>::new_from_slices(&key, &d[..16]).map_err(|_| bad())?;
    let v = dec.decrypt_padded_vec_mut::<Pkcs7>(&d[16..]).map_err(|_| bad())?;
    String::from_utf8(v).map_err(|_| bad())
}

/// Ein Konto aus einer alten Wallet-Datei
#[derive(Default)]
pub struct OldAccount {
    pub phrase: String,
    pub name: String,
    /// Benutzt nur eine einzige Adresse (kommt bei sehr alten Wallets vor)
    pub single_address: bool,
}

/// Was in einer alten Wallet-Datei steht.
#[derive(Default)]
pub struct OldWallet {
    /// Alle Konten mit eigenen Wörtern, in der Reihenfolge der Datei
    pub accounts: Vec<OldAccount>,
    /// Alte Kanal-Schlüssel aller Konten
    pub keys: Vec<[u8; 32]>,
    /// Kanal-Schlüssel, die sich nicht lesen ließen
    pub bad_keys: usize,
}

/// Nur die alten Kanal-Schlüssel (dafür braucht es kein Passwort).
fn read_keys(accs: &[serde_json::Value], o: &mut OldWallet) {
    for a in accs {
        let Some(m) = a.get("certificates").and_then(|x| x.as_object()) else { continue };
        for v in m.values() {
            match v.as_str().map(key_from_pem) {
                Some(Ok(k)) => {
                    if !o.keys.contains(&k) {
                        o.keys.push(k)
                    }
                }
                _ => o.bad_keys += 1,
            }
        }
    }
}

fn accounts(text: &str) -> Result<Vec<serde_json::Value>, String> {
    let v: serde_json::Value = serde_json::from_str(text.trim()).map_err(|_| "Die Datei ist kein gültiges JSON".to_string())?;
    Ok(v.get("accounts").and_then(|x| x.as_array()).ok_or("In der Datei steht kein Konto (accounts)")?.clone())
}

pub fn read_keys_only(text: &str) -> Result<OldWallet, String> {
    let mut o = OldWallet::default();
    read_keys(&accounts(text)?, &mut o);
    Ok(o)
}

/// Ganze Wallet-Datei lesen. `old_pw` ist das Passwort der alten Datei (leer, wenn sie nicht verschlüsselt ist).
pub fn read_file(text: &str, old_pw: &str) -> Result<OldWallet, String> {
    let accs = accounts(text)?;
    let mut o = OldWallet::default();
    read_keys(&accs, &mut o);
    for a in &accs {
        let g = |k: &str| a.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
        let seed = g("seed");
        if seed.is_empty() {
            continue;
        }
        let words = if a.get("encrypted").and_then(|x| x.as_bool()).unwrap_or(false) {
            if old_pw.is_empty() {
                return Err("Die Wallet-Datei ist verschlüsselt. Trage unten auch das Passwort der alten Wallet ein.".into());
            }
            let w = sdk_decrypt(old_pw, &seed)?;
            // Ein falsches Passwort kann zufällig lesbaren Text ergeben: der öffentliche Schlüssel muss passen.
            let want = g("public_key");
            if !want.is_empty() && Account::from_phrase(&w).map(|x| x.xpub() != want).unwrap_or(true) {
                return Err("Das Passwort der alten Wallet-Datei stimmt nicht (oder die Datei ist beschädigt)".into());
            }
            w
        } else {
            seed
        };
        if o.accounts.iter().any(|x| x.phrase == words) {
            crate::vault::wipe_string(words);
            continue;
        }
        let single_address = a.get("address_generator").and_then(|x| x.get("name")).and_then(|x| x.as_str()) == Some("single-address");
        o.accounts.push(OldAccount { phrase: words, name: g("name"), single_address });
    }
    Ok(o)
}

// ------------------------------------------------------------------ Ablage
fn box_keys(acct: &Account) -> Result<([u8; 32], [u8; 64]), String> {
    let root = acct.root.private.ok_or("kein privater Schlüssel")?;
    let mut secret = root.to_vec();
    secret.extend_from_slice(&acct.root.chain);
    let e = hmac_sha512(&secret, b"lbry-node chankeys 1 enc");
    let m = hmac_sha512(&secret, b"lbry-node chankeys 1 mac");
    crate::vault::wipe(&mut secret);
    let mut k = [0u8; 32];
    k.copy_from_slice(&e[..32]);
    Ok((k, m))
}

fn tag(mac: &[u8; 64], public: &[u8], iv: &[u8], ct: &[u8]) -> [u8; 64] {
    hmac_sha512(mac, &[public, iv, ct].concat())
}

/// Eine Zeile für die Datei: `key` verschlüsselt für dieses Konto.
pub fn seal_line(acct: &Account, key: &[u8; 32]) -> Result<String, String> {
    let (ek, mk) = box_keys(acct)?;
    let public = public_from_private(key)?;
    let iv: [u8; 16] = crate::vault::random_bytes(16)?.try_into().map_err(|_| "Zufall".to_string())?;
    let ct = crate::vault::aes256_ctr(&ek, &iv, key);
    Ok(format!("{}\t{}\t{}\t{}\n", to_hex(&public), to_hex(&iv), to_hex(&ct), to_hex(&tag(&mk, &public, &iv, &ct))))
}

/// Sucht den Schlüssel zu `pubkey` (hex) im Dateitext. Ok(None) = nicht vorhanden.
pub fn open_key(acct: &Account, text: &str, pubkey: &str) -> Result<Option<[u8; 32]>, String> {
    for l in text.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() != 4 || f[0] != pubkey {
            continue;
        }
        let bad = || "Die Datei mit den alten Kanal-Schlüsseln ist beschädigt oder gehört zu einer anderen Wallet".to_string();
        let (ek, mk) = box_keys(acct)?;
        let (p, iv, ct, t) = (from_hex(f[0])?, from_hex(f[1])?, from_hex(f[2])?, from_hex(f[3])?);
        let iv: [u8; 16] = iv.try_into().map_err(|_| bad())?;
        if !crate::vault::ct_eq(&tag(&mk, &p, &iv, &ct), &t) {
            return Err(bad());
        }
        let k: [u8; 32] = crate::vault::aes256_ctr(&ek, &iv, &ct).try_into().map_err(|_| bad())?;
        if public_from_private(&k)?[..] != p[..] {
            return Err(bad());
        }
        return Ok(Some(k));
    }
    Ok(None)
}

/// Öffentliche Schlüssel (hex) aller abgelegten Kanal-Schlüssel.
pub fn known(text: &str) -> Vec<String> {
    text.lines().filter_map(|l| l.split('\t').next()).filter(|p| p.len() == 66).map(|p| p.to_string()).collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    // Öffentliche Testwerte aus lbry-sdk (tests/unit/wallet/test_account.py), kein echtes Wallet.
    const SEED: &str = "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";
    const ENC: &str = "MDAwMDAwMDAwMDAwMDAwMJ4e4W4pE6nQtPiD6MujNIQ7aFPhUBl63GwPziAgGNMBTMoaSjZfyyvw7ELMCqAYTWJ61aV7K4lmd2hR11g9dpdnnpCb9f9j3zLZHRv7+bIkZ//trah9AIkmrc/ZvNkC0Q==";
    const XPUB: &str = "xpub661MyMwAqRbcGWtPvbWh9sc2BCfw2cTeVDYF23o3N1t6UZ5wv3EMmDgp66FxHuDtWdft3B5eL5xQtyzAtkdmhhC95gjRjLzSTdkho95asu9";

    // Eigens für diesen Test erzeugte Schlüssel ohne Wert (mit OpenSSL/cryptography geschrieben).
    const PEM_SEC1: &str = "-----BEGIN EC PRIVATE KEY-----
MHQCAQEEIByX/ftj+40EZiSWE7sZEJZMPQUFciBk/VFbG6qWD9uYoAcGBSuBBAAK
oUQDQgAE17+oz2m6IRkKCbvfZeuLT9kl89bemUyxrol7AnYdTP0NpyarbhbWXN9d
sxYhDr3vSKeC2er4DJDbasSQ2AWoYA==
-----END EC PRIVATE KEY-----";
    const PEM_PKCS8: &str = "-----BEGIN PRIVATE KEY-----
MIGEAgEAMBAGByqGSM49AgEGBSuBBAAKBG0wawIBAQQgEOGm3x/6VEKfHIHYUW1u
ecf9by3yQV86t5SzTcgOQHShRANCAASirmFbtEbgZjMDp2vqXcPVmY2kD1smyUAb
Cm5M4Mq2Cjzg6auPFbIWD/na2I9ijwtJ/eciqI5AE7Yfm9jIpk5I
-----END PRIVATE KEY-----";
    const PEM_P256: &str = "-----BEGIN EC PRIVATE KEY-----
MHcCAQEEIGPxFhQ8OD7e5riJ578ks3FfCylsmI0P06mRZQy/NDhToAoGCCqGSM49
AwEHoUQDQgAE2kPUofbl/GLewR9JGragKlGiT8toeNDIJZMIfyRgy7wJRb2FiTec
1lD3J6PYK0W7iqKJ8gF3fUu5WbRz/cwQnA==
-----END EC PRIVATE KEY-----";
    const KEY1: &str = "1c97fdfb63fb8d0466249613bb1910964c3d0505722064fd515b1baa960fdb98";
    const KEY2: &str = "10e1a6df1ffa54429f1c81d8516d6e79c7fd6f2df2415f3ab794b34dc80e4074";

    pub(crate) fn wallet_json(enc: bool) -> String {
        serde_json::json!({"name":"x","version":1,"preferences":{},"accounts":[
            {"seed":"","private_key":"","public_key":"xpubleer","encrypted":false,"certificates":{}},
            {"seed": if enc {ENC} else {SEED},"encrypted":enc,"public_key":XPUB,"address_generator":{"name":"deterministic-chain"},
             "certificates":{"bAdr1":PEM_SEC1,"bAdr2":PEM_PKCS8,"bAdr3":"kaputt"}}]}).to_string()
    }

    #[test]
    fn pem_beide_formate() {
        assert_eq!(to_hex(&key_from_pem(PEM_SEC1).unwrap()), KEY1);
        assert_eq!(to_hex(&key_from_pem(PEM_PKCS8).unwrap()), KEY2);
        assert_eq!(to_hex(&key_from_pem(&PEM_SEC1.replace('\n', "\r\n")).unwrap()), KEY1);
        assert!(key_from_pem(PEM_P256).is_err(), "andere Kurve muss abgelehnt werden");
        for s in ["", "abc", "-----BEGIN EC PRIVATE KEY-----\nMAA=\n-----END EC PRIVATE KEY-----"] {
            assert!(key_from_pem(s).is_err());
        }
        // abgeschnittene Daten dürfen nie abstürzen
        let d = crate::claim::base64_decode(&PEM_SEC1.lines().filter(|l| !l.starts_with('-')).collect::<String>()).unwrap();
        for n in 0..d.len() {
            let _ = sec1(&d[..n]);
            let _ = pkcs8(&d[..n]);
        }
    }

    #[test]
    fn alte_datei_offen_und_verschluesselt() {
        assert_eq!(sdk_decrypt("password", ENC).unwrap(), SEED);
        assert!(sdk_decrypt("falsch", ENC).is_err());
        let a = read_file(&wallet_json(false), "").unwrap();
        let b = read_file(&wallet_json(true), "password").unwrap();
        for o in [&a, &b] {
            assert_eq!(o.accounts[0].phrase, SEED);
            assert_eq!((o.keys.len(), o.bad_keys, o.accounts.len()), (2, 1, 1));
        }
        assert!(read_file(&wallet_json(true), "").err().unwrap().contains("verschlüsselt"));
        for i in 0..600 {
            assert!(read_file(&wallet_json(true), &format!("falsch{i}")).is_err());
        }
        assert_eq!(read_keys_only(&wallet_json(true)).unwrap().keys.len(), 2);
        assert!(read_file("{}", "").is_err() && read_file("[]", "").is_err());
    }

    #[test]
    fn ablage_rundlauf_und_manipulation() {
        let acct = Account::from_phrase(SEED).unwrap();
        let k = key_from_pem(PEM_SEC1).unwrap();
        let p = to_hex(&public_from_private(&k).unwrap());
        let t = seal_line(&acct, &k).unwrap();
        assert!(!t.contains(KEY1));
        assert_eq!(known(&t), vec![p.clone()]);
        assert_eq!(open_key(&acct, &t, &p).unwrap(), Some(k));
        assert_eq!(open_key(&acct, "", &p).unwrap(), None);
        let other = Account::from_phrase("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").unwrap();
        assert!(open_key(&other, &t, &p).is_err());
        let mut f: Vec<String> = t.trim().split('\t').map(|s| s.to_string()).collect();
        let c = if f[2].starts_with('0') { "1" } else { "0" };
        f[2].replace_range(0..1, c);
        assert!(open_key(&acct, &f.join("\t"), &p).is_err());
    }
}
