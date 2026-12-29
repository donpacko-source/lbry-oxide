//! Claims lesen: Antworten der Wallet-Server (Hub) entschlüsseln und prüfen.
//!
//! Reiner Kern ohne Netzwerk und ohne fremde Bibliotheken, damit er sich gegen
//! echte Serverantworten testen lässt. Enthalten sind: SHA-256, RIPEMD-160, base64,
//! ein kleiner Protobuf-Leser, der Transaktions-Parser, das Claim-Skript und der
//! Claim-Wert (Stream/Kanal/Repost/Sammlung).
//!
//! Was geprüft wird: Der Hash der gelieferten Transaktion muss zum `tx_hash` der
//! Antwort passen, und die Claim-ID muss sich aus Transaktion und Ausgabe ergeben.
//! Nicht prüfbar ist aus der Antwort allein, ob der Claim der aktuell gültige ist
//! (Claimtrie-Zustand) und ob die Transaktion in der Kette steht. Dafür braucht es
//! Merkle-Beweis und Header (nächster Schritt).

#![allow(dead_code)]

// ------------------------------------------------------------------ SHA-256
const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
    0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
    0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
    0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
    0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
    0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K256[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[4 * i..4 * i + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

pub fn sha256d(data: &[u8]) -> [u8; 32] {
    sha256(&sha256(data))
}

// ------------------------------------------------------------------ RIPEMD-160
const RL: [usize; 80] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 7, 4, 13, 1, 10, 6, 15, 3, 12, 0, 9, 5, 2, 14, 11, 8, 3, 10,
    14, 4, 9, 15, 8, 1, 2, 7, 0, 6, 13, 11, 5, 12, 1, 9, 11, 10, 0, 8, 12, 4, 13, 3, 7, 15, 14, 5, 6, 2, 4, 0, 5, 9,
    7, 12, 2, 10, 14, 1, 3, 8, 11, 6, 15, 13,
];
const RR: [usize; 80] = [
    5, 14, 7, 0, 9, 2, 11, 4, 13, 6, 15, 8, 1, 10, 3, 12, 6, 11, 3, 7, 0, 13, 5, 10, 14, 15, 8, 12, 4, 9, 1, 2, 15, 5,
    1, 3, 7, 14, 6, 9, 11, 8, 12, 2, 10, 0, 4, 13, 8, 6, 4, 1, 3, 11, 15, 0, 5, 12, 2, 13, 9, 7, 10, 14, 12, 15, 10, 4,
    1, 5, 8, 7, 6, 2, 13, 14, 0, 3, 9, 11,
];
const SL: [u32; 80] = [
    11, 14, 15, 12, 5, 8, 7, 9, 11, 13, 14, 15, 6, 7, 9, 8, 7, 6, 8, 13, 11, 9, 7, 15, 7, 12, 15, 9, 11, 7, 13, 12, 11,
    13, 6, 7, 14, 9, 13, 15, 14, 8, 13, 6, 5, 12, 7, 5, 11, 12, 14, 15, 14, 15, 9, 8, 9, 14, 5, 6, 8, 6, 5, 12, 9, 15,
    5, 11, 6, 8, 13, 12, 5, 12, 13, 14, 11, 8, 5, 6,
];
const SR: [u32; 80] = [
    8, 9, 9, 11, 13, 15, 15, 5, 7, 7, 8, 11, 14, 14, 12, 6, 9, 13, 15, 7, 12, 8, 9, 11, 7, 7, 12, 7, 6, 15, 13, 11, 9,
    7, 15, 11, 8, 6, 6, 14, 12, 13, 5, 14, 13, 13, 7, 5, 15, 5, 8, 11, 14, 14, 6, 14, 6, 9, 12, 9, 12, 5, 15, 8, 8, 5,
    12, 9, 12, 5, 14, 6, 8, 13, 6, 5, 15, 13, 11, 11,
];
const KL: [u32; 5] = [0x00000000, 0x5a827999, 0x6ed9eba1, 0x8f1bbcdc, 0xa953fd4e];
const KR: [u32; 5] = [0x50a28be6, 0x5c4dd124, 0x6d703ef3, 0x7a6d76e9, 0x00000000];

fn rf(j: usize, x: u32, y: u32, z: u32) -> u32 {
    match j / 16 {
        0 => x ^ y ^ z,
        1 => (x & y) | (!x & z),
        2 => (x | !y) ^ z,
        3 => (x & z) | (y & !z),
        _ => x ^ (y | !z),
    }
}

pub fn ripemd160(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_le_bytes());
    for chunk in msg.chunks(64) {
        let mut x = [0u32; 16];
        for i in 0..16 {
            x[i] = u32::from_le_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        let (mut al, mut bl, mut cl, mut dl, mut el) = (h[0], h[1], h[2], h[3], h[4]);
        let (mut ar, mut br, mut cr, mut dr, mut er) = (h[0], h[1], h[2], h[3], h[4]);
        for j in 0..80 {
            let t = al
                .wrapping_add(rf(j, bl, cl, dl))
                .wrapping_add(x[RL[j]])
                .wrapping_add(KL[j / 16])
                .rotate_left(SL[j])
                .wrapping_add(el);
            al = el;
            el = dl;
            dl = cl.rotate_left(10);
            cl = bl;
            bl = t;
            let t = ar
                .wrapping_add(rf(79 - j, br, cr, dr))
                .wrapping_add(x[RR[j]])
                .wrapping_add(KR[j / 16])
                .rotate_left(SR[j])
                .wrapping_add(er);
            ar = er;
            er = dr;
            dr = cr.rotate_left(10);
            cr = br;
            br = t;
        }
        let t = h[1].wrapping_add(cl).wrapping_add(dr);
        h[1] = h[2].wrapping_add(dl).wrapping_add(er);
        h[2] = h[3].wrapping_add(el).wrapping_add(ar);
        h[3] = h[4].wrapping_add(al).wrapping_add(br);
        h[4] = h[0].wrapping_add(bl).wrapping_add(cr);
        h[0] = t;
    }
    let mut out = [0u8; 20];
    for i in 0..5 {
        out[4 * i..4 * i + 4].copy_from_slice(&h[i].to_le_bytes());
    }
    out
}

// ------------------------------------------------------------------ base64 / hex
pub fn base64_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return Err(format!("base64: ungültiges Zeichen {:?}", c as char)),
        };
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Ok(out)
}

pub fn to_hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

pub fn from_hex(s: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if s.len() % 2 != 0 {
        return Err("hex: ungerade Länge".to_string());
    }
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).map_err(|_| "hex: ungültig".to_string()))
        .collect()
}

// ------------------------------------------------------------------ Protobuf (flach)
#[derive(Debug, Clone)]
pub enum Val<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
    Fixed(&'a [u8]),
}

pub struct Field<'a> {
    pub num: u32,
    pub val: Val<'a>,
}

fn varint(b: &[u8], i: &mut usize) -> Result<u64, String> {
    let mut n = 0u64;
    let mut shift = 0;
    loop {
        let c = *b.get(*i).ok_or("Protobuf: Ende mitten im Varint")?;
        *i += 1;
        if shift >= 64 {
            return Err("Protobuf: Varint zu lang".to_string());
        }
        n |= ((c & 0x7f) as u64) << shift;
        shift += 7;
        if c & 0x80 == 0 {
            return Ok(n);
        }
    }
}

pub fn fields(b: &[u8]) -> Result<Vec<Field<'_>>, String> {
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let k = varint(b, &mut i)?;
        let (num, wt) = ((k >> 3) as u32, k & 7);
        let val = match wt {
            0 => Val::Varint(varint(b, &mut i)?),
            2 => {
                let ln = varint(b, &mut i)? as usize;
                let end = i.checked_add(ln).filter(|e| *e <= b.len()).ok_or("Protobuf: Länge zu groß")?;
                let v = Val::Bytes(&b[i..end]);
                i = end;
                v
            }
            1 | 5 => {
                let ln = if wt == 1 { 8 } else { 4 };
                let end = i.checked_add(ln).filter(|e| *e <= b.len()).ok_or("Protobuf: Ende")?;
                let v = Val::Fixed(&b[i..end]);
                i = end;
                v
            }
            _ => return Err(format!("Protobuf: Wire-Typ {} nicht unterstützt", wt)),
        };
        out.push(Field { num, val });
    }
    Ok(out)
}

fn bytes_of<'a>(fs: &[Field<'a>], n: u32) -> Option<&'a [u8]> {
    fs.iter().find_map(|f| match (&f.val, f.num == n) {
        (Val::Bytes(b), true) => Some(*b),
        _ => None,
    })
}

fn num_of(fs: &[Field], n: u32) -> Option<u64> {
    fs.iter().find_map(|f| match (&f.val, f.num == n) {
        (Val::Varint(v), true) => Some(*v),
        _ => None,
    })
}

fn text_of(fs: &[Field], n: u32) -> String {
    bytes_of(fs, n).map(|b| String::from_utf8_lossy(b).into_owned()).unwrap_or_default()
}

fn all_text(fs: &[Field], n: u32) -> Vec<String> {
    fs.iter()
        .filter_map(|f| match (&f.val, f.num == n) {
            (Val::Bytes(b), true) => Some(String::from_utf8_lossy(b).into_owned()),
            _ => None,
        })
        .collect()
}

// ------------------------------------------------------------------ Hub-Antwort (Outputs)
#[derive(Debug, Clone, Default)]
pub struct Meta {
    pub short_url: String,
    pub canonical_url: String,
    pub is_controlling: bool,
    pub take_over_height: u64,
    pub creation_height: u64,
    pub activation_height: u64,
    pub expiration_height: u64,
    pub claims_in_channel: u64,
    pub effective_amount: u64,
    pub support_amount: u64,
}

#[derive(Debug, Clone)]
pub struct Txo {
    /// Transaktions-Hash, wie ihn der Hub liefert (interne Byte-Reihenfolge).
    pub tx_hash: [u8; 32],
    pub nout: u32,
    pub height: u32,
    pub meta: Meta,
}

impl Txo {
    /// Transaktions-ID in der üblichen Anzeige-Reihenfolge (umgedreht).
    pub fn txid(&self) -> String {
        let mut h = self.tx_hash;
        h.reverse();
        to_hex(&h)
    }
}

#[derive(Debug, Clone)]
pub struct Outputs {
    pub txos: Vec<Txo>,
    pub extra: Vec<Txo>,
    pub total: u64,
    pub offset: u64,
    /// Fehlermeldungen des Servers je Eintrag (z. B. "nicht gefunden"): (Position, Code, Text)
    pub errors: Vec<(usize, u64, String)>,
}

fn parse_txo(b: &[u8]) -> Result<Result<Txo, (u64, String)>, String> {
    let fs = fields(b)?;
    if let Some(err) = bytes_of(&fs, 15) {
        let e = fields(err)?;
        return Ok(Err((num_of(&e, 1).unwrap_or(0), text_of(&e, 2))));
    }
    let th = bytes_of(&fs, 1).ok_or("Output ohne tx_hash")?;
    if th.len() != 32 {
        return Err(format!("tx_hash hat {} statt 32 Bytes", th.len()));
    }
    let mut tx_hash = [0u8; 32];
    tx_hash.copy_from_slice(th);
    let mut meta = Meta::default();
    if let Some(m) = bytes_of(&fs, 7) {
        let mf = fields(m)?;
        meta = Meta {
            short_url: text_of(&mf, 3),
            canonical_url: text_of(&mf, 4),
            is_controlling: num_of(&mf, 5).unwrap_or(0) != 0,
            take_over_height: num_of(&mf, 6).unwrap_or(0),
            creation_height: num_of(&mf, 7).unwrap_or(0),
            activation_height: num_of(&mf, 8).unwrap_or(0),
            expiration_height: num_of(&mf, 9).unwrap_or(0),
            claims_in_channel: num_of(&mf, 10).unwrap_or(0),
            effective_amount: num_of(&mf, 20).unwrap_or(0),
            support_amount: num_of(&mf, 21).unwrap_or(0),
        };
    }
    Ok(Ok(Txo { tx_hash, nout: num_of(&fs, 2).unwrap_or(0) as u32, height: num_of(&fs, 3).unwrap_or(0) as u32, meta }))
}

pub fn parse_outputs(raw: &[u8]) -> Result<Outputs, String> {
    let fs = fields(raw)?;
    let mut out = Outputs { txos: Vec::new(), extra: Vec::new(), total: 0, offset: 0, errors: Vec::new() };
    for f in &fs {
        if let Val::Bytes(b) = f.val {
            match f.num {
                1 => match parse_txo(b)? {
                    Ok(t) => out.txos.push(t),
                    Err((code, msg)) => out.errors.push((out.txos.len() + out.errors.len(), code, msg)),
                },
                2 => {
                    if let Ok(t) = parse_txo(b)? {
                        out.extra.push(t)
                    }
                }
                _ => {}
            }
        }
    }
    out.total = num_of(&fs, 3).unwrap_or(0);
    out.offset = num_of(&fs, 4).unwrap_or(0);
    Ok(out)
}

// ------------------------------------------------------------------ Transaktion
#[derive(Debug, Clone)]
pub struct TxOut {
    pub value: u64,
    pub script: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Tx {
    /// Hash in interner Reihenfolge (wie `Txo::tx_hash`).
    pub hash: [u8; 32],
    pub inputs: Vec<([u8; 32], u32)>,
    pub outputs: Vec<TxOut>,
}

fn rd_varint(b: &[u8], i: &mut usize) -> Result<u64, String> {
    let c = *b.get(*i).ok_or("Tx: Ende")?;
    *i += 1;
    let n = match c {
        0xfd => 2,
        0xfe => 4,
        0xff => 8,
        _ => return Ok(c as u64),
    };
    let s = b.get(*i..*i + n).ok_or("Tx: Ende")?;
    *i += n;
    Ok(s.iter().rev().fold(0u64, |a, x| (a << 8) | *x as u64))
}

pub fn parse_tx(raw: &[u8]) -> Result<Tx, String> {
    let mut i = 4;
    if raw.len() < 10 {
        return Err("Tx zu kurz".to_string());
    }
    let nin = rd_varint(raw, &mut i)? as usize;
    if nin > 10_000 {
        return Err("Tx: zu viele Eingänge".to_string());
    }
    let mut inputs = Vec::new();
    for _ in 0..nin {
        let h = raw.get(i..i + 36).ok_or("Tx: Eingang abgeschnitten")?;
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&h[..32]);
        inputs.push((hash, u32::from_le_bytes([h[32], h[33], h[34], h[35]])));
        i += 36;
        let ln = rd_varint(raw, &mut i)? as usize;
        i = i.checked_add(ln + 4).filter(|e| *e <= raw.len()).ok_or("Tx: Skript abgeschnitten")?;
    }
    let nout = rd_varint(raw, &mut i)? as usize;
    if nout > 10_000 {
        return Err("Tx: zu viele Ausgänge".to_string());
    }
    let mut outputs = Vec::new();
    for _ in 0..nout {
        let v = raw.get(i..i + 8).ok_or("Tx: Ausgang abgeschnitten")?;
        let value = u64::from_le_bytes(v.try_into().unwrap());
        i += 8;
        let ln = rd_varint(raw, &mut i)? as usize;
        let end = i.checked_add(ln).filter(|e| *e <= raw.len()).ok_or("Tx: Skript abgeschnitten")?;
        outputs.push(TxOut { value, script: raw[i..end].to_vec() });
        i = end;
    }
    Ok(Tx { hash: sha256d(raw), inputs, outputs })
}

// ------------------------------------------------------------------ Claim-Skript
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptKind {
    Claim,
    Update,
    Support,
}

#[derive(Debug, Clone)]
pub struct ClaimScript {
    pub kind: ScriptKind,
    pub name: String,
    /// Nur bei Update/Support: Claim-ID im Skript (interne Reihenfolge).
    pub claim_id: Option<[u8; 20]>,
    pub value: Vec<u8>,
    /// Zahlungsskript hinter dem Claim-Teil (bei normalen Claims ein P2PKH-Skript): wer den Ausgang ausgeben darf.
    pub pay: Vec<u8>,
}

fn read_push(sc: &[u8], j: &mut usize) -> Result<Vec<u8>, String> {
    let op = *sc.get(*j).ok_or("Skript: Ende")?;
    *j += 1;
    let n = match op {
        0x01..=0x4b => op as usize,
        0x4c => {
            let n = *sc.get(*j).ok_or("Skript: Ende")? as usize;
            *j += 1;
            n
        }
        0x4d => {
            let s = sc.get(*j..*j + 2).ok_or("Skript: Ende")?;
            *j += 2;
            u16::from_le_bytes([s[0], s[1]]) as usize
        }
        0x4e => {
            let s = sc.get(*j..*j + 4).ok_or("Skript: Ende")?;
            *j += 4;
            u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize
        }
        _ => return Err(format!("Skript: kein Push (0x{:02x})", op)),
    };
    let end = j.checked_add(n).filter(|e| *e <= sc.len()).ok_or("Skript: Push zu lang")?;
    let v = sc[*j..end].to_vec();
    *j = end;
    Ok(v)
}

pub fn parse_claim_script(sc: &[u8]) -> Result<ClaimScript, String> {
    let op = *sc.first().ok_or("leeres Skript")?;
    let kind = match op {
        0xb5 => ScriptKind::Claim,
        0xb7 => ScriptKind::Update,
        0xb6 => ScriptKind::Support,
        _ => return Err("kein Claim-Skript".to_string()),
    };
    let mut j = 1;
    let name = String::from_utf8_lossy(&read_push(sc, &mut j)?).into_owned();
    let mut claim_id = None;
    if kind != ScriptKind::Claim {
        let id = read_push(sc, &mut j)?;
        if id.len() != 20 {
            return Err("Claim-ID im Skript hat nicht 20 Bytes".to_string());
        }
        let mut a = [0u8; 20];
        a.copy_from_slice(&id);
        claim_id = Some(a);
    }
    let value = if kind == ScriptKind::Support {
        // Support trägt optional Daten; fehlen sie, steht dort schon OP_2DROP
        let save = j;
        match read_push(sc, &mut j) {
            Ok(v) => v,
            Err(_) => {
                j = save;
                Vec::new()
            }
        }
    } else {
        read_push(sc, &mut j)?
    };
    // höchstens zwei Aufräum-Befehle (OP_2DROP 0x6d / OP_DROP 0x75), danach beginnt das Zahlungsskript
    let mut k = j;
    while k < j + 2 && matches!(sc.get(k), Some(0x6d) | Some(0x75)) {
        k += 1;
    }
    let pay = sc.get(k..).unwrap_or(&[]).to_vec();
    Ok(ClaimScript { kind, name, claim_id, value, pay })
}

/// Claim-ID aus Transaktions-Hash (intern) und Ausgangsnummer, in Anzeige-Reihenfolge.
pub fn claim_id_hex(tx_hash: &[u8; 32], nout: u32) -> String {
    let mut op = tx_hash.to_vec();
    op.extend_from_slice(&nout.to_le_bytes());
    let mut id = ripemd160(&sha256(&op));
    id.reverse();
    to_hex(&id)
}

// ------------------------------------------------------------------ Claim-Wert
/// Preis eines Streams, wie er im Claim steht (Stream-Feld 6: Währung 1, Adresse 2, Betrag 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fee {
    /// 1 = LBC (Dewies), 2 = BTC (Satoshi), 3 = USD (Cent)
    pub currency: u64,
    pub amount: u64,
    /// Zahladresse, 25 Bytes (Version, Hash, Prüfsumme). Leer: Zahlung an die Adresse des Claims.
    pub address: Vec<u8>,
}

impl Fee {
    pub fn json(f: Option<&Fee>) -> String {
        match f {
            Some(f) => format!("{{\"cur\":\"{}\",\"amount\":{}}}", match f.currency { 1 => "LBC", 2 => "BTC", 3 => "USD", _ => "?" }, f.amount),
            None => "null".into(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ClaimInfo {
    /// "stream", "channel", "repost", "collection" oder "unbekannt"
    pub kind: String,
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub languages: Vec<String>,
    pub thumbnail_url: String,
    /// Kanal-Claim-ID aus der Signatur-Kopfzeile (Anzeige-Reihenfolge), falls signiert.
    pub channel_id: Option<String>,
    pub signature: Option<Vec<u8>>,
    // Stream
    pub sd_hash: String,
    pub file_hash: String,
    pub file_name: String,
    pub size: u64,
    pub media_type: String,
    pub author: String,
    pub license: String,
    pub release_time: u64,
    pub duration: u64,
    pub width: u64,
    pub height: u64,
    // Kanal
    pub public_key: Option<Vec<u8>>,
    pub cover_url: String,
    pub website_url: String,
    pub email: String,
    /// Preis (nur Streams), falls gesetzt.
    pub fee: Option<Fee>,
    // Repost
    pub reposted_claim_id: Option<String>,
    // Sammlung (Playlist): Claim-IDs in Anzeige-Reihenfolge, Listenart (0 = Sammlung, 2 = Ableitung)
    pub collection_ids: Vec<String>,
    pub collection_type: u64,
}

pub fn decode_value(value: &[u8]) -> Result<ClaimInfo, String> {
    let mut info = ClaimInfo { kind: "unbekannt".to_string(), ..Default::default() };
    let first = *value.first().ok_or("leerer Claim-Wert")?;
    let payload: &[u8] = if first == 1 {
        if value.len() < 85 {
            return Err("signierter Claim-Wert zu kurz".to_string());
        }
        let mut id = value[1..21].to_vec();
        id.reverse();
        info.channel_id = Some(to_hex(&id));
        info.signature = Some(value[21..85].to_vec());
        &value[85..]
    } else if first == 0 {
        &value[1..]
    } else {
        return Err(format!("unbekannte Claim-Version {}", first));
    };
    let cl = fields(payload)?;
    info.title = text_of(&cl, 8);
    info.description = text_of(&cl, 9);
    info.tags = all_text(&cl, 11);
    info.languages = cl
        .iter()
        .filter_map(|f| match (&f.val, f.num == 12) {
            (Val::Bytes(b), true) => fields(b).ok().and_then(|l| crate::publish::lang_code(num_of(&l, 1)?)).map(|c| c.to_string()),
            _ => None,
        })
        .collect();
    if let Some(t) = bytes_of(&cl, 10) {
        info.thumbnail_url = text_of(&fields(t)?, 5); // Source.url (Feld 1 ist der Hash)
    }
    if let Some(s) = bytes_of(&cl, 1) {
        info.kind = "stream".to_string();
        let st = fields(s)?;
        if let Some(src) = bytes_of(&st, 1) {
            let sf = fields(src)?;
            info.file_hash = bytes_of(&sf, 1).map(to_hex).unwrap_or_default();
            info.file_name = text_of(&sf, 2);
            info.size = num_of(&sf, 3).unwrap_or(0);
            info.media_type = text_of(&sf, 4);
            info.sd_hash = bytes_of(&sf, 6).map(to_hex).unwrap_or_default();
        }
        info.author = text_of(&st, 2);
        info.license = text_of(&st, 3);
        info.release_time = num_of(&st, 5).unwrap_or(0);
        if let Some(fb) = bytes_of(&st, 6) {
            let ff = fields(fb)?;
            let amount = num_of(&ff, 3).unwrap_or(0);
            if amount > 0 {
                info.fee = Some(Fee { currency: num_of(&ff, 1).unwrap_or(0), amount, address: bytes_of(&ff, 2).unwrap_or(&[]).to_vec() });
            }
        }
        if let Some(v) = bytes_of(&st, 11) {
            let vf = fields(v)?;
            info.width = num_of(&vf, 1).unwrap_or(0);
            info.height = num_of(&vf, 2).unwrap_or(0);
            info.duration = num_of(&vf, 3).unwrap_or(0);
        }
    } else if let Some(c) = bytes_of(&cl, 2) {
        info.kind = "channel".to_string();
        let cf = fields(c)?;
        info.public_key = bytes_of(&cf, 1).map(|b| b.to_vec());
        info.email = text_of(&cf, 2);
        info.website_url = text_of(&cf, 3);
        if let Some(cv) = bytes_of(&cf, 4) {
            info.cover_url = text_of(&fields(cv)?, 5);
        }
    } else if let Some(l) = bytes_of(&cl, 3) {
        // Sammlung: ClaimList { list_type = 1, claim_references = 2 (wiederholt, je ClaimReference { claim_hash = 1 }) }
        info.kind = "collection".to_string();
        let lf = fields(l)?;
        info.collection_type = num_of(&lf, 1).unwrap_or(0);
        for f in &lf {
            if let (2, Val::Bytes(rb)) = (f.num, &f.val) {
                if let Some(h) = bytes_of(&fields(rb)?, 1) {
                    if h.len() == 20 {
                        let mut id = h.to_vec();
                        id.reverse();
                        info.collection_ids.push(to_hex(&id));
                    }
                }
            }
        }
    } else if let Some(r) = bytes_of(&cl, 4) {
        info.kind = "repost".to_string();
        let mut id = bytes_of(&fields(r)?, 1).map(|b| b.to_vec()).unwrap_or_default();
        id.reverse();
        info.reposted_claim_id = if id.is_empty() { None } else { Some(to_hex(&id)) };
    }
    Ok(info)
}

// ------------------------------------------------------------------ Zusammenbau und Prüfung
#[derive(Debug, Clone)]
pub struct Resolved {
    pub txid: String,
    pub nout: u32,
    pub height: u32,
    pub claim_id: String,
    pub name: String,
    pub amount: u64,
    pub meta: Meta,
    pub info: ClaimInfo,
    /// Zahlungsskript des geprüften Ausgangs (wohin ein Tip gehen muss).
    pub pay_script: Vec<u8>,
    /// Alles, was zur Prüfung der Kanal-Signatur nötig ist (nur bei signierten Claims).
    pub sig: Option<SigData>,
}

/// Daten für die Prüfung der Kanal-Signatur eines Claims.
#[derive(Debug, Clone)]
pub struct SigData {
    /// Hash der ersten Eingabe-Transaktion in interner Reihenfolge.
    pub first_input: [u8; 32],
    /// Ausgangsnummer der ersten Eingabe (zusammen mit dem Hash der volle "Outpoint" von 36 Bytes).
    pub first_vout: u32,
    /// Kanal-Hash wie im Claim-Wert gespeichert (20 Bytes).
    pub chan_hash: [u8; 20],
    pub signature: [u8; 64],
    pub message: Vec<u8>,
}

/// Öffentlicher Schlüssel eines Kanal-Claims als 33-Byte-Punkt. Das Netz speichert ihn meist als DER (SubjectPublicKeyInfo, 88 Bytes),
/// dieser Node schreibt ihn direkt (33 Bytes).
pub fn channel_key_compressed(pk: &[u8]) -> Option<[u8; 33]> {
    match pk.len() {
        33 if pk[0] == 2 || pk[0] == 3 => pk.try_into().ok(),
        88 => {
            let pt = &pk[23..];
            if pt.len() != 65 || pt[0] != 4 {
                return None;
            }
            let mut o = [0u8; 33];
            o[0] = if pt[64] & 1 == 0 { 2 } else { 3 };
            o[1..].copy_from_slice(&pt[1..33]);
            Some(o)
        }
        _ => None,
    }
}

/// Prüft die Signatur eines Claims gegen den öffentlichen Schlüssel des Kanals (Form 5: Outpoint mit Ausgangsnummer, die Form des Netzes und des eigenen Wallets).
pub fn signature_ok(sd: &SigData, pubkey: &[u8; 33]) -> bool {
    let digest = crate::publish::signing_digest_outpoint(&sd.first_input, sd.first_vout, &sd.chan_hash, &sd.message);
    crate::lbrykeys::ecdsa_verify_compact(pubkey, &digest, &sd.signature)
}

/// Adresse (25 Bytes: Version, Hash160, Prüfsumme) aus einem Standard-Zahlungsskript (P2PKH oder P2SH).
fn address25(pay: &[u8]) -> Option<[u8; 25]> {
    let (ver, h): (u8, &[u8]) = if pay.len() == 25 && pay[0] == 0x76 && pay[1] == 0xa9 && pay[2] == 20 && pay[23] == 0x88 && pay[24] == 0xac {
        (0x55, &pay[3..23])
    } else if pay.len() == 23 && pay[0] == 0xa9 && pay[1] == 20 && pay[22] == 0x87 {
        (0x7a, &pay[2..22])
    } else {
        return None;
    };
    let mut o = [0u8; 25];
    o[0] = ver;
    o[1..21].copy_from_slice(h);
    let c = sha256d(&o[..21]);
    o[21..].copy_from_slice(&c[..4]);
    Some(o)
}

/// Probiert mehrere bekannte Formen der signierten Prüfsumme und nennt die, die passt (1 bis 4), sonst `None`.
///   1 = erste Eingabe + Kanal-Hash + Nachricht (Form des eigenen Wallets)
///   2 = Adresse + Nachricht + Kanal-Hash umgekehrt
///   3 = Adresse + Nachricht + Kanal-Hash
///   4 = erste Eingabe + Kanal-Hash umgekehrt + Nachricht
///   5 = voller Outpoint der ersten Eingabe (Hash + Ausgangsnummer als 4 Bytes little endian, 36 Bytes) + Kanal-Hash + Nachricht
///   6 = wie 5, mit umgekehrtem Kanal-Hash
/// Welche Form das Netz wirklich nutzt, ist nicht belegt: deshalb werden alle probiert und gezählt.
pub fn signature_form(sd: &SigData, pubkey: &[u8; 33], pay: &[u8]) -> Option<u8> {
    let rev: Vec<u8> = sd.chan_hash.iter().rev().copied().collect();
    let cat = |parts: &[&[u8]]| -> [u8; 32] { sha256(&parts.concat()) };
    let ok = |d: [u8; 32]| crate::lbrykeys::ecdsa_verify_compact(pubkey, &d, &sd.signature);
    if ok(cat(&[&sd.first_input, &sd.chan_hash, &sd.message])) {
        return Some(1);
    }
    if let Some(a) = address25(pay) {
        if ok(cat(&[&a, &sd.message, &rev])) {
            return Some(2);
        }
        if ok(cat(&[&a, &sd.message, &sd.chan_hash])) {
            return Some(3);
        }
    }
    if ok(cat(&[&sd.first_input, &rev, &sd.message])) {
        return Some(4);
    }
    let mut op = sd.first_input.to_vec();
    op.extend_from_slice(&sd.first_vout.to_le_bytes());
    if ok(cat(&[&op, &sd.chan_hash, &sd.message])) {
        return Some(5);
    }
    if ok(cat(&[&op, &rev, &sd.message])) {
        return Some(6);
    }
    None
}

/// Prüft die Antwort des Hubs gegen die gelieferte Transaktion und baut das Ergebnis.
pub fn verify_and_build(txo: &Txo, tx_raw: &[u8]) -> Result<Resolved, String> {
    let tx = parse_tx(tx_raw)?;
    if tx.hash != txo.tx_hash {
        return Err("Hash der Transaktion passt nicht zur Antwort des Servers".to_string());
    }
    let out = tx.outputs.get(txo.nout as usize).ok_or("Ausgangsnummer außerhalb der Transaktion")?;
    let sc = parse_claim_script(&out.script)?;
    if sc.kind == ScriptKind::Support {
        return Err("Ausgang ist ein Support, kein Claim".to_string());
    }
    let id = claim_id_hex(&txo.tx_hash, txo.nout);
    let claim_id = match (&sc.kind, sc.claim_id) {
        (ScriptKind::Claim, _) => id,
        (_, Some(mut c)) => {
            c.reverse();
            to_hex(&c)
        }
        _ => id,
    };
    let sig = if sc.value.first() == Some(&1) && sc.value.len() >= 85 && !tx.inputs.is_empty() {
        let mut chan_hash = [0u8; 20];
        chan_hash.copy_from_slice(&sc.value[1..21]);
        let mut signature = [0u8; 64];
        signature.copy_from_slice(&sc.value[21..85]);
        Some(SigData { first_input: tx.inputs[0].0, first_vout: tx.inputs[0].1, chan_hash, signature, message: sc.value[85..].to_vec() })
    } else {
        None
    };
    Ok(Resolved {
        txid: txo.txid(),
        nout: txo.nout,
        height: txo.height,
        claim_id,
        name: sc.name,
        amount: out.value,
        meta: txo.meta.clone(),
        info: decode_value(&sc.value)?,
        pay_script: sc.pay,
        sig,
    })
}


#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    // Echte Antwort von a-hub1.odysee.com (hub 0.107.0) auf resolve("lbry://2525#74e9985de8bb74aa370f379f0c67cbc7efd2648a")
    pub(crate) const RESOLVE_B64: &str = "CpMBCiACADxqM7XIyx/VfJbgbjlyPg43YWgv8GCoOm+vDTshKRiX/0U6awomCiA8qiQo5OorF4ywarBK2mB7/6ks6DwJgaFIuKbEVTLZ5BiW4UUaCDI1MjUjNzRlIhRAcmVwb3N0YW4jNC8yNTI1Izc0ZSgBMNeeRjiX/0VA155GSJeoxgFYDKABwI26gimoAcDg1/0oElwKIDyqJCjk6isXjLBqsEraYHv/qSzoPAmBoUi4psRVMtnkGJbhRTo0GgtAcmVwb3N0YW4jNCILQHJlcG9zdGFuIzQoATDj2UU449lFQJbhRUiWisYBUAagAaCNBg==";
    pub(crate) const TX_HEX: &str = "0100000001a21800ebb08f8bb9303db79bc5626ba9e84ab84ca710c2d989b1098cdf2de10d010000006a4730440220761a2c340128374a392451f4c98ad691589c0702d6cb01d2e1c1c26e10707241022009bfb1ff45bb027b4653343b59d98a068f05edb3c761067ba0cfd08c9c08895a012103c90d4c2998147415a80e7bdb9f9436402ee902df1b2679ea89940e253f3d731affffffff028096980000000000fd6f02b504323532354d4b0201b53ae1659a3307055a9e3a69e0db841408d4974fe0e6913d079245316344eaa096f64b9ceba983e491f1fdf99c7e1a0b8a54fc42df266df756e777c5297710be63c910c6f3a44dc752e117e7a71b1306b27464270a96010a82010a308f91449a500187af49948aa2c182069e2f83f160a14e5a2850967550cb61e39b398da270401ca44853e1a8263cffae22120c6e747966697665322e6d703418bfc5d5142209766964656f2f6d70343230bf61641214583c870466459c4fb1dd3c6dd3985cd5661d53c511287bb4361ce398290f5e09b1f5b760c448572cf002ba28e5c5eba0415a0908800510e00218d6014210496e20746865207965617220323532354ae60141207265616c2062616e6765722c206e6f74206f6e65207365636f6e64207761737465642e0a0a536175636520697320696e2074686520637265646974732061742074686520656e642c204920686176652077617463686564206d6f7374206f66207468656d20616e642063616e207265636f6d6d656e642065766572792073696e676c65206f6e652e0a20466f72206d6f726520696e666f20636865636b2068747470733a2f2f7777772e616e696d656d75736963766964656f732e6f72672f6d656d626572732f6d656d626572735f766964656f696e666f2e7068703f763d363538363452212a1f68747470733a2f2f692e696d6775722e636f6d2f685151715965302e6a70675a176e656f6e2067656e65736973206576616e67656c696f6e5a0f7a6167657220616e64206576616e735a03616d765a0673636920666962020801620208016d7576a914673b8c74c4ed4f0d256948eafc5d24954afcab6888acf482d800000000001976a91487a8490e078e88c83c5ec5fead69272856bdaccd88ac00000000";

    #[test]
    fn sha256_vektoren() {
        assert_eq!(to_hex(&sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(to_hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let lang = vec![b'a'; 1000];
        assert_eq!(to_hex(&sha256(&lang)), "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3");
    }

    #[test]
    fn ripemd160_vektoren() {
        assert_eq!(to_hex(&ripemd160(b"")), "9c1185a5c5e9fc54612808977ee8f548b2258d31");
        assert_eq!(to_hex(&ripemd160(b"abc")), "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc");
        assert_eq!(
            to_hex(&ripemd160(b"abcdefghijklmnopqrstuvwxyz")),
            "f71c27109c692c1b56bbdceb5b9d2865b3708dbc"
        );
        assert_eq!(
            to_hex(&ripemd160(b"12345678901234567890123456789012345678901234567890123456789012345678901234567890")),
            "9b752e45573d4b39f4dbd3323cab82bf63326bfb"
        );
    }

    #[test]
    fn base64_und_hex() {
        assert_eq!(base64_decode("TWFu").unwrap(), b"Man");
        assert_eq!(base64_decode("TWE=").unwrap(), b"Ma");
        assert_eq!(base64_decode("TQ==").unwrap(), b"M");
        assert!(base64_decode("T*Q").is_err());
        assert_eq!(from_hex("00ff10").unwrap(), vec![0, 255, 16]);
        assert!(from_hex("abc").is_err());
    }

    #[test]
    fn echte_antwort_wird_gelesen_und_geprueft() {
        let raw = base64_decode(RESOLVE_B64).unwrap();
        let out = parse_outputs(&raw).unwrap();
        assert_eq!(out.txos.len(), 1);
        let t = &out.txos[0];
        assert_eq!(t.txid(), "29213b0daf6f3aa860f02f6861370e3e72396ee0967cd51fcbc8b5336a3c0002");
        assert_eq!(t.nout, 0);
        assert_eq!(t.height, 1146775);
        assert_eq!(t.meta.short_url, "2525#74e");
        assert_eq!(t.meta.canonical_url, "@repostan#4/2525#74e");
        assert!(t.meta.is_controlling);
        assert_eq!(t.meta.effective_amount, 11011000000);
        let r = verify_and_build(t, &from_hex(TX_HEX).unwrap()).unwrap();
        assert_eq!(r.claim_id, "74e9985de8bb74aa370f379f0c67cbc7efd2648a");
        assert_eq!(r.name, "2525");
        assert_eq!(r.amount, 10_000_000);
        assert_eq!(r.info.kind, "stream");
        assert_eq!(r.info.title, "In the year 2525");
        assert_eq!(r.info.thumbnail_url, "https://i.imgur.com/hQQqYe0.jpg");
        assert_eq!(r.info.file_name, "ntyfive2.mp4");
        assert_eq!(r.info.size, 43344575);
        assert_eq!(r.info.media_type, "video/mp4");
        assert_eq!(
            r.info.sd_hash,
            "bf61641214583c870466459c4fb1dd3c6dd3985cd5661d53c511287bb4361ce398290f5e09b1f5b760c448572cf002ba"
        );
        // Anzeige-Reihenfolge; passt zur Kanal-URL "@repostan#4/..." (ID beginnt mit 4)
        assert_eq!(r.info.channel_id.as_deref(), Some("4f97d4081484dbe0693a9e5a0507339a65e13ab5"));
        assert_eq!(r.info.signature.as_ref().map(|s| s.len()), Some(64));
        assert_eq!((r.info.width, r.info.height, r.info.duration), (640, 352, 214));
        assert!(!r.info.tags.is_empty(), "Tags {:?}", r.info.tags);
    }

    fn pb_bytes(num: u32, data: &[u8]) -> Vec<u8> {
        let mut o = vec![((num << 3) | 2) as u8, data.len() as u8];
        o.extend_from_slice(data);
        o
    }

    #[test]
    fn sammlung_und_repost_nach_offiziellem_schema() {
        // Offizielles Schema (lbryio/types v2): collection = 3, repost = 4.
        let h1: Vec<u8> = (1..=20).collect();
        let h2: Vec<u8> = (21..=40).collect();
        let mut list = vec![0x08, 0x00]; // list_type = COLLECTION
        list.extend(pb_bytes(2, &pb_bytes(1, &h1)));
        list.extend(pb_bytes(2, &pb_bytes(1, &h2)));
        let mut claim = pb_bytes(3, &list);
        claim.extend(pb_bytes(8, b"Meine Liste"));
        let mut v = vec![0u8];
        v.extend(&claim);
        let i = decode_value(&v).unwrap();
        assert_eq!(i.kind, "collection");
        assert_eq!(i.title, "Meine Liste");
        assert_eq!(i.collection_type, 0);
        let mut r1 = h1.clone();
        r1.reverse();
        let mut r2 = h2.clone();
        r2.reverse();
        assert_eq!(i.collection_ids, vec![to_hex(&r1), to_hex(&r2)]);
        // Repost
        let mut v = vec![0u8];
        v.extend(pb_bytes(4, &pb_bytes(1, &h1)));
        let i = decode_value(&v).unwrap();
        assert_eq!(i.kind, "repost");
        assert_eq!(i.reposted_claim_id.as_deref(), Some(to_hex(&r1).as_str()));
        assert!(i.collection_ids.is_empty());
        // Leere Liste und kaputte Referenz stürzen nicht ab
        let mut v = vec![0u8];
        v.extend(pb_bytes(3, &[0x08, 0x00, 0x12, 0x05, 0x0a, 0x03, 1, 2, 3]));
        let i = decode_value(&v).unwrap();
        assert_eq!(i.kind, "collection");
        assert!(i.collection_ids.is_empty());
    }

    #[test]
    fn manipulierte_transaktion_wird_abgelehnt() {
        let raw = base64_decode(RESOLVE_B64).unwrap();
        let out = parse_outputs(&raw).unwrap();
        let mut tx = from_hex(TX_HEX).unwrap();
        let n = tx.len();
        tx[n / 2] ^= 0x01; // ein Bit im Titel/Wert ändern
        let e = verify_and_build(&out.txos[0], &tx).unwrap_err();
        assert!(e.contains("passt nicht"), "{e}");
    }

    #[test]
    fn falsche_ausgangsnummer_und_kaputte_daten() {
        let raw = base64_decode(RESOLVE_B64).unwrap();
        let mut t = parse_outputs(&raw).unwrap().txos.remove(0);
        t.nout = 7;
        assert!(verify_and_build(&t, &from_hex(TX_HEX).unwrap()).is_err());
        // Zufälliger Müll darf nie abstürzen
        let mut seed = 12345u32;
        for len in 0..200 {
            let junk: Vec<u8> = (0..len)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 24) as u8
                })
                .collect();
            let _ = parse_outputs(&junk);
            let _ = parse_tx(&junk);
            let _ = parse_claim_script(&junk);
            let _ = decode_value(&junk);
        }
        // abgeschnittene echte Daten
        for cut in 0..raw.len() {
            let _ = parse_outputs(&raw[..cut]);
        }
    }

    #[test]
    fn zahlungsskript_hinter_dem_claim() {
        let raw = from_hex(TX_HEX).unwrap();
        let tx = parse_tx(&raw).unwrap();
        let sc = parse_claim_script(&tx.outputs[0].script).unwrap();
        assert_eq!(sc.kind, ScriptKind::Claim);
        assert_eq!(to_hex(&sc.pay), "76a914673b8c74c4ed4f0d256948eafc5d24954afcab6888ac");
    }

    #[test]
    fn signatur_rundlauf_und_schluesselformen() {
        let privk = [7u8; 32];
        let pubk = crate::lbrykeys::public_from_private(&privk).unwrap();
        let first = [3u8; 32];
        let ch = [9u8; 20];
        let msg = b"nachricht".to_vec();
        let dg = crate::publish::signing_digest_outpoint(&first, 1, &ch, &msg);
        let sig = crate::lbrykeys::ecdsa_sign_compact(&privk, &dg).unwrap();
        let sd = SigData { first_input: first, first_vout: 1, chan_hash: ch, signature: sig, message: msg.clone() };
        assert!(signature_ok(&sd, &pubk));
        let mut bad_vout = sd.clone();
        bad_vout.first_vout = 0;
        assert!(!signature_ok(&bad_vout, &pubk));
        assert_eq!(signature_form(&sd, &pubk, &[]), Some(5));
        let mut bad = sd.clone();
        bad.message.push(1);
        assert!(!signature_ok(&bad, &pubk));
        let mut bad2 = sd.clone();
        bad2.first_input[0] ^= 1;
        assert!(!signature_ok(&bad2, &pubk));
        // 33-Byte-Schlüssel bleibt, DER-Form (Generator-Punkt G) wird auf 33 Byte gekürzt
        assert_eq!(channel_key_compressed(&pubk), Some(pubk));
        let mut spki = from_hex("3056301006072a8648ce3d020106052b8104000a034200").unwrap();
        spki.extend(from_hex("0479be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8").unwrap());
        assert_eq!(spki.len(), 88);
        assert_eq!(to_hex(&channel_key_compressed(&spki).unwrap()), "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798");
        assert!(channel_key_compressed(&[1, 2, 3]).is_none());
        // echter Claim aus den Testdaten liefert Signaturdaten
        let t = parse_outputs(&base64_decode(RESOLVE_B64).unwrap()).unwrap();
        let r = verify_and_build(&t.txos[0], &from_hex(TX_HEX).unwrap()).unwrap();
        let s = r.sig.expect("signiert");
        assert_eq!(s.signature.len(), 64);
        assert!(!s.message.is_empty());
    }

    #[test]
    fn signaturformen_werden_erkannt() {
        let privk = [11u8; 32];
        let pubk = crate::lbrykeys::public_from_private(&privk).unwrap();
        let first = [5u8; 32];
        let ch: [u8; 20] = core::array::from_fn(|i| i as u8 + 1);
        let msg = b"claim-nachricht".to_vec();
        let mut pay = vec![0x76u8, 0xa9, 20];
        pay.extend_from_slice(&[9u8; 20]);
        pay.extend_from_slice(&[0x88, 0xac]);
        let a = address25(&pay).unwrap();
        assert_eq!(a[0], 0x55);
        let rev: Vec<u8> = ch.iter().rev().copied().collect();
        let digests = [
            (1u8, sha256(&[&first[..], &ch[..], &msg[..]].concat())),
            (2, sha256(&[&a[..], &msg[..], &rev[..]].concat())),
            (3, sha256(&[&a[..], &msg[..], &ch[..]].concat())),
            (4, sha256(&[&first[..], &rev[..], &msg[..]].concat())),
            (5, sha256(&[&first[..], &1u32.to_le_bytes()[..], &ch[..], &msg[..]].concat())),
            (6, sha256(&[&first[..], &1u32.to_le_bytes()[..], &rev[..], &msg[..]].concat())),
        ];
        for (form, d) in digests {
            let sig = crate::lbrykeys::ecdsa_sign_compact(&privk, &d).unwrap();
            let sd = SigData { first_input: first, first_vout: 1, chan_hash: ch, signature: sig, message: msg.clone() };
            assert_eq!(signature_form(&sd, &pubk, &pay), Some(form));
            // mit fremdem Schlüssel oder veränderter Nachricht passt keine Form
            let other = crate::lbrykeys::public_from_private(&[12u8; 32]).unwrap();
            assert_eq!(signature_form(&sd, &other, &pay), None);
            let mut bad = sd.clone();
            bad.message.push(0);
            assert_eq!(signature_form(&bad, &pubk, &pay), None);
        }
        assert!(address25(&[1, 2, 3]).is_none());
    }
}
