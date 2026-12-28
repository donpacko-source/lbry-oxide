//! Ablage fremder Einträge: Wer bietet welchen Schlüssel an?
//!
//! Auf einem Node, der Tag und Nacht läuft, sammeln sich Zehntausende. Fast jeder Schlüssel hat genau einen Anbieter, und es gibt
//! nur wenige Hundert Anbieter. Deshalb steht jeder Anbieter einmal in `who`, ein Eintrag ist nur dessen Nummer und die Zeit
//! (8 Byte), und vom Schlüssel reichen die ersten 16 Byte. Das sind im Mittel 60 Byte je Eintrag, mit Listen aus ganzen Hashes
//! waren es 350.

use crate::id::NodeId;
use std::collections::hash_map::{Entry as Place, HashMap};
use std::net::Ipv4Addr;
use std::time::{Duration, Instant};

/// Höchstzahl Peers je Hash; danach wird der älteste verdrängt.
pub const MAX_PEERS_PER_KEY: usize = 500;
/// Höchstzahl gespeicherter Einträge je IP (Schutz gegen Fluten).
pub const MAX_ENTRIES_PER_IP: usize = 20_000;
/// Höchstzahl gespeicherter Einträge insgesamt.
pub const MAX_STORE_TOTAL: usize = 400_000;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Who {
    pub node_id: NodeId,
    pub ip: Ipv4Addr,
    pub tcp_port: u16,
}

#[derive(Clone, Copy)]
struct Entry {
    /// Stelle in `Store::who`
    who: u32,
    /// Zehntelsekunden seit `Store::born`
    at: u32,
}

enum Slot {
    One(Entry),
    Many(Box<Vec<Entry>>),
}

impl Slot {
    fn list(&self) -> &[Entry] {
        match self {
            Slot::One(e) => std::slice::from_ref(e),
            Slot::Many(v) => v,
        }
    }
}

pub struct Store {
    born: Instant,
    map: HashMap<u128, Slot>,
    /// Anbieter und wie viele Einträge auf ihn zeigen (0 = Platz ist frei)
    who: Vec<(Who, u32)>,
    nr: HashMap<Who, u32>,
    free: Vec<u32>,
    per_ip: HashMap<Ipv4Addr, usize>,
    total: usize,
}

fn short(key: &NodeId) -> u128 {
    let mut a = [0u8; 16];
    a.copy_from_slice(&key[..16]);
    u128::from_be_bytes(a)
}

fn tenths(d: Duration) -> u32 {
    (d.as_millis() / 100).min(u32::MAX as u128) as u32
}

impl Default for Store {
    fn default() -> Store {
        Store { born: Instant::now(), map: HashMap::new(), who: Vec::new(), nr: HashMap::new(), free: Vec::new(), per_ip: HashMap::new(), total: 0 }
    }
}

impl Store {
    fn now(&self) -> u32 {
        tenths(self.born.elapsed())
    }

    fn who_add(&mut self, w: Who) -> u32 {
        *self.per_ip.entry(w.ip).or_insert(0) += 1;
        self.total += 1;
        if let Some(i) = self.nr.get(&w) {
            self.who[*i as usize].1 += 1;
            return *i;
        }
        let i = match self.free.pop() {
            Some(i) => {
                self.who[i as usize] = (w, 1);
                i
            }
            None => {
                self.who.push((w, 1));
                (self.who.len() - 1) as u32
            }
        };
        self.nr.insert(w, i);
        i
    }

    fn who_drop(&mut self, i: u32) {
        let (w, n) = &mut self.who[i as usize];
        let w = *w;
        *n -= 1;
        if *n == 0 {
            self.nr.remove(&w);
            self.free.push(i);
        }
        self.total -= 1;
        if let Some(c) = self.per_ip.get_mut(&w.ip) {
            *c -= 1;
            if *c == 0 {
                self.per_ip.remove(&w.ip);
            }
        }
    }

    /// Nimmt den Eintrag an Stelle `i` heraus. Ein Schlüssel ohne Einträge verschwindet ganz.
    fn take(&mut self, k: u128, i: usize) {
        let Place::Occupied(mut o) = self.map.entry(k) else { return };
        let e = match o.get_mut() {
            Slot::One(e) => {
                let e = *e;
                o.remove();
                e
            }
            Slot::Many(v) => {
                let e = v.remove(i);
                if let [last] = v[..] {
                    o.insert(Slot::One(last));
                }
                e
            }
        };
        self.who_drop(e.who);
    }

    /// `false`, wenn die Grenzen den Eintrag verbieten.
    pub fn insert(&mut self, key: &NodeId, w: Who) -> bool {
        let k = short(key);
        // Gleiche Node-ID: ersetzen statt verdoppeln.
        let old = self.map.get(&k).and_then(|s| s.list().iter().position(|e| self.who[e.who as usize].0.node_id == w.node_id));
        if let Some(i) = old {
            self.take(k, i);
        }
        if self.per_ip.get(&w.ip).is_some_and(|n| *n >= MAX_ENTRIES_PER_IP) || self.total >= MAX_STORE_TOTAL {
            return false;
        }
        if self.map.get(&k).is_some_and(|s| s.list().len() >= MAX_PEERS_PER_KEY) {
            self.take(k, 0);
        }
        let e = Entry { who: self.who_add(w), at: self.now() };
        match self.map.entry(k) {
            Place::Vacant(v) => {
                v.insert(Slot::One(e));
            }
            Place::Occupied(mut o) => match o.get_mut() {
                Slot::One(a) => {
                    let a = *a;
                    o.insert(Slot::Many(Box::new(vec![a, e])));
                }
                Slot::Many(v) => v.push(e),
            },
        }
        true
    }

    /// Alle Anbieter eines Schlüssels, die nicht abgelaufen sind.
    pub fn get(&self, key: &NodeId, ttl: Duration) -> Vec<Who> {
        let (now, ttl) = (self.now(), tenths(ttl));
        let list = self.map.get(&short(key)).map_or(&[][..], Slot::list);
        list.iter().filter(|e| now.saturating_sub(e.at) < ttl).map(|e| self.who[e.who as usize].0).collect()
    }

    /// Entfernt abgelaufene Einträge.
    pub fn purge(&mut self, ttl: Duration) {
        let (now, ttl) = (self.now(), tenths(ttl));
        let mut gone: Vec<u32> = Vec::new();
        self.map.retain(|_, s| {
            let mut keep = |e: &Entry| {
                let k = now.saturating_sub(e.at) < ttl;
                if !k {
                    gone.push(e.who);
                }
                k
            };
            match s {
                Slot::One(e) => keep(e),
                Slot::Many(v) => {
                    v.retain(&mut keep);
                    if let [last] = v[..] {
                        *s = Slot::One(last);
                        return true;
                    }
                    !v.is_empty()
                }
            }
        });
        gone.into_iter().for_each(|i| self.who_drop(i));
        // Nach einer Flut den Platz wieder hergeben
        if self.map.len() < self.map.capacity() / 4 {
            self.map.shrink_to(self.map.len() * 2);
        }
    }

    /// Einträge und der Arbeitsspeicher, den sie grob belegen.
    pub fn size(&self) -> (usize, usize) {
        let table = |cap: usize, each: usize| if cap == 0 { 0 } else { (cap * 8 / 7).next_power_of_two() * (each + 1) };
        let more: usize = self.map.values().map(|s| if let Slot::Many(v) = s { 40 + v.capacity() * 8 } else { 0 }).sum();
        (self.total, table(self.map.capacity(), std::mem::size_of::<(u128, Slot)>()) + more + self.who.capacity() * std::mem::size_of::<(Who, u32)>() + table(self.nr.capacity(), std::mem::size_of::<(Who, u32)>()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn who(ip: [u8; 4], id: u8) -> Who {
        Who { ip: Ipv4Addr::from(ip), tcp_port: 4444, node_id: [id; 48] }
    }

    fn key(i: u32) -> NodeId {
        let mut k = [0u8; 48];
        k[..4].copy_from_slice(&i.to_be_bytes());
        k
    }

    const DAY: Duration = Duration::from_secs(86_400);

    #[test]
    fn pro_hash_wird_der_aelteste_verdraengt() {
        let mut st = Store::default();
        let k = [9u8; 48];
        for i in 0..(MAX_PEERS_PER_KEY + 10) as u32 {
            assert!(st.insert(&k, Who { ip: Ipv4Addr::new(10, 0, (i / 250) as u8, (i % 250) as u8), tcp_port: 4444, node_id: key(i) }));
        }
        let have = st.get(&k, DAY);
        assert_eq!(have.len(), MAX_PEERS_PER_KEY);
        assert_eq!((have[0].node_id, have[MAX_PEERS_PER_KEY - 1].node_id), (key(10), key(MAX_PEERS_PER_KEY as u32 + 9)));
        assert_eq!((st.total, st.per_ip.values().sum::<usize>(), st.nr.len()), (MAX_PEERS_PER_KEY, MAX_PEERS_PER_KEY, MAX_PEERS_PER_KEY));
    }

    #[test]
    fn gleiche_node_id_ersetzt_statt_zu_verdoppeln() {
        let mut st = Store::default();
        let k = [1u8; 48];
        assert!(st.insert(&k, who([1, 2, 3, 4], 7)));
        assert!(st.insert(&k, who([1, 2, 3, 4], 7)));
        assert_eq!((st.total, st.get(&k, DAY).len()), (1, 1));
        // Umgezogen: die neue Adresse gilt, die alte ist weg
        assert!(st.insert(&k, who([4, 3, 2, 1], 7)));
        assert_eq!(st.get(&k, DAY), vec![who([4, 3, 2, 1], 7)]);
        assert_eq!((st.total, st.who.len(), st.nr.len(), st.per_ip.len()), (1, 1, 1, 1));
    }

    #[test]
    fn eine_ip_darf_den_store_nicht_fuellen() {
        let mut st = Store::default();
        let n = (0..(MAX_ENTRIES_PER_IP + 50) as u32).filter(|i| st.insert(&key(*i), who([6, 6, 6, 6], 1))).count();
        assert_eq!(n, MAX_ENTRIES_PER_IP);
        assert!(st.insert(&key(5), who([6, 6, 6, 6], 1)), "Erneuern geht auch an der Grenze");
        assert!(!st.insert(&key(900_000), who([6, 6, 6, 6], 1)));
        // eine andere IP ist davon nicht betroffen
        assert!(st.insert(&[255u8; 48], who([7, 7, 7, 7], 1)));
    }

    #[test]
    fn abgelaufene_eintraege_werden_ohne_abfrage_entfernt() {
        let mut st = Store::default();
        assert!(st.insert(&key(1), who([1, 1, 1, 1], 1)));
        assert!(st.insert(&key(2), who([2, 2, 2, 2], 2)));
        std::thread::sleep(Duration::from_millis(450));
        assert!(st.insert(&key(2), who([3, 3, 3, 3], 3)));
        let kurz = Duration::from_millis(300);
        assert_eq!((st.get(&key(1), kurz).len(), st.get(&key(2), kurz)), (0, vec![who([3, 3, 3, 3], 3)]));
        st.purge(kurz);
        assert_eq!((st.total, st.map.len(), st.per_ip.len(), st.nr.len()), (1, 1, 1, 1));
        std::thread::sleep(Duration::from_millis(450));
        st.purge(kurz);
        assert_eq!(st.total, 0);
        assert!(st.map.is_empty() && st.per_ip.is_empty() && st.nr.is_empty());
    }

    #[test]
    fn bleibt_klein() {
        assert_eq!(std::mem::size_of::<(u128, Slot)>(), 32);
        let mut st = Store::default();
        for i in 0..50_000u32 {
            let mut k = crate::id::random_id();
            k[40..44].copy_from_slice(&i.to_be_bytes());
            assert!(st.insert(&k, who([5, 5, (i % 7) as u8, (i % 200) as u8], (i % 200) as u8)));
        }
        let (n, b) = st.size();
        assert_eq!(n, 50_000);
        assert!(b < 50_000 * 60, "{b}");
        st.purge(Duration::ZERO);
        assert!(st.size().0 == 0 && st.map.capacity() < 100);
    }

    /// So hat der Node bis 0.8.0 abgelegt. Dieselben Aufträge müssen dieselben Antworten geben.
    #[derive(Default)]
    struct Old {
        map: HashMap<NodeId, Vec<(Who, Instant)>>,
        per_ip: HashMap<Ipv4Addr, usize>,
        total: usize,
    }

    impl Old {
        fn dec(&mut self, ip: Ipv4Addr) {
            self.total -= 1;
            let c = self.per_ip.get_mut(&ip).unwrap();
            *c -= 1;
            if *c == 0 {
                self.per_ip.remove(&ip);
            }
        }

        fn insert(&mut self, key: NodeId, w: Who, per_key: usize, per_ip: usize) -> bool {
            let mut gone = Vec::new();
            self.map.entry(key).or_default().retain(|p| {
                let same = p.0.node_id == w.node_id;
                if same {
                    gone.push(p.0.ip);
                }
                !same
            });
            gone.into_iter().for_each(|ip| self.dec(ip));
            if self.per_ip.get(&w.ip).copied().unwrap_or(0) >= per_ip || self.total >= MAX_STORE_TOTAL {
                return false;
            }
            let list = self.map.entry(key).or_default();
            let old = if list.len() >= per_key { Some(list.remove(0).0.ip) } else { None };
            list.push((w, Instant::now()));
            old.into_iter().for_each(|ip| self.dec(ip));
            self.total += 1;
            *self.per_ip.entry(w.ip).or_insert(0) += 1;
            true
        }
    }

    #[test]
    fn antwortet_wie_frueher() {
        let mut z = 0x9E37_79B9_7F4A_7C15u64;
        let mut wuerfel = |n: u64| {
            z ^= z << 13;
            z ^= z >> 7;
            z ^= z << 17;
            z % n
        };
        let (mut neu, mut alt) = (Store::default(), Old::default());
        for schritt in 0..120_000u32 {
            // Wenige Schlüssel mit vielen Anbietern, viele mit einem, dazu Umzüge derselben Node-ID
            let k = if wuerfel(3) == 0 { key(wuerfel(12) as u32) } else { key(1_000 + wuerfel(20_000) as u32) };
            let id = wuerfel(700) as u32;
            let w = Who { node_id: key(id), ip: Ipv4Addr::new(10, 1, (id % 9) as u8, wuerfel(2) as u8), tcp_port: 3333 + wuerfel(2) as u16 };
            assert_eq!(neu.insert(&k, w), alt.insert(k, w, MAX_PEERS_PER_KEY, MAX_ENTRIES_PER_IP), "Schritt {schritt}");
            if schritt % 50 == 0 {
                assert_eq!(neu.get(&k, DAY), alt.map[&k].iter().map(|x| x.0).collect::<Vec<_>>());
            }
        }
        assert_eq!((neu.total, &neu.per_ip), (alt.total, &alt.per_ip));
        for (k, l) in &alt.map {
            assert_eq!(neu.get(k, DAY), l.iter().map(|x| x.0).collect::<Vec<_>>());
        }
        assert_eq!(neu.map.len(), alt.map.values().filter(|l| !l.is_empty()).count());
        assert_eq!(neu.who.iter().map(|x| x.1 as usize).sum::<usize>(), neu.total);
        assert_eq!(neu.nr.len() + neu.free.len(), neu.who.len());
    }
}
