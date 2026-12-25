//! Interop-Werkzeug: prüft die DHT-Schicht gegen echte lbrynet-Nodes.
//!
//!   probe ping      <host:port>                  -> welcher Key-Stil wird beantwortet?
//!   probe findnode  <host:port> [hex96]          -> Kontakte eines Nodes
//!   probe findvalue <host:port> <hex96>          -> Token, Kontakte, Peers, Seiten
//!   probe lookup    <seed host:port> <hex96>     -> iterative Suche nach Peers eines Blobs
//!   probe serve     <bind ip:port> <tcp-port> [--seeds datei] [--peers datei] [seed ...]
//!                   Node laufen lassen. Mit öffentlicher IP ist das ein Bootstrap-Node.
//!                   --seeds  Seed-Liste (Hostnamen/IPs, eine pro Zeile)
//!                   --peers  Peer-Cache: wird beim Start gelesen und regelmäßig gespeichert
//!
//! Optionen (überall): --ints  Root-Keys als Integer senden (älteres Format)

use lbry_dht::id::{from_hex, hex, random_id, NodeId, HASH_LEN};
use lbry_dht::node::{Config, Node};
use lbry_dht::KeyStyle;
use std::net::{SocketAddr, SocketAddrV4, ToSocketAddrs};
use std::process::exit;
use std::time::Duration;

fn resolve(s: &str) -> SocketAddrV4 {
    s.to_socket_addrs()
        .ok()
        .and_then(|mut it| {
            it.find_map(|a| match a {
                SocketAddr::V4(v) => Some(v),
                _ => None,
            })
        })
        .unwrap_or_else(|| die(&format!("Adresse nicht auflösbar (nur IPv4): {s}")))
}

fn die(msg: &str) -> ! {
    eprintln!("{msg}");
    exit(2)
}

fn key_arg(s: Option<&String>) -> NodeId {
    match s {
        Some(h) => from_hex::<HASH_LEN>(h).unwrap_or_else(|| die("Hash muss 96 Hex-Zeichen (48 Byte) lang sein")),
        None => random_id(),
    }
}

fn start(style: KeyStyle, bind: &str, peer_port: u16) -> Node {
    let mut cfg = Config::new(resolve(bind));
    cfg.key_style = style;
    cfg.peer_port = peer_port;
    cfg.rpc_timeout = Duration::from_secs(4);
    Node::start(cfg).unwrap_or_else(|e| die(&format!("Socket-Fehler: {e}")))
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let ints = if let Some(i) = args.iter().position(|a| a == "--ints") {
        args.remove(i);
        true
    } else {
        false
    };
    let style = if ints { KeyStyle::Int } else { KeyStyle::Bytes };
    let cmd = args.first().map(String::as_str).unwrap_or("");

    match cmd {
        "ping" => {
            let target = resolve(args.get(1).unwrap_or_else(|| die("ping <host:port>")));
            for (name, st) in [("Byte-String-Keys (Spezifikation)", KeyStyle::Bytes), ("Integer-Keys (alt)", KeyStyle::Int)] {
                let n = start(st, "0.0.0.0:0", 3333);
                match n.ping(target) {
                    Ok(id) => {
                        println!("OK  {name}\n    Node-ID des Ziels: {}", hex(&id));
                        return;
                    }
                    Err(e) => println!("--  {name}: {e}"),
                }
            }
            println!("Keine Antwort. Läuft der Daemon / ist UDP 4444 erreichbar?");
            exit(1);
        }
        "findnode" => {
            let target = resolve(args.get(1).unwrap_or_else(|| die("findnode <host:port> [hex96]")));
            let key = key_arg(args.get(2));
            let n = start(style, "0.0.0.0:0", 3333);
            match n.find_node(target, key) {
                Ok(list) => {
                    println!("{} Kontakte:", list.len());
                    for c in list {
                        println!("  {}  {}", c.addr, &hex(&c.id)[..16]);
                    }
                }
                Err(e) => die(&format!("Fehler: {e}")),
            }
        }
        "findvalue" => {
            let target = resolve(args.get(1).unwrap_or_else(|| die("findvalue <host:port> <hex96>")));
            let key = key_arg(args.get(2));
            let n = start(style, "0.0.0.0:0", 3333);
            match n.find_value(target, key, None) {
                Ok(fv) => {
                    println!("protocolVersion: {}", fv.protocol_version);
                    println!("Token: {} Byte", fv.token.as_ref().map_or(0, |t| t.len()));
                    println!("Seiten (p): {:?}", fv.pages);
                    println!("Kontakte: {}", fv.contacts.len());
                    for c in &fv.contacts {
                        println!("  {}  {}", c.addr, &hex(&c.id)[..16]);
                    }
                    println!("Peers: {}", fv.peers.len());
                    for p in &fv.peers {
                        println!("  {}:{}  {}", p.ip, p.tcp_port, &hex(&p.node_id)[..16]);
                    }
                }
                Err(e) => die(&format!("Fehler: {e}")),
            }
        }
        "lookup" => {
            let seed = resolve(args.get(1).unwrap_or_else(|| die("lookup <seed host:port> <hex96>")));
            let key = key_arg(args.get(2));
            let n = start(style, "0.0.0.0:0", 3333);
            if n.bootstrap(&[seed]) == 0 {
                die("Seed antwortet nicht");
            }
            println!("Routing-Tabelle nach Bootstrap: {} Kontakte", n.routing_len());
            let l = n.iterative_find(key, true);
            println!("{} Peers gefunden, {} Knoten befragt:", l.peers.len(), l.closest.len());
            for p in &l.peers {
                println!("  {}:{}  {}", p.ip, p.tcp_port, &hex(&p.node_id)[..16]);
            }
        }
        "serve" => {
            let mut rest: Vec<String> = args[1..].to_vec();
            let mut take = |flag: &str| -> Option<String> {
                let i = rest.iter().position(|a| a == flag)?;
                rest.remove(i);
                (i < rest.len()).then(|| rest.remove(i))
            };
            let seeds_file = take("--seeds");
            let peers_file = take("--peers");
            let bind = rest.first().unwrap_or_else(|| die("serve <bind ip:port> <tcp-port> [...]")).clone();
            let port: u16 = rest.get(1).and_then(|s| s.parse().ok()).unwrap_or_else(|| die("tcp-port fehlt"));
            let n = start(style, &bind, port);
            println!("Node-ID {}\nUDP {}  TCP-Port (Blobs) {}", hex(&n.node_id()), n.local_addr(), port);
            let mut seeds: Vec<SocketAddrV4> = rest[2..].iter().map(|s| resolve(s)).collect();
            if let Some(f) = &seeds_file {
                seeds.extend(lbry_dht::bootstrap::load_seeds(std::path::Path::new(f)));
            }
            let cache = peers_file.as_ref().map(std::path::Path::new);
            let ok = n.bootstrap_persistent(&seeds, cache);
            println!("{ok} Kandidaten erreichbar ({} Seeds), Tabelle: {} Kontakte", seeds.len(), n.routing_len());
            loop {
                std::thread::sleep(Duration::from_secs(30));
                if let Some(c) = cache {
                    let _ = n.save_peers(c);
                }
                println!("Routing-Tabelle: {} Kontakte", n.routing_len());
            }
        }
        _ => die(
            "Befehle: ping | findnode | findvalue | lookup | serve   (Option --ints)\nDetails siehe Kopfkommentar in src/bin/probe.rs",
        ),
    }
}
