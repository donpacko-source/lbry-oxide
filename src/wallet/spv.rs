//! SPV-Grundlagen für LBRY: Header (112 Byte) prüfen und Merkle-Beweise rechnen, ohne fremde Bibliotheken.
//!
//! Regeln (aus lbrycrd src/lbry.cpp, src/pow.cpp, src/hash.cpp und dem lbry-sdk, die beide gleich rechnen):
//!   Block-Hash  = sha256d(Header)
//!   PoW-Hash    = sha256d( ripemd160(sha512(sha256d(Header))[..32]) || ripemd160(sha512(..)[32..]) )
//!   Schwierigkeit wird jeden Block neu berechnet aus Bits und Zeit der zwei vorherigen Blöcke.
//! Checkpoints: Hash je 1000 Header (sha256d über 112 000 Byte), Quelle lbry-sdk (MIT), bis Block 1 242 999.
#![allow(dead_code)]

use crate::claim::{ripemd160, sha256d, to_hex};
use crate::lbrykeys::sha512;
use std::cmp::Ordering;

pub const HEADER_SIZE: usize = 112;
pub const CHUNK: usize = 1000;
const CHECKPOINTS_TXT: &str = include_str!("checkpoints.txt");

/// 256-Bit-Zahl, höchstwertiges Byte zuerst.
pub type U = [u8; 32];

pub fn u_from_hex(h: &str) -> U {
    let v = crate::claim::from_hex(h).unwrap();
    let mut a = [0u8; 32];
    a.copy_from_slice(&v);
    a
}

/// Bitcoin-"Compact": (Wert, negativ, Überlauf).
pub fn from_compact(bits: u32) -> (U, bool, bool) {
    let exp = (bits >> 24) as i32;
    let mut m = bits & 0x007f_ffff;
    let negative = m != 0 && bits & 0x0080_0000 != 0;
    let mut v = [0u8; 32];
    let mut overflow = false;
    if exp <= 3 {
        m >>= 8 * (3 - exp) as u32;
        v[29] = (m >> 16) as u8;
        v[30] = (m >> 8) as u8;
        v[31] = m as u8;
    } else {
        let mb = [(m >> 16) as u8, (m >> 8) as u8, m as u8];
        for (k, b) in mb.iter().enumerate() {
            let idx = 32 + k as i32 - exp;
            if idx < 0 {
                if *b != 0 {
                    overflow = true;
                }
            } else if idx < 32 {
                v[idx as usize] = *b;
            }
        }
    }
    (v, negative, overflow)
}

pub fn to_compact(v: &U) -> u32 {
    let first = v.iter().position(|b| *b != 0);
    let Some(f) = first else { return 0 };
    let mut size = 32 - f;
    let mut compact: u32 = if size <= 3 {
        let mut x = 0u32;
        for b in &v[f..] {
            x = (x << 8) | *b as u32;
        }
        x << (8 * (3 - size) as u32)
    } else {
        (v[f] as u32) << 16 | (v[f + 1] as u32) << 8 | v[f + 2] as u32
    };
    if compact & 0x0080_0000 != 0 {
        compact >>= 8;
        size += 1;
    }
    compact | (size as u32) << 24
}

fn mul_small(v: &U, k: u64) -> U {
    let mut out = [0u8; 32];
    let mut carry: u128 = 0;
    for i in (0..32).rev() {
        let x = v[i] as u128 * k as u128 + carry;
        out[i] = x as u8;
        carry = x >> 8;
    }
    out
}

fn div_small(v: &U, k: u64) -> U {
    let mut out = [0u8; 32];
    let mut rem: u128 = 0;
    for i in 0..32 {
        let x = (rem << 8) | v[i] as u128;
        out[i] = (x / k as u128) as u8;
        rem = x % k as u128;
    }
    out
}

pub struct Params {
    pub pow_limit: U,
    pub genesis_hash: U, // interne Reihenfolge
    pub timespan: i64,   // 150
    pub checkpoints: Vec<[u8; 32]>, // Hash für Chunk i (Höhen i*1000..), interne Reihenfolge
}

impl Params {
    pub fn mainnet() -> Params {
        let mut cps = Vec::new();
        for (i, l) in CHECKPOINTS_TXT.lines().enumerate() {
            let (h, x) = l.split_once(' ').unwrap();
            assert_eq!(h.parse::<usize>().unwrap(), i * CHUNK);
            let mut b = u_from_hex(x);
            b.reverse();
            cps.push(b);
        }
        let mut g = u_from_hex("9c89283ba0f3227f6c03b70216b9f665f0118d5e0fa729cedf4fb34d6a34f463");
        g.reverse();
        Params {
            pow_limit: u_from_hex("0000ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"),
            genesis_hash: g,
            timespan: 150,
            checkpoints: cps,
        }
    }

    /// Erste Höhe, ab der es keine Checkpoints mehr gibt (dort wird jeder Header voll geprüft).
    pub fn checkpointed_until(&self) -> usize {
        self.checkpoints.len() * CHUNK
    }

    /// Bits des nächsten Blocks, aus Bits/Zeit des letzten und der Zeit des vorletzten Blocks (lbry.cpp).
    pub fn next_bits(&self, prev_bits: u32, last_time: i64, first_time: i64) -> u32 {
        let t = self.timespan;
        let actual = last_time - first_time;
        let mut m = t + (actual - t) / 8;
        let min = t - t / 8;
        let max = t + t / 2;
        if m < min {
            m = min;
        } else if m > max {
            m = max;
        }
        let (target, _, _) = from_compact(prev_bits);
        let mut n = div_small(&mul_small(&target, m as u64), t as u64);
        if n > self.pow_limit {
            n = self.pow_limit;
        }
        to_compact(&n)
    }
}

pub fn version(h: &[u8]) -> i32 {
    i32::from_le_bytes(h[0..4].try_into().unwrap())
}
pub fn prev_hash(h: &[u8]) -> [u8; 32] {
    h[4..36].try_into().unwrap()
}
pub fn merkle_root(h: &[u8]) -> [u8; 32] {
    h[36..68].try_into().unwrap()
}
pub fn time(h: &[u8]) -> u32 {
    u32::from_le_bytes(h[100..104].try_into().unwrap())
}
pub fn bits(h: &[u8]) -> u32 {
    u32::from_le_bytes(h[104..108].try_into().unwrap())
}

pub fn block_hash(h: &[u8]) -> [u8; 32] {
    sha256d(h)
}

/// Als Zahl (höchstwertiges Byte zuerst), damit sie mit dem Ziel verglichen werden kann.
pub fn pow_hash(h: &[u8]) -> U {
    let s = sha256d(h);
    let big = sha512(&s);
    let a = ripemd160(&big[..32]);
    let b = ripemd160(&big[32..]);
    let mut cat = a.to_vec();
    cat.extend_from_slice(&b);
    let mut r = sha256d(&cat);
    r.reverse();
    r
}

/// Prüft einen Header. `prev` ist der Header davor, `prevprev` der davor (für die Schwierigkeit).
pub fn check_header(p: &Params, raw: &[u8], prev: Option<&[u8]>, prevprev: Option<&[u8]>) -> Result<(), String> {
    if raw.len() != HEADER_SIZE {
        return Err("Header hat nicht 112 Byte".into());
    }
    let (target, neg, over) = from_compact(bits(raw));
    if neg || over || target == [0u8; 32] || target > p.pow_limit {
        return Err("Schwierigkeit (Bits) ungültig".into());
    }
    match prev {
        None => {
            if block_hash(raw) != p.genesis_hash {
                return Err("Startblock stimmt nicht".into());
            }
        }
        Some(pv) => {
            if prev_hash(raw) != block_hash(pv) {
                return Err("Verknüpfung mit dem Vorgänger stimmt nicht".into());
            }
            let first_time = prevprev.map(time).unwrap_or_else(|| time(pv)) as i64;
            let want = p.next_bits(bits(pv), time(pv) as i64, first_time);
            if bits(raw) != want {
                return Err(format!("Schwierigkeit {:08x}, erwartet {:08x}", bits(raw), want));
            }
        }
    }
    if pow_hash(raw).cmp(&target) == Ordering::Greater {
        return Err("Arbeitsnachweis (PoW) reicht nicht".into());
    }
    Ok(())
}

/// Prüft einen Block von 1000 Headern gegen den Checkpoint.
pub fn check_chunk(p: &Params, index: usize, chunk: &[u8]) -> Result<(), String> {
    let want = p.checkpoints.get(index).ok_or("kein Checkpoint")?;
    if chunk.len() != CHUNK * HEADER_SIZE || sha256d(chunk) != *want {
        return Err(format!("Checkpoint-Abweichung bei Höhe {}", index * CHUNK));
    }
    Ok(())
}

/// Wurzel aus Transaktions-Hash (interne Reihenfolge), Position und Zweig (Geschwister, interne Reihenfolge).
pub fn merkle_root_from_branch(txid: [u8; 32], pos: u64, branch: &[[u8; 32]]) -> [u8; 32] {
    let mut h = txid;
    for (i, sib) in branch.iter().enumerate() {
        let mut cat = Vec::with_capacity(64);
        if (pos >> i) & 1 == 1 {
            cat.extend_from_slice(sib);
            cat.extend_from_slice(&h);
        } else {
            cat.extend_from_slice(&h);
            cat.extend_from_slice(sib);
        }
        h = sha256d(&cat);
    }
    h
}

pub fn hex_internal(b: &[u8; 32]) -> String {
    let mut r = *b;
    r.reverse();
    to_hex(&r)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn genesis() -> Vec<u8> {
        let mut h = Vec::new();
        h.extend_from_slice(&1i32.to_le_bytes());
        h.extend_from_slice(&[0u8; 32]);
        let mut m = u_from_hex("b8211c82c3d15bcd78bba57005b86fed515149a53a425eb592c07af99fe559cc");
        m.reverse();
        h.extend_from_slice(&m);
        let mut ct = [0u8; 32];
        ct[31] = 1;
        ct.reverse();
        h.extend_from_slice(&ct);
        h.extend_from_slice(&1446058291u32.to_le_bytes());
        h.extend_from_slice(&0x1f00ffffu32.to_le_bytes());
        h.extend_from_slice(&1287u32.to_le_bytes());
        h
    }

    #[test]
    fn startblock_stimmt_mit_lbrycrd() {
        let p = Params::mainnet();
        let g = genesis();
        assert_eq!(g.len(), 112);
        assert_eq!(hex_internal(&block_hash(&g)), "9c89283ba0f3227f6c03b70216b9f665f0118d5e0fa729cedf4fb34d6a34f463");
        // PoW-Funktion: der Startblock wurde mit Nonce 1287 für 2^-16 Wahrscheinlichkeit geschürft
        check_header(&p, &g, None, None).unwrap();
        // ein verändertes Nonce besteht (mit sehr hoher Wahrscheinlichkeit) nicht
        let mut bad = g.clone();
        bad[108] ^= 1;
        assert!(check_header(&p, &bad, None, None).is_err());
        assert_eq!(p.checkpoints.len(), 1243);
        assert_eq!(p.checkpointed_until(), 1_243_000);
    }

    #[test]
    fn compact_umrechnung() {
        let (t, n, o) = from_compact(0x1f00ffff);
        assert!(!n && !o);
        assert_eq!(to_hex(&t), format!("{}{}{}", "0000", "ffff", "0".repeat(56)).get(..64).unwrap().to_string());
        assert_eq!(to_compact(&t), 0x1f00ffff);
        for bits in [0x1d00ffffu32, 0x1b0404cb, 0x1a05db8b, 0x03123456, 0x1c654321, 0x1f00ffff, 0x1e0fffff] {
            let (v, n, o) = from_compact(bits);
            assert!(!n && !o);
            assert_eq!(to_compact(&v), bits, "{bits:08x}");
        }
        // bekannte Bitcoin-Werte
        assert_eq!(to_hex(&from_compact(0x1d00ffff).0), "00000000ffff0000000000000000000000000000000000000000000000000000");
        assert!(from_compact(0x04923456).1); // negativ
        assert!(from_compact(0xff123456).2); // Überlauf
    }

    #[test]
    fn schwierigkeit_pro_block() {
        let p = Params::mainnet();
        // genau 150 s: unverändert
        assert_eq!(p.next_bits(0x1d00ffff, 1150, 1000), 0x1d00ffff);
        // Erwartungswerte (unabhängig in Python mit Ganzzahlen nachgerechnet, siehe Testdatei-Kommentar)
        for (bits, dt, want) in include!("spv_vectors.in") {
            assert_eq!(p.next_bits(bits, 1000 + dt, 1000), want, "bits {bits:08x} dt {dt}");
        }
        // nie leichter als das Limit
        assert_eq!(p.next_bits(0x1f00ffff, 100000, 0), 0x1f00ffff);
    }

    #[test]
    fn merkle_beweis() {
        // Baum mit 5 Blättern (Bitcoin-Stil: letzte Zeile wird verdoppelt), Beweis für jedes Blatt
        let leaves: Vec<[u8; 32]> = (0..5u8).map(|i| sha256d(&[i])).collect();
        let mut level = leaves.clone();
        let mut levels = vec![level.clone()];
        while level.len() > 1 {
            if level.len() % 2 == 1 {
                level.push(*level.last().unwrap());
            }
            level = level.chunks(2).map(|c| { let mut x = c[0].to_vec(); x.extend_from_slice(&c[1]); sha256d(&x) }).collect();
            levels.push(level.clone());
        }
        let root = level[0];
        for pos in 0..5usize {
            let mut branch = Vec::new();
            let mut idx = pos;
            for l in &levels[..levels.len() - 1] {
                let mut l = l.clone();
                if l.len() % 2 == 1 {
                    l.push(*l.last().unwrap());
                }
                branch.push(l[idx ^ 1]);
                idx /= 2;
            }
            assert_eq!(merkle_root_from_branch(leaves[pos], pos as u64, &branch), root, "pos {pos}");
            // falsche Position oder falscher Zweig -> andere Wurzel
            if pos != 4 {
                // (beim doppelten letzten Blatt ist der Nachbar eine Kopie, dort ändert das nichts)
                assert_ne!(merkle_root_from_branch(leaves[pos], (pos as u64) ^ 1, &branch), root);
            }
            let mut wrong = branch.clone();
            wrong[0][0] ^= 1;
            assert_ne!(merkle_root_from_branch(leaves[pos], pos as u64, &wrong), root);
        }
    }
}
