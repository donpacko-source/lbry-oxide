//! Node-IDs (48 Byte, wie SHA-384) und XOR-Metrik.

use std::cmp::Ordering;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

pub const HASH_LEN: usize = 48;
pub const HASH_BITS: usize = HASH_LEN * 8;
pub type NodeId = [u8; HASH_LEN];

/// Zufallsbytes nur mit `std` (pro Prozess zufällig geseedetes SipHash).
/// Für Node-IDs und RPC-IDs ausreichend; für Kryptografie nicht gedacht.
pub fn random_bytes<const N: usize>() -> [u8; N] {
    let mut out = [0u8; N];
    let mut i = 0;
    let mut ctr: u64 = 0;
    while i < N {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(ctr);
        if let Ok(t) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            h.write_u128(t.as_nanos());
        }
        ctr += 1;
        for b in h.finish().to_le_bytes() {
            if i < N {
                out[i] = b;
                i += 1;
            }
        }
    }
    out
}

pub fn random_id() -> NodeId {
    random_bytes::<HASH_LEN>()
}

pub fn xor(a: &NodeId, b: &NodeId) -> NodeId {
    let mut o = [0u8; HASH_LEN];
    for i in 0..HASH_LEN {
        o[i] = a[i] ^ b[i];
    }
    o
}

pub fn leading_zero_bits(d: &NodeId) -> usize {
    let mut n = 0;
    for b in d {
        if *b == 0 {
            n += 8;
        } else {
            n += b.leading_zeros() as usize;
            break;
        }
    }
    n
}

/// 0 = nächster Bucket, `HASH_BITS - 1` = fernster. `None` bei identischer ID.
pub fn bucket_index(own: &NodeId, other: &NodeId) -> Option<usize> {
    let lz = leading_zero_bits(&xor(own, other));
    if lz >= HASH_BITS {
        None
    } else {
        Some(HASH_BITS - 1 - lz)
    }
}

/// Vergleicht, welcher von `a`/`b` näher an `key` liegt.
pub fn cmp_distance(key: &NodeId, a: &NodeId, b: &NodeId) -> Ordering {
    xor(key, a).cmp(&xor(key, b))
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn from_hex<const N: usize>(s: &str) -> Option<[u8; N]> {
    let s = s.trim();
    if s.len() != N * 2 || !s.is_ascii() {
        return None;
    }
    let mut out = [0u8; N];
    for i in 0..N {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zufall_ist_verschieden() {
        assert_ne!(random_id(), random_id());
    }

    #[test]
    fn bucket_und_distanz() {
        let a = [0u8; HASH_LEN];
        let mut b = [0u8; HASH_LEN];
        assert_eq!(bucket_index(&a, &b), None);
        b[HASH_LEN - 1] = 1;
        assert_eq!(bucket_index(&a, &b), Some(0));
        b[0] = 0x80;
        assert_eq!(bucket_index(&a, &b), Some(HASH_BITS - 1));
        let mut c = [0u8; HASH_LEN];
        c[HASH_LEN - 1] = 2;
        let mut d = [0u8; HASH_LEN];
        d[HASH_LEN - 1] = 1;
        assert_eq!(cmp_distance(&a, &d, &c), Ordering::Less);
    }

    #[test]
    fn hex_roundtrip() {
        let id = random_id();
        assert_eq!(from_hex::<HASH_LEN>(&hex(&id)), Some(id));
        assert_eq!(from_hex::<HASH_LEN>("abc"), None);
    }
}
