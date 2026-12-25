//! Routing-Tabelle: ein k-Bucket pro Präfixlänge (384 Stück), LRU-sortiert,
//! mit kleinem Replacement-Cache. Die interne Struktur ist von außen nicht
//! sichtbar und hat keinen Einfluss auf die Wire-Kompatibilität.

use crate::id::{bucket_index, cmp_distance, NodeId, HASH_BITS};
use std::collections::VecDeque;
use std::net::SocketAddrV4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contact {
    pub id: NodeId,
    pub addr: SocketAddrV4,
}

pub struct RoutingTable {
    own: NodeId,
    k: usize,
    buckets: Vec<VecDeque<Contact>>,
    cache: Vec<VecDeque<Contact>>,
}

impl RoutingTable {
    pub fn new(own: NodeId, k: usize) -> Self {
        RoutingTable {
            own,
            k,
            buckets: (0..HASH_BITS).map(|_| VecDeque::new()).collect(),
            cache: (0..HASH_BITS).map(|_| VecDeque::new()).collect(),
        }
    }

    /// `true`, wenn der Kontakt in einem Bucket gelandet ist.
    pub fn add(&mut self, c: Contact) -> bool {
        let Some(i) = bucket_index(&self.own, &c.id) else {
            return false;
        };
        if c.addr.port() == 0 || c.addr.ip().is_unspecified() {
            return false;
        }
        // Gleiche Adresse mit neuer ID: Der Eintrag mit der alten ID ist veraltet (Neustart) oder gefälscht.
        // Er wird entfernt, damit eine Adresse nicht mehrere Plätze belegt.
        for b in self.buckets.iter_mut() {
            b.retain(|x| x.addr != c.addr || x.id == c.id);
        }
        for b in self.cache.iter_mut() {
            b.retain(|x| x.addr != c.addr || x.id == c.id);
        }
        let bucket = &mut self.buckets[i];
        if let Some(pos) = bucket.iter().position(|x| x.id == c.id) {
            bucket.remove(pos);
            bucket.push_back(c);
            return true;
        }
        if bucket.len() < self.k {
            bucket.push_back(c);
            return true;
        }
        let cache = &mut self.cache[i];
        cache.retain(|x| x.id != c.id);
        cache.push_back(c);
        while cache.len() > self.k {
            cache.pop_front();
        }
        false
    }

    /// `true`, wenn genau dieser Kontakt (ID und Adresse) schon in einem Bucket liegt.
    pub fn knows(&self, id: &NodeId, addr: &SocketAddrV4) -> bool {
        let Some(i) = bucket_index(&self.own, id) else {
            return false;
        };
        self.buckets[i].iter().any(|x| &x.id == id && &x.addr == addr)
    }

    pub fn remove(&mut self, id: &NodeId) {
        let Some(i) = bucket_index(&self.own, id) else {
            return;
        };
        if let Some(pos) = self.buckets[i].iter().position(|x| &x.id == id) {
            self.buckets[i].remove(pos);
            if let Some(next) = self.cache[i].pop_back() {
                self.buckets[i].push_back(next);
            }
        }
    }

    pub fn closest(&self, key: &NodeId, n: usize, exclude: Option<&NodeId>) -> Vec<Contact> {
        let mut all: Vec<Contact> = self
            .buckets
            .iter()
            .flatten()
            .filter(|c| Some(&c.id) != exclude)
            .copied()
            .collect();
        all.sort_by(|a, b| cmp_distance(key, &a.id, &b.id));
        all.truncate(n);
        all
    }

    pub fn all(&self) -> Vec<Contact> {
        self.buckets.iter().flatten().copied().collect()
    }

    pub fn len(&self) -> usize {
        self.buckets.iter().map(|b| b.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    fn contact(last: u8, port: u16) -> Contact {
        let mut id = [0u8; 48];
        id[47] = last;
        Contact { id, addr: SocketAddrV4::new(Ipv4Addr::new(10, 0, 0, last), port) }
    }

    #[test]
    fn gleiche_adresse_neue_id_ersetzt_den_alten_eintrag() {
        let mut t = RoutingTable::new([0u8; 48], 8);
        let a = contact(5, 4444);
        assert!(t.add(a.clone()));
        let mut b = a.clone();
        b.id[47] = 6; // gleiche Adresse, andere ID
        assert!(t.add(b.clone()));
        assert_eq!(t.len(), 1);
        assert!(!t.knows(&a.id, &a.addr));
        assert!(t.knows(&b.id, &b.addr));
        // andere Adresse (anderer Port) bleibt daneben bestehen
        let mut c = contact(7, 4444);
        c.addr = SocketAddrV4::new(*a.addr.ip(), 5555);
        assert!(t.add(c));
        assert_eq!(t.len(), 2);
    }

    #[test]
    fn hinzufuegen_closest_und_remove() {
        let mut t = RoutingTable::new([0u8; 48], 8);
        for i in 1..=5u8 {
            assert!(t.add(contact(i, 4444)));
        }
        assert_eq!(t.len(), 5);
        let key = contact(3, 1).id;
        let c = t.closest(&key, 2, None);
        assert_eq!(c[0].id, key);
        t.remove(&key);
        assert_eq!(t.len(), 4);
        assert!(!t.add(Contact { id: [0u8; 48], addr: contact(1, 1).addr }));
        assert!(!t.add(contact(9, 0)));
    }

    #[test]
    fn voller_bucket_nutzt_replacement_cache() {
        let mut t = RoutingTable::new([0u8; 48], 2);
        // 4, 5, 6, 7 landen alle im selben Bucket (Präfix 0...0 1xx)
        assert!(t.add(contact(4, 1)));
        assert!(t.add(contact(5, 1)));
        assert!(!t.add(contact(6, 1)));
        assert_eq!(t.len(), 2);
        t.remove(&contact(4, 1).id);
        assert_eq!(t.len(), 2); // 6 rückt aus dem Cache nach
    }
}
