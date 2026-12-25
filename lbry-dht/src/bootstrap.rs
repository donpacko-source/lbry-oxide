//! Bootstrap ohne zentrale Seed-Server.
//!
//! Ein Node findet ins Netz über drei Quellen, die sich ergänzen:
//!   1. Seed-Liste (Hostnamen oder IPs, eine pro Zeile, `#` = Kommentar). Tote
//!      Hostnamen werden übersprungen, statt den Start zu blockieren.
//!   2. Peer-Cache: die beim letzten Lauf bekannten Kontakte. Wer das Netz
//!      einmal gesehen hat, braucht danach keinen festen Seed mehr.
//!   3. Eigene Nodes mit öffentlicher IP, die als Seed dienen (`probe serve`).

use crate::id::{from_hex, hex, NodeId, HASH_LEN};
use crate::node::Node;
use crate::routing::Contact;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::net::{SocketAddr, SocketAddrV4, ToSocketAddrs};
use std::path::Path;
use std::thread;

/// Liest eine Seed-Liste. Zeilen, die sich nicht auflösen lassen (oder nur
/// IPv6 liefern), werden ignoriert. `Port` fehlt -> 4444.
pub fn parse_seeds(text: &str) -> Vec<SocketAddrV4> {
    let mut out: Vec<SocketAddrV4> = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let target = if line.contains(':') { line.to_string() } else { format!("{line}:4444") };
        if let Ok(mut it) = target.to_socket_addrs() {
            if let Some(v4) = it.find_map(|a| match a {
                SocketAddr::V4(v) => Some(v),
                _ => None,
            }) {
                if !out.contains(&v4) {
                    out.push(v4);
                }
            }
        }
    }
    out
}

pub fn load_seeds(path: &Path) -> Vec<SocketAddrV4> {
    fs::read_to_string(path).map(|t| parse_seeds(&t)).unwrap_or_default()
}

/// Cache-Format: eine Zeile pro Kontakt, `ip:port node-id-hex`.
pub fn save_contacts(path: &Path, contacts: &[Contact]) -> io::Result<()> {
    let mut s = String::new();
    for c in contacts {
        s.push_str(&format!("{} {}\n", c.addr, hex(&c.id)));
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, s)?;
    fs::rename(&tmp, path)
}

pub fn load_contacts(path: &Path) -> Vec<Contact> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|l| {
            let (addr, id) = l.split_once(' ')?;
            Some(Contact { addr: addr.parse().ok()?, id: from_hex::<HASH_LEN>(id)? })
        })
        .collect()
}

/// Stabile Node-ID über Neustarts: aus Datei lesen, sonst neu würfeln und speichern.
pub fn load_or_create_node_id(path: &Path) -> NodeId {
    if let Ok(t) = fs::read_to_string(path) {
        if let Some(id) = from_hex::<HASH_LEN>(&t) {
            return id;
        }
    }
    let id = crate::id::random_id();
    let _ = fs::write(path, hex(&id));
    id
}

const PING_BATCH: usize = 32;

impl Node {
    /// Kontakte, die dieser Node aktuell kennt.
    pub fn contacts(&self) -> Vec<Contact> {
        self.routing_snapshot()
    }

    pub fn save_peers(&self, path: &Path) -> io::Result<usize> {
        let c = self.contacts();
        save_contacts(path, &c)?;
        Ok(c.len())
    }

    /// Pingt alle Kandidaten parallel (in Blöcken) und liefert die erreichbaren.
    fn ping_all(&self, addrs: &[SocketAddrV4]) -> Vec<SocketAddrV4> {
        let mut alive = Vec::new();
        for chunk in addrs.chunks(PING_BATCH) {
            let results: Vec<Option<SocketAddrV4>> = thread::scope(|s| {
                let hs: Vec<_> = chunk
                    .iter()
                    .map(|&a| s.spawn(move || self.ping(a).ok().map(|_| a)))
                    .collect();
                hs.into_iter().map(|h| h.join().unwrap_or(None)).collect()
            });
            alive.extend(results.into_iter().flatten());
        }
        alive
    }

    /// Bootstrap aus Seeds und Peer-Cache. Gibt die Zahl der erreichbaren
    /// Kandidaten zurück, speichert danach die Tabelle in den Cache.
    pub fn bootstrap_persistent(&self, seeds: &[SocketAddrV4], cache: Option<&Path>) -> usize {
        let mut cand: Vec<SocketAddrV4> = seeds.to_vec();
        if let Some(p) = cache {
            let mut seen: HashSet<SocketAddrV4> = cand.iter().copied().collect();
            for c in load_contacts(p) {
                if seen.insert(c.addr) {
                    cand.push(c.addr);
                }
            }
        }
        let alive = self.ping_all(&cand);
        if !alive.is_empty() {
            self.iterative_find_self();
        }
        if let Some(p) = cache {
            let _ = self.save_peers(p);
        }
        alive.len()
    }
}

#[allow(dead_code)]
fn _assert_types(_: NodeId) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn seed_liste_wird_geparst_und_tote_eintraege_sind_egal() {
        let t = "# Kommentar\n127.0.0.1:5000\n127.0.0.1   # Standardport\n\nkein-solcher-host.invalid:4444\n127.0.0.1:5000\n";
        let s = parse_seeds(t);
        assert_eq!(
            s,
            vec![
                SocketAddrV4::new(Ipv4Addr::LOCALHOST, 5000),
                SocketAddrV4::new(Ipv4Addr::LOCALHOST, 4444)
            ]
        );
    }

    #[test]
    fn node_id_bleibt_stabil() {
        let dir = std::env::temp_dir().join(format!("lbrydht-id-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("id.txt");
        let a = load_or_create_node_id(&p);
        assert_eq!(a, load_or_create_node_id(&p));
        fs::write(&p, "kaputt").unwrap();
        assert_ne!(a, load_or_create_node_id(&p));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cache_roundtrip_und_kaputte_zeilen() {
        let dir = std::env::temp_dir().join(format!("lbrydht-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("peers.txt");
        let a = Contact { id: [7u8; 48], addr: SocketAddrV4::new(Ipv4Addr::new(1, 2, 3, 4), 4444) };
        save_contacts(&p, &[a]).unwrap();
        let mut f = fs::read_to_string(&p).unwrap();
        f.push_str("muell\n1.2.3.4:1 zzzz\n");
        fs::write(&p, f).unwrap();
        assert_eq!(load_contacts(&p), vec![a]);
        assert!(load_contacts(&dir.join("gibt-es-nicht")).is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
