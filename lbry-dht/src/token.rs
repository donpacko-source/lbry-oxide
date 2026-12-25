//! Store-Tokens.
//!
//! Das Token ist für die Gegenseite undurchsichtig: Sie bekommt es in der
//! `findValue`-Antwort und schickt es unverändert im `store` zurück. Das
//! Format ist deshalb nicht Teil der Wire-Kompatibilität. Lbrynet nutzt
//! SHA-384(secret || ip) mit Secret-Rotation; hier wird dasselbe Prinzip mit
//! per-Prozess-zufälligem SipHash umgesetzt (nur `std`). Wer `sha2` im Projekt
//! hat, kann `compute` durch SHA-384 ersetzen, ohne dass sich Kompatibilität ändert.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::net::Ipv4Addr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const TOKEN_LEN: usize = 48;
const ROTATE_EVERY: Duration = Duration::from_secs(300);

struct State {
    current: RandomState,
    previous: Option<RandomState>,
    rotated_at: Instant,
}

pub struct TokenManager {
    state: Mutex<State>,
}

fn compute(secret: &RandomState, ip: Ipv4Addr) -> Vec<u8> {
    let mut out = Vec::with_capacity(TOKEN_LEN);
    for i in 0u8..6 {
        let mut h = secret.build_hasher();
        h.write_u8(i);
        h.write(&ip.octets());
        out.extend_from_slice(&h.finish().to_le_bytes());
    }
    out
}

impl TokenManager {
    pub fn new() -> Self {
        TokenManager {
            state: Mutex::new(State {
                current: RandomState::new(),
                previous: None,
                rotated_at: Instant::now(),
            }),
        }
    }

    fn rotate_if_due(st: &mut State) {
        if st.rotated_at.elapsed() >= ROTATE_EVERY {
            let old = std::mem::replace(&mut st.current, RandomState::new());
            st.previous = Some(old);
            st.rotated_at = Instant::now();
        }
    }

    pub fn generate(&self, ip: Ipv4Addr) -> Vec<u8> {
        let mut st = self.state.lock().unwrap();
        Self::rotate_if_due(&mut st);
        compute(&st.current, ip)
    }

    pub fn verify(&self, ip: Ipv4Addr, token: &[u8]) -> bool {
        let mut st = self.state.lock().unwrap();
        Self::rotate_if_due(&mut st);
        if compute(&st.current, ip) == token {
            return true;
        }
        st.previous.as_ref().map_or(false, |p| compute(p, ip) == token)
    }

    #[cfg(test)]
    fn force_rotate(&self) {
        let mut st = self.state.lock().unwrap();
        st.rotated_at = Instant::now() - ROTATE_EVERY;
        Self::rotate_if_due(&mut st);
    }
}

impl Default for TokenManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_gilt_nur_fuer_gleiche_ip() {
        let m = TokenManager::new();
        let a = Ipv4Addr::new(1, 2, 3, 4);
        let b = Ipv4Addr::new(1, 2, 3, 5);
        let t = m.generate(a);
        assert_eq!(t.len(), TOKEN_LEN);
        assert!(m.verify(a, &t));
        assert!(!m.verify(b, &t));
        assert!(!m.verify(a, b"quatsch"));
    }

    #[test]
    fn token_ueberlebt_eine_rotation_aber_nicht_zwei() {
        let m = TokenManager::new();
        let ip = Ipv4Addr::new(9, 9, 9, 9);
        let t = m.generate(ip);
        m.force_rotate();
        assert!(m.verify(ip, &t));
        m.force_rotate();
        assert!(!m.verify(ip, &t));
    }
}
