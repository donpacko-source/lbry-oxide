//! Tresor für die Wallet-Wörter: Passwort -> PBKDF2-HMAC-SHA512 -> AES-256-CTR + HMAC-SHA512
//! (erst verschlüsseln, dann authentifizieren). Nur std, keine fremden Bibliotheken.
//! Außerdem: Wörter erzeugen (BIP39, 12 Wörter) und Zufall aus /dev/urandom.
//!
//! Dateiformat (Text):
//!   blobex-vault-1
//!   rounds=<n>
//!   xpub=<öffentlicher Kontoschlüssel>     (kein Geheimnis, erlaubt Ansicht ohne Passwort)
//!   salt=<hex> / iv=<hex> / ct=<hex> / tag=<hex>
#![allow(dead_code)]

use crate::claim::{from_hex, sha256, to_hex};
use crate::lbrykeys::{hmac_sha512, pbkdf2_sha512_64};
use crate::words::WORDS;

pub const DEFAULT_ROUNDS: u32 = 300_000;
const MAGIC: &str = "blobex-vault-1";

// ------------------------------------------------------------------ Zufall
pub fn random_bytes(n: usize) -> Result<Vec<u8>, String> {
    let mut v = vec![0u8; n];
    // Unix: direkt vom Betriebssystem. Windows hat kein /dev/urandom, dort (und bei jedem Fehler)
    // nimmt die Funktion den kryptografisch sicheren Zufall der rand-Bibliothek, der vom System gespeist wird.
    #[cfg(unix)]
    {
        use std::io::Read;
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            if f.read_exact(&mut v).is_ok() {
                return Ok(v);
            }
        }
    }
    use rand::RngCore;
    rand::rng().fill_bytes(&mut v);
    Ok(v)
}

// ------------------------------------------------------------------ AES-256
fn xtime(a: u8) -> u8 {
    (a << 1) ^ if a & 0x80 != 0 { 0x1b } else { 0 }
}

fn make_sbox() -> [u8; 256] {
    let mut sbox = [0u8; 256];
    let (mut p, mut q) = (1u8, 1u8);
    loop {
        p = p ^ (p << 1) ^ if p & 0x80 != 0 { 0x1b } else { 0 };
        q ^= q << 1;
        q ^= q << 2;
        q ^= q << 4;
        if q & 0x80 != 0 {
            q ^= 0x09;
        }
        let x = q ^ q.rotate_left(1) ^ q.rotate_left(2) ^ q.rotate_left(3) ^ q.rotate_left(4);
        sbox[p as usize] = x ^ 0x63;
        if p == 1 {
            break;
        }
    }
    sbox[0] = 0x63;
    sbox
}

pub struct Aes256 {
    rk: [[u8; 16]; 15],
    sbox: [u8; 256],
}

impl Aes256 {
    pub fn new(key: &[u8; 32]) -> Aes256 {
        let sbox = make_sbox();
        let mut w = [[0u8; 4]; 60];
        for i in 0..8 {
            w[i].copy_from_slice(&key[i * 4..i * 4 + 4]);
        }
        let mut rcon = 1u8;
        for i in 8..60 {
            let mut t = w[i - 1];
            if i % 8 == 0 {
                t = [sbox[t[1] as usize] ^ rcon, sbox[t[2] as usize], sbox[t[3] as usize], sbox[t[0] as usize]];
                rcon = xtime(rcon);
            } else if i % 8 == 4 {
                t = [sbox[t[0] as usize], sbox[t[1] as usize], sbox[t[2] as usize], sbox[t[3] as usize]];
            }
            for j in 0..4 {
                w[i][j] = w[i - 8][j] ^ t[j];
            }
        }
        let mut rk = [[0u8; 16]; 15];
        for r in 0..15 {
            for c in 0..4 {
                rk[r][c * 4..c * 4 + 4].copy_from_slice(&w[r * 4 + c]);
            }
        }
        Aes256 { rk, sbox }
    }

    pub fn encrypt_block(&self, input: &[u8; 16]) -> [u8; 16] {
        encrypt_rounds(&self.rk, &self.sbox, input)
    }
}

/// Gemeinsamer Verschlüsselungsteil: `rk` hat Rundenzahl + 1 Rundenschlüssel (AES-128: 11, AES-256: 15).
fn encrypt_rounds(rk: &[[u8; 16]], sbox: &[u8; 256], input: &[u8; 16]) -> [u8; 16] {
    let rounds = rk.len() - 1;
    let mut s = *input;
    for i in 0..16 {
        s[i] ^= rk[0][i];
    }
    for round in 1..=rounds {
        for b in s.iter_mut() {
            *b = sbox[*b as usize];
        }
        // ShiftRows (Zeile r um r Spalten nach links)
        let o = s;
        for c in 0..4 {
            for r in 0..4 {
                s[r + 4 * c] = o[r + 4 * ((c + r) % 4)];
            }
        }
        if round != rounds {
            for c in 0..4 {
                let a = [s[4 * c], s[4 * c + 1], s[4 * c + 2], s[4 * c + 3]];
                s[4 * c] = xtime(a[0]) ^ (xtime(a[1]) ^ a[1]) ^ a[2] ^ a[3];
                s[4 * c + 1] = a[0] ^ xtime(a[1]) ^ (xtime(a[2]) ^ a[2]) ^ a[3];
                s[4 * c + 2] = a[0] ^ a[1] ^ xtime(a[2]) ^ (xtime(a[3]) ^ a[3]);
                s[4 * c + 3] = (xtime(a[0]) ^ a[0]) ^ a[1] ^ a[2] ^ xtime(a[3]);
            }
        }
        for i in 0..16 {
            s[i] ^= rk[round][i];
        }
    }
    s
}

/// AES-128 (für LBRY-Blobs, Betriebsart CBC siehe mkstream.rs).
pub struct Aes128 {
    rk: [[u8; 16]; 11],
    sbox: [u8; 256],
}

impl Aes128 {
    pub fn new(key: &[u8; 16]) -> Aes128 {
        let sbox = make_sbox();
        let mut w = [[0u8; 4]; 44];
        for i in 0..4 {
            w[i].copy_from_slice(&key[i * 4..i * 4 + 4]);
        }
        let mut rcon = 1u8;
        for i in 4..44 {
            let mut t = w[i - 1];
            if i % 4 == 0 {
                t = [sbox[t[1] as usize] ^ rcon, sbox[t[2] as usize], sbox[t[3] as usize], sbox[t[0] as usize]];
                rcon = xtime(rcon);
            }
            for j in 0..4 {
                w[i][j] = w[i - 4][j] ^ t[j];
            }
        }
        let mut rk = [[0u8; 16]; 11];
        for r in 0..11 {
            for c in 0..4 {
                rk[r][c * 4..c * 4 + 4].copy_from_slice(&w[r * 4 + c]);
            }
        }
        Aes128 { rk, sbox }
    }

    pub fn encrypt_block(&self, input: &[u8; 16]) -> [u8; 16] {
        encrypt_rounds(&self.rk, &self.sbox, input)
    }
}

/// AES-256 im Zählermodus; der Zähler ist der 128-Bit-Wert `iv`, hochgezählt als Big-Endian.
pub fn aes256_ctr(key: &[u8; 32], iv: &[u8; 16], data: &[u8]) -> Vec<u8> {
    let aes = Aes256::new(key);
    let mut ctr = *iv;
    let mut out = Vec::with_capacity(data.len());
    for chunk in data.chunks(16) {
        let ks = aes.encrypt_block(&ctr);
        for (i, b) in chunk.iter().enumerate() {
            out.push(b ^ ks[i]);
        }
        for i in (0..16).rev() {
            ctr[i] = ctr[i].wrapping_add(1);
            if ctr[i] != 0 {
                break;
            }
        }
    }
    out
}

/// Vergleich ohne frühen Abbruch.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut d = 0u8;
    for i in 0..a.len() {
        d |= a[i] ^ b[i];
    }
    d == 0
}

/// Überschreibt Geheimnisse im Speicher (best effort, vom Optimierer nicht wegoptimierbar).
pub fn wipe(v: &mut [u8]) {
    for b in v.iter_mut() {
        unsafe { std::ptr::write_volatile(b, 0) };
    }
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
}

pub fn wipe_string(s: String) {
    let mut b = s.into_bytes();
    wipe(&mut b);
}

// ------------------------------------------------------------------ Wörter erzeugen
pub fn mnemonic_from_entropy(entropy: &[u8; 16]) -> String {
    let cs = sha256(entropy)[0] >> 4; // 4 Prüfbits für 128 Bit
    let mut bits: Vec<bool> = Vec::with_capacity(132);
    for b in entropy {
        for i in (0..8).rev() {
            bits.push((b >> i) & 1 == 1);
        }
    }
    for i in (0..4).rev() {
        bits.push((cs >> i) & 1 == 1);
    }
    let mut words: Vec<&str> = Vec::new();
    for chunk in bits.chunks(11) {
        let mut idx = 0usize;
        for b in chunk {
            idx = (idx << 1) | *b as usize;
        }
        words.push(WORDS[idx]);
    }
    words.join(" ")
}

/// Neue 12 Wörter aus 128 Bit echtem Zufall.
pub fn generate_mnemonic() -> Result<String, String> {
    let r = random_bytes(16)?;
    let mut e = [0u8; 16];
    e.copy_from_slice(&r);
    let m = mnemonic_from_entropy(&e);
    wipe(&mut e);
    Ok(m)
}

// ------------------------------------------------------------------ Tresor
#[derive(Clone, Debug, PartialEq)]
pub struct Sealed {
    pub rounds: u32,
    pub xpub: String,
    pub salt: [u8; 16],
    pub iv: [u8; 16],
    pub ct: Vec<u8>,
    pub tag: [u8; 64],
}

fn tag_input(rounds: u32, salt: &[u8; 16], iv: &[u8; 16], ct: &[u8]) -> Vec<u8> {
    let mut d = MAGIC.as_bytes().to_vec();
    d.extend_from_slice(&rounds.to_be_bytes());
    d.extend_from_slice(salt);
    d.extend_from_slice(iv);
    d.extend_from_slice(ct);
    d
}

fn derive(pw: &str, salt: &[u8; 16], rounds: u32) -> ([u8; 32], [u8; 32]) {
    let dk = pbkdf2_sha512_64(pw.as_bytes(), salt, rounds);
    let mut e = [0u8; 32];
    let mut m = [0u8; 32];
    e.copy_from_slice(&dk[..32]);
    m.copy_from_slice(&dk[32..]);
    (e, m)
}

pub fn seal_with(pw: &str, phrase: &str, xpub: &str, rounds: u32, salt: [u8; 16], iv: [u8; 16]) -> Sealed {
    let (mut e, mut m) = derive(pw, &salt, rounds);
    let ct = aes256_ctr(&e, &iv, phrase.as_bytes());
    let tag = hmac_sha512(&m, &tag_input(rounds, &salt, &iv, &ct));
    wipe(&mut e);
    wipe(&mut m);
    Sealed { rounds, xpub: xpub.to_string(), salt, iv, ct, tag }
}

pub fn seal(pw: &str, phrase: &str, xpub: &str, rounds: u32) -> Result<Sealed, String> {
    let s = random_bytes(32)?;
    let mut salt = [0u8; 16];
    let mut iv = [0u8; 16];
    salt.copy_from_slice(&s[..16]);
    iv.copy_from_slice(&s[16..]);
    Ok(seal_with(pw, phrase, xpub, rounds, salt, iv))
}

/// Öffnet den Tresor. Bei falschem Passwort oder veränderter Datei: Fehler, ohne Klartext.
pub fn open(s: &Sealed, pw: &str) -> Result<String, String> {
    let (mut e, mut m) = derive(pw, &s.salt, s.rounds);
    let want = hmac_sha512(&m, &tag_input(s.rounds, &s.salt, &s.iv, &s.ct));
    wipe(&mut m);
    if !ct_eq(&want, &s.tag) {
        wipe(&mut e);
        return Err("falsches Passwort (oder Datei beschädigt)".into());
    }
    let mut pt = aes256_ctr(&e, &s.iv, &s.ct);
    wipe(&mut e);
    match String::from_utf8(pt.clone()) {
        Ok(t) => {
            wipe(&mut pt);
            Ok(t)
        }
        Err(_) => {
            wipe(&mut pt);
            Err("Inhalt unlesbar".into())
        }
    }
}

impl Sealed {
    pub fn to_text(&self) -> String {
        format!(
            "{MAGIC}\nrounds={}\nxpub={}\nsalt={}\niv={}\nct={}\ntag={}\n",
            self.rounds,
            self.xpub,
            to_hex(&self.salt),
            to_hex(&self.iv),
            to_hex(&self.ct),
            to_hex(&self.tag)
        )
    }

    pub fn from_text(t: &str) -> Result<Sealed, String> {
        let mut lines = t.lines();
        if lines.next() != Some(MAGIC) {
            return Err("unbekanntes Dateiformat".into());
        }
        let mut get = |key: &str| -> Result<String, String> {
            let l = lines.next().ok_or_else(|| format!("{key} fehlt"))?;
            l.strip_prefix(&format!("{key}=")).map(|v| v.trim().to_string()).ok_or_else(|| format!("{key} fehlt"))
        };
        let rounds: u32 = get("rounds")?.parse().map_err(|_| "rounds ungültig".to_string())?;
        if !(1000..=10_000_000).contains(&rounds) {
            return Err("rounds außerhalb des erlaubten Bereichs".into());
        }
        let xpub = get("xpub")?;
        let salt: [u8; 16] = from_hex(&get("salt")?)?.try_into().map_err(|_| "salt ungültig".to_string())?;
        let iv: [u8; 16] = from_hex(&get("iv")?)?.try_into().map_err(|_| "iv ungültig".to_string())?;
        let ct = from_hex(&get("ct")?)?;
        if ct.is_empty() || ct.len() > 1024 {
            return Err("ct ungültig".into());
        }
        let tag: [u8; 64] = from_hex(&get("tag")?)?.try_into().map_err(|_| "tag ungültig".to_string())?;
        Ok(Sealed { rounds, xpub, salt, iv, ct, tag })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn aes128_fips197() {
        let key: Vec<u8> = (0u8..16).collect();
        let pt: [u8; 16] = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff];
        let k: [u8; 16] = key.try_into().unwrap();
        assert_eq!(to_hex(&Aes128::new(&k).encrypt_block(&pt)), "69c4e0d86a7b0430d8cdb78070b4c55a");
    }

    #[test]
    fn aes256_fips197_und_nist_ctr() {
        // FIPS-197 C.3
        let key: [u8; 32] = std::array::from_fn(|i| i as u8);
        let pt: [u8; 16] = std::array::from_fn(|i| (i as u8) * 0x11);
        assert_eq!(to_hex(&Aes256::new(&key).encrypt_block(&pt)), "8ea2b7ca516745bfeafc49904b496089");
        // NIST SP 800-38A F.5.5 (CTR-AES256), erster Block
        let k2: [u8; 32] = from_hex("603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4").unwrap().try_into().unwrap();
        let iv: [u8; 16] = from_hex("f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff").unwrap().try_into().unwrap();
        let ct = aes256_ctr(&k2, &iv, &from_hex("6bc1bee22e409f96e93d7e117393172a").unwrap());
        assert_eq!(to_hex(&ct), "601ec313775789a5b7a7f504bbf3d228");
        // zweiter Block (Zähler +1) und umkehrbar
        let two = from_hex("6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e51").unwrap();
        let c2 = aes256_ctr(&k2, &iv, &two);
        assert_eq!(to_hex(&c2[16..]), "f443e3ca4d62b59aca84e990cacaf5c5");
        assert_eq!(aes256_ctr(&k2, &iv, &c2), two);
    }

    #[test]
    fn woerter_bip39_vektoren() {
        assert_eq!(WORDS.len(), 2048);
        assert_eq!(mnemonic_from_entropy(&[0u8; 16]), "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about");
        assert_eq!(mnemonic_from_entropy(&[0xffu8; 16]), "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong");
        assert_eq!(
            mnemonic_from_entropy(&[0x7f; 16]),
            "legal winner thank year wave sausage worth useful legal winner thank yellow"
        );
        let a = generate_mnemonic().unwrap();
        let b = generate_mnemonic().unwrap();
        assert_ne!(a, b);
        assert_eq!(a.split(' ').count(), 12);
        assert!(a.split(' ').all(|w| WORDS.contains(&w)));
    }

    const PHRASE: &str = "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";

    #[test]
    fn tresor_stimmt_mit_python_ueberein() {
        let salt: [u8; 16] = std::array::from_fn(|i| i as u8);
        let iv: [u8; 16] = std::array::from_fn(|i| 16 + i as u8);
        let s = seal_with("correct horse battery", PHRASE, "xpubX", 1000, salt, iv);
        assert_eq!(
            to_hex(&s.ct),
            "9f5ec32e2a934e9d2d8e71c16ce21c1be1faddb8f1d39866531fe65947933684fafe702d4e139abb808fd491462bf61fd4e7889f7192d720428a060cf0c4e6799a7df046189570980c1ccc782096ce8f102a223b1b78a36f95d4"
        );
        assert_eq!(
            to_hex(&s.tag),
            "3892de9baed70dac082be5480d05ad013269cdef201940b476953cb55883d694f6c5e8cd12926d4f00771d52e96231d29fe6241cf099052adeb87b300fa3b808"
        );
        assert_eq!(open(&s, "correct horse battery").unwrap(), PHRASE);
    }

    #[test]
    fn tresor_oeffnen_speichern_und_manipulation() {
        let s = seal("ein langes passwort", PHRASE, "xpubY", 2000).unwrap();
        let back = Sealed::from_text(&s.to_text()).unwrap();
        assert_eq!(back, s);
        assert_eq!(open(&back, "ein langes passwort").unwrap(), PHRASE);
        assert!(open(&back, "falsches passwort").is_err());
        assert!(open(&back, "").is_err());
        // jedes Byte der Datei ist geschützt: Chiffretext, Tag, Salz, IV, Runden
        let mut t = back.clone();
        t.ct[0] ^= 1;
        assert!(open(&t, "ein langes passwort").is_err());
        let mut t = back.clone();
        t.tag[10] ^= 1;
        assert!(open(&t, "ein langes passwort").is_err());
        let mut t = back.clone();
        t.iv[0] ^= 1;
        assert!(open(&t, "ein langes passwort").is_err());
        let mut t = back.clone();
        t.salt[0] ^= 1;
        assert!(open(&t, "ein langes passwort").is_err());
        let mut t = back.clone();
        t.rounds += 1;
        assert!(open(&t, "ein langes passwort").is_err());
        // zwei Tresore mit gleichem Inhalt unterscheiden sich (zufälliges Salz und IV)
        let s2 = seal("ein langes passwort", PHRASE, "xpubY", 2000).unwrap();
        assert_ne!(s.ct, s2.ct);
        assert_ne!(s.salt, s2.salt);
        // im Klartext der Datei stehen die Wörter nicht
        assert!(!s.to_text().contains("carbon"));
    }

    #[test]
    fn kaputte_dateien_werden_abgelehnt() {
        assert!(Sealed::from_text("").is_err());
        assert!(Sealed::from_text("blobex-vault-1\nrounds=5\n").is_err());
        let s = seal("pw", PHRASE, "x", 2000).unwrap();
        let bad = s.to_text().replace("rounds=2000", "rounds=1");
        assert!(Sealed::from_text(&bad).is_err());
        let bad = s.to_text().replace("blobex-vault-1", "anderes");
        assert!(Sealed::from_text(&bad).is_err());
        assert!(ct_eq(b"abc", b"abc") && !ct_eq(b"abc", b"abd") && !ct_eq(b"abc", b"ab"));
    }
}
