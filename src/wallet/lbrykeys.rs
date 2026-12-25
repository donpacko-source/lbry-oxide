//! LBRY-Schlüsselableitung ohne fremde Bibliotheken: Wörter -> Startwert -> BIP32 -> Adressen.
//!
//! Schema des alten LBRY Desktop / lbry-sdk (geprüft gegen dessen Testwerte):
//!   Startwert = PBKDF2-HMAC-SHA512(normalisierte Wörter, Salz "lbryum", 2048 Runden, 64 Byte)
//!   Hauptschlüssel = BIP32-Master (HMAC-SHA512 mit "Bitcoin seed"), direkt das Konto
//!   Empfang m/0/i, Wechselgeld m/1/i, nicht gehärtet. Adresse = Base58Check(0x55 || HASH160(Pubkey)).
//!
//! Hinweis zur Sicherheit: Die Punktrechnung ist NICHT zeitkonstant. Das ist für das Ableiten von
//! Adressen auf dem eigenen Rechner unkritisch, für das Signieren gehört später eine geprüfte
//! Bibliothek her (ecdsa_sign ist gegen Python/cryptography kreuzgeprüft).
#![allow(dead_code)]

use crate::claim::{ripemd160, sha256, sha256d};

// ------------------------------------------------------------------ SHA-512, HMAC, PBKDF2
const K512: [u64; 80] = [
    0x428a2f98d728ae22, 0x7137449123ef65cd, 0xb5c0fbcfec4d3b2f, 0xe9b5dba58189dbbc, 0x3956c25bf348b538,
    0x59f111f1b605d019, 0x923f82a4af194f9b, 0xab1c5ed5da6d8118, 0xd807aa98a3030242, 0x12835b0145706fbe,
    0x243185be4ee4b28c, 0x550c7dc3d5ffb4e2, 0x72be5d74f27b896f, 0x80deb1fe3b1696b1, 0x9bdc06a725c71235,
    0xc19bf174cf692694, 0xe49b69c19ef14ad2, 0xefbe4786384f25e3, 0x0fc19dc68b8cd5b5, 0x240ca1cc77ac9c65,
    0x2de92c6f592b0275, 0x4a7484aa6ea6e483, 0x5cb0a9dcbd41fbd4, 0x76f988da831153b5, 0x983e5152ee66dfab,
    0xa831c66d2db43210, 0xb00327c898fb213f, 0xbf597fc7beef0ee4, 0xc6e00bf33da88fc2, 0xd5a79147930aa725,
    0x06ca6351e003826f, 0x142929670a0e6e70, 0x27b70a8546d22ffc, 0x2e1b21385c26c926, 0x4d2c6dfc5ac42aed,
    0x53380d139d95b3df, 0x650a73548baf63de, 0x766a0abb3c77b2a8, 0x81c2c92e47edaee6, 0x92722c851482353b,
    0xa2bfe8a14cf10364, 0xa81a664bbc423001, 0xc24b8b70d0f89791, 0xc76c51a30654be30, 0xd192e819d6ef5218,
    0xd69906245565a910, 0xf40e35855771202a, 0x106aa07032bbd1b8, 0x19a4c116b8d2d0c8, 0x1e376c085141ab53,
    0x2748774cdf8eeb99, 0x34b0bcb5e19b48a8, 0x391c0cb3c5c95a63, 0x4ed8aa4ae3418acb, 0x5b9cca4f7763e373,
    0x682e6ff3d6b2b8a3, 0x748f82ee5defb2fc, 0x78a5636f43172f60, 0x84c87814a1f0ab72, 0x8cc702081a6439ec,
    0x90befffa23631e28, 0xa4506cebde82bde9, 0xbef9a3f7b2c67915, 0xc67178f2e372532b, 0xca273eceea26619c,
    0xd186b8c721c0c207, 0xeada7dd6cde0eb1e, 0xf57d4f7fee6ed178, 0x06f067aa72176fba, 0x0a637dc5a2c898a6,
    0x113f9804bef90dae, 0x1b710b35131c471b, 0x28db77f523047d84, 0x32caab7b40c72493, 0x3c9ebe0a15c9bebc,
    0x431d67c49c100d4c, 0x4cc5d4becb3e42b6, 0x597f299cfc657e2a, 0x5fcb6fab3ad6faec, 0x6c44198c4a475817,
];

const IV512: [u64; 8] = [
    0x6a09e667f3bcc908, 0xbb67ae8584caa73b, 0x3c6ef372fe94f82b, 0xa54ff53a5f1d36f1,
    0x510e527fade682d1, 0x9b05688c2b3e6c1f, 0x1f83d9abfb41bd6b, 0x5be0cd19137e2179,
];

fn compress512(h: &mut [u64; 8], chunk: &[u8]) {
    let mut w = [0u64; 80];
    for i in 0..16 {
        w[i] = u64::from_be_bytes(chunk[i * 8..i * 8 + 8].try_into().unwrap());
    }
    for i in 16..80 {
        let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
        let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
        w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
    }
    let mut v = *h;
    for i in 0..80 {
        let s1 = v[4].rotate_right(14) ^ v[4].rotate_right(18) ^ v[4].rotate_right(41);
        let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
        let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K512[i]).wrapping_add(w[i]);
        let s0 = v[0].rotate_right(28) ^ v[0].rotate_right(34) ^ v[0].rotate_right(39);
        let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
        let t2 = s0.wrapping_add(maj);
        v[7] = v[6];
        v[6] = v[5];
        v[5] = v[4];
        v[4] = v[3].wrapping_add(t1);
        v[3] = v[2];
        v[2] = v[1];
        v[1] = v[0];
        v[0] = t1.wrapping_add(t2);
    }
    for i in 0..8 {
        h[i] = h[i].wrapping_add(v[i]);
    }
}

/// Schließt einen Hash ab: `state` nach vollen Blöcken, `tail` = Rest, `total_len` = Gesamtlänge in Byte.
fn finish512(mut state: [u64; 8], tail: &[u8], total_len: usize) -> [u8; 64] {
    let mut msg = tail.to_vec();
    msg.push(0x80);
    while msg.len() % 128 != 112 {
        msg.push(0);
    }
    msg.extend_from_slice(&((total_len as u128) * 8).to_be_bytes());
    for chunk in msg.chunks(128) {
        compress512(&mut state, chunk);
    }
    let mut out = [0u8; 64];
    for i in 0..8 {
        out[i * 8..i * 8 + 8].copy_from_slice(&state[i].to_be_bytes());
    }
    out
}

const IV384: [u64; 8] = [
    0xcbbb9d5dc1059ed8, 0x629a292a367cd507, 0x9159015a3070dd17, 0x152fecd8f70e5939,
    0x67332667ffc00b31, 0x8eb44a8768581511, 0xdb0c2e0d64f98fa7, 0x47b5481dbefa4fa4,
];

/// SHA-384: SHA-512 mit anderem Startwert, auf 48 Byte gekürzt.
pub fn sha384(data: &[u8]) -> [u8; 48] {
    let mut h = IV384;
    let full = data.len() / 128 * 128;
    for chunk in data[..full].chunks(128) {
        compress512(&mut h, chunk);
    }
    let out = finish512(h, &data[full..], data.len());
    let mut r = [0u8; 48];
    r.copy_from_slice(&out[..48]);
    r
}

/// SHA-384 in Stücken (für große Dateien, ohne alles im Speicher zu halten).
pub struct Sha384 {
    h: [u64; 8],
    buf: Vec<u8>,
    len: usize,
}

impl Sha384 {
    pub fn new() -> Sha384 {
        Sha384 { h: IV384, buf: Vec::with_capacity(256), len: 0 }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.len += data.len();
        let mut data = data;
        if !self.buf.is_empty() {
            let need = 128 - self.buf.len();
            let take = need.min(data.len());
            self.buf.extend_from_slice(&data[..take]);
            data = &data[take..];
            if self.buf.len() == 128 {
                compress512(&mut self.h, &self.buf);
                self.buf.clear();
            }
        }
        let full = data.len() / 128 * 128;
        for chunk in data[..full].chunks(128) {
            compress512(&mut self.h, chunk);
        }
        self.buf.extend_from_slice(&data[full..]);
    }

    pub fn finish(self) -> [u8; 48] {
        let out = finish512(self.h, &self.buf, self.len);
        let mut r = [0u8; 48];
        r.copy_from_slice(&out[..48]);
        r
    }
}

pub fn sha512(data: &[u8]) -> [u8; 64] {
    let mut h = IV512;
    let full = data.len() / 128 * 128;
    for chunk in data[..full].chunks(128) {
        compress512(&mut h, chunk);
    }
    finish512(h, &data[full..], data.len())
}

/// HMAC-SHA512 mit vorberechneten Zwischenzuständen (für viele Aufrufe mit demselben Schlüssel).
pub struct HmacKey {
    inner: [u64; 8],
    outer: [u64; 8],
}

impl HmacKey {
    pub fn new(key: &[u8]) -> HmacKey {
        let mut k = [0u8; 128];
        if key.len() > 128 {
            k[..64].copy_from_slice(&sha512(key));
        } else {
            k[..key.len()].copy_from_slice(key);
        }
        let ipad: Vec<u8> = k.iter().map(|b| b ^ 0x36).collect();
        let opad: Vec<u8> = k.iter().map(|b| b ^ 0x5c).collect();
        let (mut inner, mut outer) = (IV512, IV512);
        compress512(&mut inner, &ipad);
        compress512(&mut outer, &opad);
        HmacKey { inner, outer }
    }

    pub fn mac(&self, data: &[u8]) -> [u8; 64] {
        let full = data.len() / 128 * 128;
        let mut st = self.inner;
        for chunk in data[..full].chunks(128) {
            compress512(&mut st, chunk);
        }
        let ih = finish512(st, &data[full..], 128 + data.len());
        finish512(self.outer, &ih, 128 + 64)
    }
}

pub fn hmac_sha512(key: &[u8], data: &[u8]) -> [u8; 64] {
    HmacKey::new(key).mac(data)
}

/// PBKDF2-HMAC-SHA512, Ausgabe genau 64 Byte (ein Block).
pub fn pbkdf2_sha512_64(password: &[u8], salt: &[u8], rounds: u32) -> [u8; 64] {
    let key = HmacKey::new(password);
    let mut s = salt.to_vec();
    s.extend_from_slice(&1u32.to_be_bytes());
    let mut u = key.mac(&s);
    let mut t = u;
    for _ in 1..rounds {
        u = key.mac(&u);
        for i in 0..64 {
            t[i] ^= u[i];
        }
    }
    t
}

// ------------------------------------------------------------------ 256-Bit-Zahlen und secp256k1
type U = [u64; 4]; // klein-endian

const P: U = [0xFFFFFFFEFFFFFC2F, 0xFFFFFFFFFFFFFFFF, 0xFFFFFFFFFFFFFFFF, 0xFFFFFFFFFFFFFFFF];
const N: U = [0xBFD25E8CD0364141, 0xBAAEDCE6AF48A03B, 0xFFFFFFFFFFFFFFFE, 0xFFFFFFFFFFFFFFFF];
const GX: U = [0x59F2815B16F81798, 0x029BFCDB2DCE28D9, 0x55A06295CE870B07, 0x79BE667EF9DCBBAC];
const GY: U = [0x9C47D08FFB10D4B8, 0xFD17B448A6855419, 0x5DA4FBFC0E1108A8, 0x483ADA7726A3C465];
const ZERO: U = [0; 4];
const ONE: U = [1, 0, 0, 0];

fn cmp(a: &U, b: &U) -> std::cmp::Ordering {
    for i in (0..4).rev() {
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    std::cmp::Ordering::Equal
}

fn add_raw(a: &U, b: &U) -> (U, bool) {
    let mut r = [0u64; 4];
    let mut c = 0u128;
    for i in 0..4 {
        let s = a[i] as u128 + b[i] as u128 + c;
        r[i] = s as u64;
        c = s >> 64;
    }
    (r, c != 0)
}

fn sub_raw(a: &U, b: &U) -> (U, bool) {
    let mut r = [0u64; 4];
    let mut borrow = 0i128;
    for i in 0..4 {
        let d = a[i] as i128 - b[i] as i128 - borrow;
        if d < 0 {
            r[i] = (d + (1i128 << 64)) as u64;
            borrow = 1;
        } else {
            r[i] = d as u64;
            borrow = 0;
        }
    }
    (r, borrow != 0)
}

fn add_mod(a: &U, b: &U, m: &U) -> U {
    let (s, carry) = add_raw(a, b);
    if carry || cmp(&s, m) != std::cmp::Ordering::Less {
        sub_raw(&s, m).0
    } else {
        s
    }
}

fn sub_mod(a: &U, b: &U, m: &U) -> U {
    let (d, borrow) = sub_raw(a, b);
    if borrow {
        add_raw(&d, m).0
    } else {
        d
    }
}

fn mul_wide(a: &U, b: &U) -> [u64; 8] {
    let mut r = [0u64; 8];
    for i in 0..4 {
        let mut carry = 0u128;
        for j in 0..4 {
            let t = a[i] as u128 * b[j] as u128 + r[i + j] as u128 + carry;
            r[i + j] = t as u64;
            carry = t >> 64;
        }
        r[i + 4] = carry as u64;
    }
    r
}

/// Reduktion modulo P mit 2^256 = 0x1000003D1 (mod P).
fn reduce_p(w: [u64; 8]) -> U {
    const C: u128 = 0x1000003D1;
    let mut t = [0u64; 5];
    let mut carry = 0u128;
    for i in 0..4 {
        let s = w[i] as u128 + w[i + 4] as u128 * C + carry;
        t[i] = s as u64;
        carry = s >> 64;
    }
    t[4] = carry as u64;
    // t[4] * C zurück in die unteren 4 Limbs
    let mut r = [t[0], t[1], t[2], t[3]];
    let extra = t[4] as u128 * C;
    let mut c = extra;
    for limb in r.iter_mut() {
        let s = *limb as u128 + (c & 0xFFFF_FFFF_FFFF_FFFF);
        *limb = s as u64;
        c = (c >> 64) + (s >> 64);
    }
    if c != 0 {
        // Überlauf über 2^256: noch einmal 2^256 = C
        let mut cc = c * C;
        for limb in r.iter_mut() {
            let s = *limb as u128 + (cc & 0xFFFF_FFFF_FFFF_FFFF);
            *limb = s as u64;
            cc = (cc >> 64) + (s >> 64);
        }
    }
    while cmp(&r, &P) != std::cmp::Ordering::Less {
        r = sub_raw(&r, &P).0;
    }
    r
}

fn fmul(a: &U, b: &U) -> U {
    reduce_p(mul_wide(a, b))
}
fn fsq(a: &U) -> U {
    fmul(a, a)
}
fn fadd(a: &U, b: &U) -> U {
    add_mod(a, b, &P)
}
fn fsub(a: &U, b: &U) -> U {
    sub_mod(a, b, &P)
}

fn fpow(base: &U, exp: &U) -> U {
    let mut r = ONE;
    for i in (0..256).rev() {
        r = fsq(&r);
        if (exp[i / 64] >> (i % 64)) & 1 == 1 {
            r = fmul(&r, base);
        }
    }
    r
}

fn finv(a: &U) -> U {
    let e = sub_raw(&P, &[2, 0, 0, 0]).0;
    fpow(a, &e)
}

#[derive(Clone, Copy)]
struct Jac {
    x: U,
    y: U,
    z: U,
}

const INF: Jac = Jac { x: ONE, y: ONE, z: ZERO };

fn is_inf(p: &Jac) -> bool {
    p.z == ZERO
}

fn jdouble(p: &Jac) -> Jac {
    if is_inf(p) || p.y == ZERO {
        return INF;
    }
    let a = fsq(&p.x);
    let b = fsq(&p.y);
    let c = fsq(&b);
    let xb = fadd(&p.x, &b);
    let d0 = fsub(&fsub(&fsq(&xb), &a), &c);
    let d = fadd(&d0, &d0);
    let e = fadd(&fadd(&a, &a), &a);
    let f = fsq(&e);
    let x3 = fsub(&f, &fadd(&d, &d));
    let c8 = {
        let c2 = fadd(&c, &c);
        let c4 = fadd(&c2, &c2);
        fadd(&c4, &c4)
    };
    let y3 = fsub(&fmul(&e, &fsub(&d, &x3)), &c8);
    let yz = fmul(&p.y, &p.z);
    let z3 = fadd(&yz, &yz);
    Jac { x: x3, y: y3, z: z3 }
}

fn jadd(p: &Jac, q: &Jac) -> Jac {
    if is_inf(p) {
        return *q;
    }
    if is_inf(q) {
        return *p;
    }
    let z1z1 = fsq(&p.z);
    let z2z2 = fsq(&q.z);
    let u1 = fmul(&p.x, &z2z2);
    let u2 = fmul(&q.x, &z1z1);
    let s1 = fmul(&p.y, &fmul(&q.z, &z2z2));
    let s2 = fmul(&q.y, &fmul(&p.z, &z1z1));
    let h = fsub(&u2, &u1);
    let r = fsub(&s2, &s1);
    if h == ZERO {
        return if r == ZERO { jdouble(p) } else { INF };
    }
    let h2 = fsq(&h);
    let h3 = fmul(&h, &h2);
    let u1h2 = fmul(&u1, &h2);
    let x3 = fsub(&fsub(&fsq(&r), &h3), &fadd(&u1h2, &u1h2));
    let y3 = fsub(&fmul(&r, &fsub(&u1h2, &x3)), &fmul(&s1, &h3));
    let z3 = fmul(&h, &fmul(&p.z, &q.z));
    Jac { x: x3, y: y3, z: z3 }
}

fn jmul(k: &U, p: &Jac) -> Jac {
    let mut r = INF;
    for i in (0..256).rev() {
        r = jdouble(&r);
        if (k[i / 64] >> (i % 64)) & 1 == 1 {
            r = jadd(&r, p);
        }
    }
    r
}

fn to_affine(p: &Jac) -> Option<(U, U)> {
    if is_inf(p) {
        return None;
    }
    let zi = finv(&p.z);
    let zi2 = fsq(&zi);
    Some((fmul(&p.x, &zi2), fmul(&p.y, &fmul(&zi2, &zi))))
}

fn from_bytes(b: &[u8; 32]) -> U {
    let mut r = [0u64; 4];
    for i in 0..4 {
        r[3 - i] = u64::from_be_bytes(b[i * 8..i * 8 + 8].try_into().unwrap());
    }
    r
}

fn to_bytes(a: &U) -> [u8; 32] {
    let mut r = [0u8; 32];
    for i in 0..4 {
        r[i * 8..i * 8 + 8].copy_from_slice(&a[3 - i].to_be_bytes());
    }
    r
}

fn compress(pt: &(U, U)) -> [u8; 33] {
    let mut out = [0u8; 33];
    out[0] = 2 + (pt.1[0] & 1) as u8;
    out[1..].copy_from_slice(&to_bytes(&pt.0));
    out
}

fn decompress(b: &[u8; 33]) -> Result<(U, U), String> {
    if b[0] != 2 && b[0] != 3 {
        return Err("ungültiger öffentlicher Schlüssel".into());
    }
    let x = from_bytes(b[1..].try_into().unwrap());
    if cmp(&x, &P) != std::cmp::Ordering::Less {
        return Err("ungültiger öffentlicher Schlüssel".into());
    }
    let y2 = fadd(&fmul(&fsq(&x), &x), &[7, 0, 0, 0]);
    // P = 3 mod 4: sqrt(a) = a^((P+1)/4)
    let e = {
        let (s, _) = add_raw(&P, &ONE);
        [(s[0] >> 2) | (s[1] << 62), (s[1] >> 2) | (s[2] << 62), (s[2] >> 2) | (s[3] << 62), s[3] >> 2]
    };
    let mut y = fpow(&y2, &e);
    if fsq(&y) != y2 {
        return Err("Punkt liegt nicht auf der Kurve".into());
    }
    if (y[0] & 1) as u8 != b[0] - 2 {
        y = sub_raw(&P, &y).0;
    }
    Ok((x, y))
}

fn point_of(pt: &(U, U)) -> Jac {
    Jac { x: pt.0, y: pt.1, z: ONE }
}

/// Öffentlicher Schlüssel (33 Byte, komprimiert) zu einem privaten (32 Byte).
pub fn public_from_private(k: &[u8; 32]) -> Result<[u8; 33], String> {
    let kk = from_bytes(k);
    if kk == ZERO || cmp(&kk, &N) != std::cmp::Ordering::Less {
        return Err("ungültiger privater Schlüssel".into());
    }
    let g = Jac { x: GX, y: GY, z: ONE };
    to_affine(&jmul(&kk, &g)).map(|p| compress(&p)).ok_or_else(|| "Punkt im Unendlichen".to_string())
}


// ------------------------------------------------------------------ ECDSA (secp256k1, RFC 6979)
// Achtung: nicht zeitkonstant (siehe Kopf der Datei). Für ein kleines Betriebs-Wallet gedacht;
// für größere Beträge gehört hier später eine geprüfte Bibliothek hin.

fn reduce_generic(w: [u64; 8], m: &U) -> U {
    let mut r: U = ZERO;
    for bit in (0..512).rev() {
        let top = r[3] >> 63;
        r = [r[0] << 1, (r[1] << 1) | (r[0] >> 63), (r[2] << 1) | (r[1] >> 63), (r[3] << 1) | (r[2] >> 63)];
        r[0] |= (w[bit / 64] >> (bit % 64)) & 1;
        if top == 1 || cmp(&r, m) != std::cmp::Ordering::Less {
            r = sub_raw(&r, m).0;
        }
    }
    r
}

fn mulmod_n(a: &U, b: &U) -> U {
    reduce_generic(mul_wide(a, b), &N)
}

fn invmod_n(a: &U) -> U {
    let e = sub_raw(&N, &[2, 0, 0, 0]).0;
    let mut r = ONE;
    for i in (0..256).rev() {
        r = mulmod_n(&r, &r);
        if (e[i / 64] >> (i % 64)) & 1 == 1 {
            r = mulmod_n(&r, a);
        }
    }
    r
}

pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        k[..32].copy_from_slice(&sha256(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut inner: Vec<u8> = k.iter().map(|b| b ^ 0x36).collect();
    inner.extend_from_slice(data);
    let ih = sha256(&inner);
    let mut outer: Vec<u8> = k.iter().map(|b| b ^ 0x5c).collect();
    outer.extend_from_slice(&ih);
    sha256(&outer)
}

/// Deterministischer Nonce nach RFC 6979 (HMAC-SHA256).
fn rfc6979_k(x: &[u8; 32], h1: &[u8; 32], extra_round: u32) -> U {
    let h1o = to_bytes(&{
        let z = from_bytes(h1);
        if cmp(&z, &N) != std::cmp::Ordering::Less { sub_raw(&z, &N).0 } else { z }
    });
    let mut v = [1u8; 32];
    let mut k = [0u8; 32];
    for sep in [0u8, 1u8] {
        let mut d = v.to_vec();
        d.push(sep);
        d.extend_from_slice(x);
        d.extend_from_slice(&h1o);
        k = hmac_sha256(&k, &d);
        v = hmac_sha256(&k, &v);
    }
    let mut skip = extra_round;
    loop {
        v = hmac_sha256(&k, &v);
        let cand = from_bytes(&v);
        if cand != ZERO && cmp(&cand, &N) == std::cmp::Ordering::Less {
            if skip == 0 {
                return cand;
            }
            skip -= 1;
        }
        let mut d = v.to_vec();
        d.push(0);
        k = hmac_sha256(&k, &d);
        v = hmac_sha256(&k, &v);
    }
}

fn der_int(v: &U) -> Vec<u8> {
    let b = to_bytes(v);
    let mut i = 0;
    while i < 31 && b[i] == 0 {
        i += 1;
    }
    let mut out = b[i..].to_vec();
    if out[0] & 0x80 != 0 {
        out.insert(0, 0);
    }
    let mut r = vec![0x02, out.len() as u8];
    r.extend(out);
    r
}

/// Signiert einen 32-Byte-Hash. Gibt die DER-Signatur zurück (niedriges S, wie von Knoten verlangt).
pub fn ecdsa_sign(private: &[u8; 32], hash: &[u8; 32]) -> Result<Vec<u8>, String> {
    let d = from_bytes(private);
    if d == ZERO || cmp(&d, &N) != std::cmp::Ordering::Less {
        return Err("ungültiger privater Schlüssel".into());
    }
    let z = {
        let z = from_bytes(hash);
        if cmp(&z, &N) != std::cmp::Ordering::Less { sub_raw(&z, &N).0 } else { z }
    };
    let g = Jac { x: GX, y: GY, z: ONE };
    for round in 0..8 {
        let k = rfc6979_k(private, hash, round);
        let rp = to_affine(&jmul(&k, &g)).ok_or_else(|| "Nonce ungültig".to_string())?;
        let mut r = rp.0;
        if cmp(&r, &N) != std::cmp::Ordering::Less {
            r = sub_raw(&r, &N).0;
        }
        if r == ZERO {
            continue;
        }
        let s0 = mulmod_n(&invmod_n(&k), &add_mod(&z, &mulmod_n(&r, &d), &N));
        if s0 == ZERO {
            continue;
        }
        // niedriges S: s <= N/2
        let half = [(N[0] >> 1) | (N[1] << 63), (N[1] >> 1) | (N[2] << 63), (N[2] >> 1) | (N[3] << 63), N[3] >> 1];
        let s = if cmp(&s0, &half) == std::cmp::Ordering::Greater { sub_raw(&N, &s0).0 } else { s0 };
        let (ri, si) = (der_int(&r), der_int(&s));
        let mut sig = vec![0x30, (ri.len() + si.len()) as u8];
        sig.extend(ri);
        sig.extend(si);
        return Ok(sig);
    }
    Err("keine Signatur möglich".into())
}

fn parse_der(sig: &[u8]) -> Option<(U, U)> {
    if sig.len() < 8 || sig[0] != 0x30 || sig[1] as usize != sig.len() - 2 || sig[2] != 0x02 {
        return None;
    }
    let rl = sig[3] as usize;
    if 4 + rl + 2 > sig.len() || sig[4 + rl] != 0x02 {
        return None;
    }
    let sl = sig[5 + rl] as usize;
    if 6 + rl + sl != sig.len() || rl == 0 || rl > 33 || sl == 0 || sl > 33 {
        return None;
    }
    let num = |b: &[u8]| -> Option<U> {
        let b = if b.len() == 33 && b[0] == 0 { &b[1..] } else { b };
        if b.len() > 32 {
            return None;
        }
        let mut a = [0u8; 32];
        a[32 - b.len()..].copy_from_slice(b);
        Some(from_bytes(&a))
    };
    Some((num(&sig[4..4 + rl])?, num(&sig[6 + rl..])?))
}

/// Signatur im kompakten Format r||s (64 Byte), wie es das lbry-sdk für Claim-Signaturen verwendet.
pub fn ecdsa_sign_compact(private: &[u8; 32], hash: &[u8; 32]) -> Result<[u8; 64], String> {
    let der = ecdsa_sign(private, hash)?;
    let (r, s) = parse_der(&der).ok_or("Signatur nicht lesbar")?;
    let mut out = [0u8; 64];
    out[..32].copy_from_slice(&to_bytes(&r));
    out[32..].copy_from_slice(&to_bytes(&s));
    Ok(out)
}

fn der_from_compact(sig: &[u8; 64]) -> Vec<u8> {
    fn int(b: &[u8]) -> Vec<u8> {
        let mut i = 0;
        while i + 1 < b.len() && b[i] == 0 {
            i += 1;
        }
        let mut v = Vec::new();
        if b[i] & 0x80 != 0 {
            v.push(0);
        }
        v.extend_from_slice(&b[i..]);
        let mut o = vec![0x02, v.len() as u8];
        o.extend_from_slice(&v);
        o
    }
    let (r, s) = (int(&sig[..32]), int(&sig[32..]));
    let mut o = vec![0x30, (r.len() + s.len()) as u8];
    o.extend_from_slice(&r);
    o.extend_from_slice(&s);
    o
}

pub fn ecdsa_verify_compact(public: &[u8; 33], hash: &[u8; 32], sig: &[u8; 64]) -> bool {
    ecdsa_verify(public, hash, &der_from_compact(sig))
}

/// Prüft eine DER-Signatur über einen 32-Byte-Hash.
pub fn ecdsa_verify(public: &[u8; 33], hash: &[u8; 32], der: &[u8]) -> bool {
    let Some((r, s)) = parse_der(der) else { return false };
    let lt = |a: &U| cmp(a, &N) == std::cmp::Ordering::Less && *a != ZERO;
    if !lt(&r) || !lt(&s) {
        return false;
    }
    let Ok(q) = decompress(public) else { return false };
    let z = {
        let z = from_bytes(hash);
        if cmp(&z, &N) != std::cmp::Ordering::Less { sub_raw(&z, &N).0 } else { z }
    };
    let w = invmod_n(&s);
    let (u1, u2) = (mulmod_n(&z, &w), mulmod_n(&r, &w));
    let g = Jac { x: GX, y: GY, z: ONE };
    let pt = jadd(&jmul(&u1, &g), &jmul(&u2, &point_of(&q)));
    match to_affine(&pt) {
        Some((x, _)) => {
            let xr = if cmp(&x, &N) != std::cmp::Ordering::Less { sub_raw(&x, &N).0 } else { x };
            xr == r
        }
        None => false,
    }
}

// ------------------------------------------------------------------ Base58Check und Adressen
const B58: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

pub fn b58check_encode(payload: &[u8]) -> String {
    let mut data = payload.to_vec();
    data.extend_from_slice(&sha256d(payload)[..4]);
    let zeros = data.iter().take_while(|b| **b == 0).count();
    let mut digits: Vec<u8> = Vec::new();
    for &byte in &data {
        let mut carry = byte as u32;
        for d in digits.iter_mut() {
            carry += (*d as u32) << 8;
            *d = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }
    let mut s = String::new();
    for _ in 0..zeros {
        s.push('1');
    }
    for d in digits.iter().rev() {
        s.push(B58[*d as usize] as char);
    }
    s
}

pub fn b58check_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut bytes: Vec<u8> = Vec::new();
    for ch in s.bytes() {
        let v = B58.iter().position(|c| *c == ch).ok_or_else(|| "ungültiges Zeichen".to_string())? as u32;
        let mut carry = v;
        for b in bytes.iter_mut() {
            carry += (*b as u32) * 58;
            *b = (carry & 0xff) as u8;
            carry >>= 8;
        }
        while carry > 0 {
            bytes.push((carry & 0xff) as u8);
            carry >>= 8;
        }
    }
    let zeros = s.bytes().take_while(|c| *c == b'1').count();
    let mut out = vec![0u8; zeros];
    out.extend(bytes.iter().rev());
    if out.len() < 5 {
        return Err("zu kurz".into());
    }
    let (body, sum) = out.split_at(out.len() - 4);
    if sha256d(body)[..4] != *sum {
        return Err("Prüfsumme stimmt nicht".into());
    }
    Ok(body.to_vec())
}

pub fn hash160(data: &[u8]) -> [u8; 20] {
    ripemd160(&sha256(data))
}

/// LBC-Adresse (beginnt mit "b") aus einem komprimierten öffentlichen Schlüssel.
pub fn address_from_public(pubkey: &[u8; 33]) -> String {
    let mut p = vec![0x55u8];
    p.extend_from_slice(&hash160(pubkey));
    b58check_encode(&p)
}

/// LBC-Adresse aus einem Hash160.
pub fn address_from_hash(h: &[u8; 20]) -> String {
    let mut p = vec![0x55u8];
    p.extend_from_slice(h);
    b58check_encode(&p)
}

/// P2PKH-Skript und der Skript-Hash, den der Hub (Electrum-Protokoll) für Abfragen erwartet.
pub fn script_for_public(pubkey: &[u8; 33]) -> Vec<u8> {
    let mut s = vec![0x76, 0xa9, 0x14];
    s.extend_from_slice(&hash160(pubkey));
    s.extend_from_slice(&[0x88, 0xac]);
    s
}

pub fn electrum_scripthash(script: &[u8]) -> String {
    let mut h = sha256(script);
    h.reverse();
    crate::claim::to_hex(&h)
}

// ------------------------------------------------------------------ BIP32
#[derive(Clone)]
pub struct Node {
    /// Privater Schlüssel, falls bekannt (nicht bei einem reinen Beobachter-Schlüssel).
    pub private: Option<[u8; 32]>,
    pub public: [u8; 33],
    pub chain: [u8; 32],
}

impl Node {
    pub fn from_seed(seed: &[u8]) -> Result<Node, String> {
        let i = hmac_sha512(b"Bitcoin seed", seed);
        let mut k = [0u8; 32];
        k.copy_from_slice(&i[..32]);
        let mut c = [0u8; 32];
        c.copy_from_slice(&i[32..]);
        Ok(Node { public: public_from_private(&k)?, private: Some(k), chain: c })
    }

    /// Nicht gehärtetes Kind (index < 2^31). Funktioniert mit und ohne privaten Schlüssel.
    pub fn child(&self, index: u32) -> Result<Node, String> {
        if index >= 0x8000_0000 {
            return Err("gehärtete Ableitung wird nicht unterstützt".into());
        }
        let mut data = self.public.to_vec();
        data.extend_from_slice(&index.to_be_bytes());
        let i = hmac_sha512(&self.chain, &data);
        let mut il = [0u8; 32];
        il.copy_from_slice(&i[..32]);
        let mut chain = [0u8; 32];
        chain.copy_from_slice(&i[32..]);
        let ilu = from_bytes(&il);
        if cmp(&ilu, &N) != std::cmp::Ordering::Less {
            return Err("ungültiges Kind, nächsten Index versuchen".into());
        }
        match &self.private {
            Some(k) => {
                let sum = add_mod(&from_bytes(k), &ilu, &N);
                if sum == ZERO {
                    return Err("ungültiges Kind".into());
                }
                let kb = to_bytes(&sum);
                Ok(Node { public: public_from_private(&kb)?, private: Some(kb), chain })
            }
            None => {
                let parent = point_of(&decompress(&self.public)?);
                let g = Jac { x: GX, y: GY, z: ONE };
                let pt = jadd(&jmul(&ilu, &g), &parent);
                let aff = to_affine(&pt).ok_or_else(|| "Punkt im Unendlichen".to_string())?;
                Ok(Node { public: compress(&aff), private: None, chain })
            }
        }
    }

    /// Erweiterter öffentlicher Schlüssel (xpub) dieses Knotens. Tiefe und Fingerabdruck als angegeben.
    pub fn xpub(&self, depth: u8, parent_fingerprint: [u8; 4], index: u32) -> String {
        let mut p = vec![0x04, 0x88, 0xB2, 0x1E, depth];
        p.extend_from_slice(&parent_fingerprint);
        p.extend_from_slice(&index.to_be_bytes());
        p.extend_from_slice(&self.chain);
        p.extend_from_slice(&self.public);
        b58check_encode(&p)
    }

    pub fn fingerprint(&self) -> [u8; 4] {
        let h = hash160(&self.public);
        [h[0], h[1], h[2], h[3]]
    }

    /// Liest einen xpub (Beobachter-Schlüssel). Ein xprv wird bewusst abgelehnt.
    pub fn from_xpub(s: &str) -> Result<Node, String> {
        let d = b58check_decode(s.trim())?;
        if d.len() != 78 {
            return Err("falsche Länge".into());
        }
        if d[..4] != [0x04, 0x88, 0xB2, 0x1E] {
            return Err("das ist kein xpub".into());
        }
        let mut chain = [0u8; 32];
        chain.copy_from_slice(&d[13..45]);
        let mut public = [0u8; 33];
        public.copy_from_slice(&d[45..78]);
        decompress(&public)?;
        Ok(Node { private: None, public, chain })
    }
}

// ------------------------------------------------------------------ Wörter
/// Normalisiert Wörter wie lbry-sdk, hier nur für reines ASCII (alle Wörter der englischen Liste sind es).
pub fn normalize_phrase(text: &str) -> Result<String, String> {
    if !text.is_ascii() {
        return Err("nur Wörter aus der englischen Wortliste (ASCII) werden unterstützt".into());
    }
    Ok(text.to_ascii_lowercase().split_whitespace().collect::<Vec<_>>().join(" "))
}

pub fn lbry_seed(phrase: &str) -> Result<[u8; 64], String> {
    let p = normalize_phrase(phrase)?;
    if p.is_empty() {
        return Err("keine Wörter".into());
    }
    Ok(pbkdf2_sha512_64(p.as_bytes(), b"lbryum", 2048))
}

/// Ein LBRY-Konto: Hauptschlüssel direkt als Konto. Empfang m/0/i, Wechselgeld m/1/i.
pub struct Account {
    pub root: Node,
}

pub const CHAIN_RECEIVE: u32 = 0;
pub const CHAIN_CHANGE: u32 = 1;

impl Account {
    pub fn from_phrase(phrase: &str) -> Result<Account, String> {
        let seed = lbry_seed(phrase)?;
        Ok(Account { root: Node::from_seed(&seed)? })
    }

    /// Beobachter-Konto aus einem xpub des Hauptschlüssels.
    pub fn from_xpub(xpub: &str) -> Result<Account, String> {
        Ok(Account { root: Node::from_xpub(xpub)? })
    }

    pub fn key(&self, chain: u32, index: u32) -> Result<Node, String> {
        self.root.child(chain)?.child(index)
    }

    pub fn address(&self, chain: u32, index: u32) -> Result<String, String> {
        Ok(address_from_public(&self.key(chain, index)?.public))
    }

    pub fn xpub(&self) -> String {
        self.root.xpub(0, [0; 4], 0)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::claim::{from_hex, to_hex};

    const PHRASE: &str = "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";
    const XPUB: &str = "xpub661MyMwAqRbcGWtPvbWh9sc2BCfw2cTeVDYF23o3N1t6UZ5wv3EMmDgp66FxHuDtWdft3B5eL5xQtyzAtkdmhhC95gjRjLzSTdkho95asu9";

    #[test]
    fn sha384_kennwerte() {
        assert_eq!(to_hex(&sha384(b"abc")), "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7");
        assert_eq!(to_hex(&sha384(b"")), "38b060a751ac96384cd9327eb1b1e36a21fdb71114be07434c0cc7bf63f6e1da274edebfe76f65fbd51ad2f14898b95b");
        let long = vec![b'a'; 1000];
        let want = std::process::Command::new("python3").args(["-c", "import hashlib;print(hashlib.sha384(b'a'*1000).hexdigest())"]).output();
        if let Ok(o) = want {
            assert_eq!(to_hex(&sha384(&long)), String::from_utf8_lossy(&o.stdout).trim());
        }
    }

    #[test]
    fn sha384_in_stuecken() {
        let data: Vec<u8> = (0..5000u32).map(|i| (i * 31 + 7) as u8).collect();
        for cut in [1usize, 7, 127, 128, 129, 300, 1000] {
            let mut h = Sha384::new();
            for c in data.chunks(cut) {
                h.update(c);
            }
            assert_eq!(h.finish(), sha384(&data), "Stückgröße {cut}");
        }
        assert_eq!(Sha384::new().finish(), sha384(b""));
    }

    #[test]
    fn sha512_und_hmac_kennwerte() {
        assert_eq!(
            to_hex(&sha512(b"abc")),
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
        assert_eq!(
            to_hex(&hmac_sha512(&[0x0b; 20], b"Hi There")),
            "87aa7cdea5ef619d4ff0b4241a1d6cb02379f4e2ce4ec2787ad0b30545e17cdedaa833b7d6b8a702038b274eaea3f4e4be9d914eeb61f1702e696c203a126854"
        );
        // lange Nachricht über mehrere Blöcke
        let long = vec![b'a'; 1000];
        assert_eq!(to_hex(&sha512(&long))[..16], *"67ba5535a46e3f86");
    }

    #[test]
    fn pbkdf2_wie_lbry_sdk() {
        let s = pbkdf2_sha512_64(b"foobar", b"torba", 2048);
        assert_eq!(
            to_hex(&s),
            "475a419db4e991cab14f08bde2d357e52b3e7241f72c6d8a2f92782367feeee9f403dc6a37c26a3f02ab9dec7f5063161eb139cea00da64cd77fba2f07c49ddc"
        );
    }

    #[test]
    fn konto_aus_woertern_ergibt_bekannte_adressen() {
        let a = Account::from_phrase(PHRASE).unwrap();
        assert_eq!(a.xpub(), XPUB);
        assert_eq!(a.address(0, 0).unwrap(), "bCqJrLHdoiRqEZ1whFZ3WHNb33bP34SuGx");
        assert_eq!(a.address(0, 1).unwrap(), "bEhjRCR4etQqYgXApscQ4MvatPQy1mRYbt");
        assert_eq!(a.address(0, 19).unwrap(), "bV6w9xRzj2Pjb1EXJovaPAbRbagZgJibF8");
        assert_eq!(a.address(1, 0).unwrap(), "bFpHENtqugKKHDshKFq2Mnb59Y2bx4vKgL");
        assert_eq!(a.address(1, 19).unwrap(), "bYjmKW4zLmT51dhoCAGuFRGGDxcaYeNucB");
        assert_eq!(to_hex(&a.key(0, 0).unwrap().public), "02c68e2d1cf85404c86244ffa279f4c5cd00331e996d30a86d6e46480e3a9220f4");
        assert_eq!(to_hex(&a.key(0, 0).unwrap().private.unwrap()), "aa2d0f7f58abf07145ea83735a57d5170aff682bf47e61ff8b2a0f9a0cb61d3f");
    }

    #[test]
    fn beobachter_konto_aus_xpub_ergibt_dieselben_adressen() {
        let w = Account::from_xpub(XPUB).unwrap();
        assert!(w.root.private.is_none());
        assert_eq!(w.address(0, 0).unwrap(), "bCqJrLHdoiRqEZ1whFZ3WHNb33bP34SuGx");
        assert_eq!(w.address(0, 19).unwrap(), "bV6w9xRzj2Pjb1EXJovaPAbRbagZgJibF8");
        assert_eq!(w.address(1, 1).unwrap(), "bFygd5JFpSQa29awPhoC9HQzpCLac1ob12");
        assert!(w.key(0, 0).unwrap().private.is_none());
    }

    #[test]
    fn kettenschluessel_xpub_stimmt() {
        let a = Account::from_phrase(PHRASE).unwrap();
        let c0 = a.root.child(0).unwrap();
        assert_eq!(
            c0.xpub(1, a.root.fingerprint(), 0),
            "xpub69kFbmUgez8CfQooVNZ9o9okvLRZDRBb7jz8eadPZNyDw5yGTN6bQGsutTwbNHFNHybbk549sasEWbMd2wtXZ3d1TU8Hk2UTw4YKJPpBNQV"
        );
    }

    #[test]
    fn skript_und_hub_hash() {
        let a = Account::from_phrase(PHRASE).unwrap();
        let k = a.key(0, 0).unwrap();
        let sc = script_for_public(&k.public);
        assert_eq!(to_hex(&sc), "76a91401244bd9f88fab49355f927b105d5650a8db344888ac");
        assert_eq!(electrum_scripthash(&sc), "f70c3eb85e4038fbd7b9acdc553b94050d1142b0822e33889ada664770bafd8b");
    }

    #[test]
    fn eingaben_werden_geprueft() {
        assert!(Account::from_phrase("").is_err());
        assert!(Account::from_phrase("café au lait").is_err());
        assert!(Node::from_xpub("xpub661MyMwAqRbcGWtPvbWh9sc2BCfw2cTeVDYF23o3N1t6UZ5wv3EMmDgp66FxHuDtWdft3B5eL5xQtyzAtkdmhhC95gjRjLzSTdkho95asu8").is_err());
        // xprv wird nicht als Beobachter-Schlüssel angenommen
        assert!(Node::from_xpub("xprv9s21ZrQH143K42ovpZygnjfHdAqSd9jo7zceDfPRogM7bkkoNVv7DRNLEoB8HoirMgH969NrgL8jNzLEegqFzPRWM37GXd4uE8uuRkx4LAe").is_err());
        assert!(a_child_hardened_fails());
        let _ = from_hex("00");
    }

    fn a_child_hardened_fails() -> bool {
        Account::from_phrase(PHRASE).unwrap().root.child(0x8000_0000).is_err()
    }

    #[test]
    fn grosse_schreibweise_und_leerzeichen_egal() {
        let a = Account::from_phrase(PHRASE).unwrap().address(0, 0).unwrap();
        let b = Account::from_phrase(&format!("  {}  ", PHRASE.to_uppercase().replace(' ', "   "))).unwrap().address(0, 0).unwrap();
        assert_eq!(a, b);
    }

    fn key32(h: &str) -> [u8; 32] {
        let v = from_hex(h).unwrap();
        let mut a = [0u8; 32];
        a.copy_from_slice(&v);
        a
    }

    #[test]
    fn ecdsa_kreuzgeprueft() {
        let n_minus_1 = "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364140";
        let cases: [(&str, &[u8], &str); 3] = [
            ("0000000000000000000000000000000000000000000000000000000000000001", b"Satoshi Nakamoto",
             "3045022100934b1ea10a4b3c1757e2b0c017d0b6143ce3c9a7e6a4a49860d7a6ab210ee3d802202442ce9d2b916064108014783e923ec36b49743e2ffa1c4496f01a512aafd9e5"),
            ("aa2d0f7f58abf07145ea83735a57d5170aff682bf47e61ff8b2a0f9a0cb61d3f", b"abc",
             "30440220779a1a1d9f61e3a4e9a4831e12585eff147e8da55b172cbc9b1cad647f09b55a02201d5e9afcdf4a797403de33eebcfa50af6b814ebdddff0fb1d004d0dd9b4c0f65"),
            (n_minus_1, b"All those moments will be lost in time, like tears in rain. Time to die...",
             "30440220059385ce615b7ab6a0db2a3b83f0566d3bc750e958121635ba497ccb4e3ce8010220391bf93814fda99c98014ada8567dd7c067a50ac0a7ef7aa613b87e0eec17eb5"),
        ];
        for (k, msg, want) in cases {
            let k = if k.len() == 63 { format!("0{}", k) } else { k.to_string() };
            let key = key32(&k);
            let h = sha256(msg);
            let sig = ecdsa_sign(&key, &h).unwrap();
            assert_eq!(to_hex(&sig), want);
            let public = public_from_private(&key).unwrap();
            assert!(ecdsa_verify(&public, &h, &sig));
            let mut h2 = h;
            h2[0] ^= 1;
            assert!(!ecdsa_verify(&public, &h2, &sig));
            let mut bad = sig.clone();
            let l = bad.len();
            bad[l - 1] ^= 1;
            assert!(!ecdsa_verify(&public, &h, &bad));
        }
    }
}
