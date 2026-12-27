use lbry_dht::bencode::{self, Value};
use lbry_dht::id::{random_id, HASH_LEN};
use lbry_dht::node::{Config, Node, PEERS_PER_PAGE};
use lbry_dht::wire::{
    decode_message, encode_message, KeyStyle, Message, Method, Request, MAX_DATAGRAM, RPC_ID_LEN,
};
use lbry_dht::RpcError;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::time::Duration;

fn lo() -> SocketAddrV4 {
    SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)
}

fn node(style: KeyStyle, peer_port: u16) -> Node {
    let mut cfg = Config::new(lo());
    cfg.key_style = style;
    cfg.peer_port = peer_port;
    cfg.rpc_timeout = Duration::from_millis(800);
    Node::start(cfg).unwrap()
}

/// Neue Kontakte kommen erst nach einer Rückfrage in die Tabelle: kurz warten.
fn wait_routing(n: &Node, want: usize) {
    for _ in 0..60 {
        if n.routing_len() >= want {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn addr(n: &Node) -> SocketAddrV4 {
    match n.local_addr() {
        SocketAddr::V4(a) => a,
        _ => unreachable!(),
    }
}

/// Nächste Antwort. Der Node pingt neue Absender zwischendurch zurück; solche Anfragen zählen hier nicht.
fn recv_answer(sock: &UdpSocket, buf: &mut [u8]) -> (usize, SocketAddr) {
    loop {
        let (n, a) = sock.recv_from(buf).unwrap();
        if !matches!(decode_message(&buf[..n]), Ok(Message::Request(_))) {
            return (n, a);
        }
    }
}

#[test]
fn ping_in_allen_stilkombinationen() {
    for a_style in [KeyStyle::Bytes, KeyStyle::Int] {
        for b_style in [KeyStyle::Bytes, KeyStyle::Int] {
            let a = node(a_style, 3333);
            let b = node(b_style, 3334);
            assert_eq!(b.ping(addr(&a)).unwrap(), a.node_id(), "{a_style:?} <- {b_style:?}");
            // Beide Seiten kennen sich danach (a erst nach seiner Rückfrage)
            wait_routing(&a, 1);
            assert_eq!(a.routing_len(), 1);
            assert_eq!(b.routing_len(), 1);
        }
    }
}

#[test]
fn find_node_liefert_bekannte_kontakte() {
    let a = node(KeyStyle::Bytes, 3333);
    let b = node(KeyStyle::Bytes, 3334);
    let c = node(KeyStyle::Int, 3335);
    b.ping(addr(&a)).unwrap();
    c.ping(addr(&a)).unwrap();
    wait_routing(&a, 2);
    // c fragt a nach der ID von b: b muss in der Antwort stehen (c selbst nicht)
    let found = c.find_node(addr(&a), b.node_id()).unwrap();
    assert!(found.iter().any(|x| x.id == b.node_id() && x.addr == addr(&b)));
    assert!(found.iter().all(|x| x.id != c.node_id()));
}

#[test]
fn announce_und_find_value_mit_token() {
    let hub = node(KeyStyle::Bytes, 3333);
    let seeder = node(KeyStyle::Bytes, 4242);
    let leecher = node(KeyStyle::Int, 3335);
    let blob = random_id();

    // Ohne Token wird store abgelehnt
    seeder.ping(addr(&hub)).unwrap();
    match seeder.store(addr(&hub), blob, vec![0; 48]) {
        Err(RpcError::Remote(e)) => assert_eq!(e.exception, b"ValueError"),
        other => panic!("erwartet Remote-Fehler, bekam {other:?}"),
    }

    // Erst findValue (liefert Token, noch keine Peers, dafür contacts), dann store
    let fv = seeder.find_value(addr(&hub), blob, None).unwrap();
    assert_eq!(fv.protocol_version, 1);
    assert_eq!(fv.pages, Some(0));
    assert!(fv.peers.is_empty());
    let token = fv.token.expect("Token");
    seeder.store(addr(&hub), blob, token).unwrap();
    assert_eq!(hub.stored_peer_count(&blob), 1);

    // Ein Dritter findet den Seeder mit dessen TCP-Port und Node-ID
    let fv = leecher.find_value(addr(&hub), blob, None).unwrap();
    assert_eq!(fv.peers.len(), 1);
    assert_eq!(fv.peers[0].ip, Ipv4Addr::LOCALHOST);
    assert_eq!(fv.peers[0].tcp_port, 4242);
    assert_eq!(fv.peers[0].node_id, seeder.node_id());
    assert!(fv.contacts.is_empty(), "mit Peers werden keine contacts mitgeschickt");
}

#[test]
fn iterative_suche_und_announce_ueber_mehrere_hops() {
    let seed = node(KeyStyle::Bytes, 3333);
    let others: Vec<Node> = (0..6).map(|i| node(KeyStyle::Bytes, 5000 + i)).collect();
    for o in &others {
        assert_eq!(o.bootstrap(&[addr(&seed)]), 1);
    }
    let blob = random_id();
    let announced = others[0].announce(blob);
    assert!(announced >= 1, "mindestens ein store muss gelingen");

    let found = others[5].iterative_find(blob, true);
    assert!(
        found.peers.iter().any(|p| p.node_id == others[0].node_id() && p.tcp_port == 5000),
        "Peer {:?}",
        found.peers
    );
}

#[test]
fn paginierung_und_datagrammgroesse() {
    let hub = node(KeyStyle::Bytes, 3333);
    let blob = random_id();
    let total = PEERS_PER_PAGE * 2 + 3;
    let publishers: Vec<Node> = (0..total).map(|i| node(KeyStyle::Bytes, 6000 + i as u16)).collect();
    for p in &publishers {
        let t = p.find_value(addr(&hub), blob, None).unwrap().token.unwrap();
        p.store(addr(&hub), blob, t).unwrap();
    }
    assert_eq!(hub.stored_peer_count(&blob), total);

    let reader = node(KeyStyle::Bytes, 3335);
    let p0 = reader.find_value(addr(&hub), blob, None).unwrap();
    assert_eq!(p0.pages, Some(3));
    assert_eq!(p0.peers.len(), PEERS_PER_PAGE);
    let p2 = reader.find_value(addr(&hub), blob, Some(2)).unwrap();
    assert_eq!(p2.peers.len(), 3);

    let all = reader.iterative_find(blob, true);
    assert_eq!(all.peers.len(), total);

    // Rohdatagramm einer vollen Seite muss unter 1400 Byte bleiben
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    sock.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let req = Message::Request(Request {
        rpc_id: [7; RPC_ID_LEN],
        node_id: [8; HASH_LEN],
        method: Method::FindValue { key: blob, page: None },
    });
    sock.send_to(&encode_message(&req, KeyStyle::Bytes, 1), addr(&hub)).unwrap();
    let mut buf = [0u8; 4096];
    let (n, _) = sock.recv_from(&mut buf).unwrap();
    assert!(n <= MAX_DATAGRAM, "Antwort hat {n} Byte");
}

#[test]
fn rohes_protokoll_unbekannte_methode_und_antwortformat() {
    let hub = node(KeyStyle::Bytes, 3333);
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    sock.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let mut buf = [0u8; 4096];

    // Unbekannte Methode -> Error-Datagramm (Typ 2)
    let req = Message::Request(Request {
        rpc_id: [1; RPC_ID_LEN],
        node_id: [2; HASH_LEN],
        method: Method::Unknown(b"nope".to_vec()),
    });
    sock.send_to(&encode_message(&req, KeyStyle::Int, 1), addr(&hub)).unwrap();
    let (n, _) = recv_answer(&sock, &mut buf);
    assert!(matches!(decode_message(&buf[..n]).unwrap(), Message::Error(_)));

    // ping mit Integer-Keys -> Antwort "pong" mit unseren IDs, Keys 0..3 vorhanden
    let ping = Message::Request(Request {
        rpc_id: [3; RPC_ID_LEN],
        node_id: [4; HASH_LEN],
        method: Method::Ping,
    });
    sock.send_to(&encode_message(&ping, KeyStyle::Int, 1), addr(&hub)).unwrap();
    let (n, _) = recv_answer(&sock, &mut buf);
    let v = bencode::decode(&buf[..n]).unwrap();
    assert_eq!(v.get("0").and_then(Value::as_int), Some(1));
    assert_eq!(v.get("1").and_then(Value::as_bytes), Some(&[3u8; RPC_ID_LEN][..]));
    assert_eq!(v.get("2").and_then(Value::as_bytes), Some(&hub.node_id()[..]));
    assert_eq!(v.get("3").and_then(Value::as_bytes), Some(&b"pong"[..]));
    assert!(v.get("4").is_none(), "Response hat kein Feld 4");

    // Müll wird ignoriert, der Node läuft weiter
    sock.send_to(b"das ist kein bencode", addr(&hub)).unwrap();
    sock.send_to(&encode_message(&ping, KeyStyle::Bytes, 0), addr(&hub)).unwrap();
    let (n, _) = recv_answer(&sock, &mut buf);
    assert!(matches!(decode_message(&buf[..n]).unwrap(), Message::Response(_)));
}

#[test]
fn store_protokoll_v0_wird_akzeptiert() {
    let hub = node(KeyStyle::Bytes, 3333);
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    sock.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let mut buf = [0u8; 4096];
    let blob = random_id();
    let me = [9u8; HASH_LEN];

    let fv = Message::Request(Request {
        rpc_id: [5; RPC_ID_LEN],
        node_id: me,
        method: Method::FindValue { key: blob, page: None },
    });
    sock.send_to(&encode_message(&fv, KeyStyle::Int, 0), addr(&hub)).unwrap();
    let (n, _) = recv_answer(&sock, &mut buf);
    let token = match decode_message(&buf[..n]).unwrap() {
        Message::Response(r) => r.find_value().unwrap().token.unwrap(),
        m => panic!("{m:?}"),
    };

    let store = Message::Request(Request {
        rpc_id: [6; RPC_ID_LEN],
        node_id: me,
        method: Method::Store { key: blob, token, port: 1234, publisher: me, age: 0 },
    });
    sock.send_to(&encode_message(&store, KeyStyle::Int, 0), addr(&hub)).unwrap();
    let (n, _) = recv_answer(&sock, &mut buf);
    match decode_message(&buf[..n]).unwrap() {
        Message::Response(r) => assert!(r.is_ok()),
        m => panic!("{m:?}"),
    }
    assert_eq!(hub.stored_peer_count(&blob), 1);
}

#[test]
fn neustart_ohne_seed_nur_ueber_peer_cache() {
    use lbry_dht::bootstrap::load_contacts;
    let dir = std::env::temp_dir().join(format!("lbrydht-cache-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cache = dir.join("peers.txt");

    // Ein kleines Netz; der Seed ist nur beim ersten Start bekannt
    let seed = node(KeyStyle::Bytes, 3333);
    let members: Vec<Node> = (0..4).map(|i| node(KeyStyle::Bytes, 7000 + i)).collect();
    for m in &members {
        assert_eq!(m.bootstrap(&[addr(seed_ref(&seed))]), 1);
    }

    wait_routing(&seed, 4);
    // Erster Start: mit Seed, Cache wird geschrieben
    let first = node(KeyStyle::Bytes, 3340);
    assert!(first.bootstrap_persistent(&[addr(&seed)], Some(&cache)) >= 1);
    assert!(first.routing_len() >= 2);
    assert!(!load_contacts(&cache).is_empty());
    drop(first);

    // Seed ist weg (simuliert: Seed-Node beendet). Neuer Node startet NUR mit Cache.
    drop(seed);
    let second = node(KeyStyle::Bytes, 3341);
    let reachable = second.bootstrap_persistent(&[], Some(&cache));
    assert!(reachable >= 2, "nur {reachable} Cache-Peers erreichbar");
    assert!(second.routing_len() >= 2);

    // Tote Seeds blockieren nichts: nicht erreichbare Adresse + Cache
    let third = node(KeyStyle::Bytes, 3342);
    let dead = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 9);
    assert!(third.bootstrap_persistent(&[dead], Some(&cache)) >= 2);
    let _ = std::fs::remove_dir_all(&dir);
}

fn seed_ref(n: &Node) -> &Node {
    n
}

fn raw_ping(sock: &UdpSocket, to: SocketAddrV4) {
    let req = Message::Request(Request {
        rpc_id: [7; RPC_ID_LEN],
        node_id: [5; HASH_LEN],
        method: Method::Ping,
    });
    let bytes = encode_message(&req, KeyStyle::Bytes, 1);
    sock.send_to(&bytes, to).unwrap();
}

#[test]
fn absender_der_nicht_antwortet_kommt_nicht_in_die_tabelle() {
    let hub = node(KeyStyle::Bytes, 3333);
    // Ein Socket, der Pings schickt, aber nie auf Rückfragen antwortet (wie ein gefälschter Absender).
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    sock.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
    raw_ping(&sock, addr(&hub));
    let mut buf = [0u8; 2048];
    let _ = sock.recv_from(&mut buf); // pong an uns
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(hub.routing_len(), 0);
}

#[test]
fn zu_viele_anfragen_pro_sekunde_werden_verworfen() {
    let hub = node(KeyStyle::Bytes, 3333);
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    sock.set_read_timeout(Some(Duration::from_millis(400))).unwrap();
    for _ in 0..400 {
        raw_ping(&sock, addr(&hub));
    }
    let mut buf = [0u8; 2048];
    let mut replies = 0;
    while sock.recv_from(&mut buf).is_ok() {
        replies += 1;
    }
    assert!(replies >= 40, "ehrliche Anfragen müssen durchkommen: {replies}");
    assert!(replies < 200, "Flut wurde nicht begrenzt: {replies}");
}

#[test]
fn token_bleibt_fuer_dieselbe_adresse_gleich() {
    let (a, b, c) = (node(KeyStyle::Bytes, 3333), node(KeyStyle::Bytes, 3333), node(KeyStyle::Bytes, 3333));
    let of = [addr(&b), addr(&c), "127.0.0.1:9".parse().unwrap()];
    let sorted = |mut v: Vec<(SocketAddrV4, Vec<u8>)>| {
        v.sort();
        v
    };
    let first = sorted(a.tokens(&of));
    assert_eq!(first.len(), 2, "wer schweigt, fehlt");
    assert_ne!(first[0].1, first[1].1);
    assert_eq!(first, sorted(a.tokens(&of)));
}

#[test]
fn blick_von_aussen_zaehlt_eintraege() {
    let seed = node(KeyStyle::Bytes, 3333);
    let others: Vec<Node> = (0..4).map(|i| node(KeyStyle::Bytes, 7000 + i)).collect();
    for o in &others {
        assert_eq!(o.bootstrap(&[addr(&seed)]), 1);
    }
    let blob = random_id();
    assert!(others[0].announce(blob) >= 1);
    let who = others[0].node_id();
    for ip in [None, Some(Ipv4Addr::LOCALHOST)] {
        let p = others[1].announce_probe(blob, &who, ip);
        assert!(p.asked >= 1 && p.seen >= 1 && p.other_ips.is_empty(), "{} von {}", p.seen, p.asked);
    }
    let moved = others[1].announce_probe(blob, &who, Some(Ipv4Addr::new(10, 9, 8, 7)));
    assert_eq!((moved.seen, moved.other_ips), (0, vec![Ipv4Addr::LOCALHOST]), "unter anderer Adresse eingetragen");
    assert_eq!(others[1].announce_probe(blob, &others[2].node_id(), None).seen, 0);
}

#[test]
fn announce_mit_eigenem_port() {
    let hub = node(KeyStyle::Bytes, 3333);
    let a = node(KeyStyle::Bytes, 4242);
    let b = node(KeyStyle::Int, 3335);
    a.ping(addr(&hub)).unwrap();
    wait_routing(&hub, 1);
    let key = random_id();
    let rep = a.announce_port_verbose(key, 7843);
    assert!(rep.stored >= 1, "{rep:?}");
    let fv = b.find_value(addr(&hub), key, None).unwrap();
    assert_eq!(fv.peers.len(), 1);
    assert_eq!(fv.peers[0].tcp_port, 7843, "der Eintrag trägt den angegebenen Port, nicht den Blob-Port");
}

/// Sammel-Ankündigung: die Karte kennt alle Nodes, jeder Hash steht danach bei den 8 nächsten, und ein fremder Node findet ihn.
#[test]
fn sammel_ankuendigung_landet_bei_den_naechsten() {
    let nodes: Vec<Node> = (0..20).map(|i| node(KeyStyle::Bytes, 4000 + i)).collect();
    let seed = addr(&nodes[0]);
    // Erst wenn der Einstiegs-Node alle kennt, ist das Netz vollständig (er prüft neue Kontakte nacheinander).
    for n in &nodes[1..] {
        for _ in 0..50 {
            n.bootstrap(&[seed]);
            if nodes[0].contact_ids().contains(&n.node_id()) {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    let me = node(KeyStyle::Bytes, 3999);
    me.bootstrap(&[seed]);
    let mut map = me.net_map(None).expect("Karte");
    assert_eq!(map.len(), 20);
    map = me.net_map(Some(&map)).expect("zweite Karte");
    assert_eq!((map.len(), map.dead()), (20, 0));
    let share: f64 = (0..5).filter_map(|_| me.net_map_check(&map, random_id())).sum::<f64>() / 5.0;
    assert!(share > 0.7, "Anteil {share}");
    let keys: Vec<_> = (0..30).map(|_| random_id()).collect();
    let res = me.announce_bulk(&mut map, &keys, Duration::from_secs(30));
    assert_eq!(res.len(), keys.len());
    assert!(res.iter().all(|r| r.stored == 8), "{res:?}");
    for k in &keys {
        let mut near: Vec<&Node> = nodes.iter().collect();
        near.sort_by(|a, b| lbry_dht::id::cmp_distance(k, &a.node_id(), &b.node_id()));
        assert!(near[..8].iter().all(|n| n.stored_peer_count(k) == 1));
    }
    assert!(nodes[7].iterative_find(keys[0], true).peers.iter().any(|p| p.tcp_port == 3999));
}

/// Langsam (gut eine Minute): 50 Nodes nennen je 24 tote Adressen. Die zweite Karte darf nicht wieder darauf warten.
#[test]
#[ignore]
fn karte_ueberspringt_tote_adressen() {
    use lbry_dht::wire::{contact_value, Response};
    use std::collections::BTreeMap;
    let mut liars = Vec::new();
    for _ in 0..50 {
        let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
        let (id, at) = (random_id(), sock.local_addr().unwrap());
        liars.push((id, at));
        let own: Vec<_> = (0..24).map(|_| { let r = random_id(); (r, SocketAddrV4::new(Ipv4Addr::new(127, 9, r[0], r[1].max(1)), 4444)) }).collect();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok((n, a)) = sock.recv_from(&mut buf) {
                let Ok(Message::Request(q)) = decode_message(&buf[..n]) else { continue };
                let dead = |v: &[([u8; HASH_LEN], SocketAddrV4)]| Value::List(v.iter().map(|(i, a)| contact_value(i, *a)).collect());
                let result = match q.method {
                    Method::Ping => Value::bytes(b"pong"),
                    Method::FindNode { .. } => dead(&own[..16]),
                    Method::FindValue { .. } => {
                        let mut d = BTreeMap::new();
                        d.insert(b"token".to_vec(), Value::bytes(b"t"));
                        d.insert(b"contacts".to_vec(), dead(&own[16..]));
                        Value::Dict(d)
                    }
                    _ => Value::bytes(b"OK"),
                };
                let m = Message::Response(Response { rpc_id: q.rpc_id, node_id: id, result });
                let _ = sock.send_to(&encode_message(&m, KeyStyle::Bytes, 1), a);
            }
        });
    }
    let me = node(KeyStyle::Bytes, 3999);
    for (_, a) in &liars {
        if let SocketAddr::V4(a) = a {
            let _ = me.ping(*a);
        }
    }
    let t = std::time::Instant::now();
    let one = me.net_map(None).unwrap();
    let first = t.elapsed();
    let t = std::time::Instant::now();
    let two = me.net_map(Some(&one)).unwrap();
    println!("erste Karte {} Nodes, {} tot, {first:?}; zweite {} Nodes, {:?}", one.len(), one.dead(), two.len(), t.elapsed());
    assert!(one.dead() > 500 && two.len() == one.len());
}

/// Nodes, die sich alle kennen, samt der Liste für einen Suchenden.
fn crowd(n: u16) -> (Vec<Node>, Vec<lbry_dht::routing::Contact>) {
    let nodes: Vec<Node> = (0..n).map(|i| node(KeyStyle::Bytes, 4000 + i)).collect();
    let list: Vec<_> = nodes.iter().map(|x| lbry_dht::routing::Contact { id: x.node_id(), addr: addr(x) }).collect();
    for x in &nodes {
        x.set_directory(list.clone(), Duration::ZERO);
    }
    (nodes, list)
}

fn nearest<'a>(nodes: &'a [Node], key: &[u8; HASH_LEN]) -> Vec<&'a Node> {
    let mut v: Vec<&Node> = nodes.iter().collect();
    v.sort_by(|a, b| lbry_dht::id::cmp_distance(key, &a.node_id(), &b.node_id()));
    v
}

#[test]
fn direkte_suche_braucht_eine_runde() {
    let (nodes, list) = crowd(30);
    let (me, one, two) = (node(KeyStyle::Bytes, 3999), node(KeyStyle::Bytes, 3001), node(KeyStyle::Bytes, 3002));
    one.set_directory(list.clone(), Duration::ZERO);
    two.set_directory(list.clone(), Duration::ZERO);
    me.set_directory(list, Duration::from_secs(60));
    assert_eq!(me.directory_len(), 30);
    assert!(me.directory_age().unwrap() >= Duration::from_secs(60));
    for _ in 0..6 {
        let key = random_id();
        // Eintragen über die Liste landet bei genau den 8 nächsten, wie beim gewöhnlichen Weg
        assert_eq!((one.announce(key), two.announce_verbose(key).stored), (8, 8));
        let near = nearest(&nodes, &key);
        assert!(near[..8].iter().all(|n| n.stored_peer_count(&key) == 2) && near[8..].iter().all(|n| n.stored_peer_count(&key) == 0));
        let ports = |v: Vec<lbry_dht::wire::CompactPeer>| { let mut p: Vec<u16> = v.iter().map(|x| x.tcp_port).collect(); p.sort(); p };
        assert_eq!((ports(me.find_first(key)), ports(me.find_all(key))), (vec![3001, 3002], vec![3001, 3002]));
        assert!(me.recent_traces().last().unwrap().hops.len() <= 12, "mehr als eine Runde");
    }
    assert!(me.find_all(random_id()).is_empty());
}

#[test]
fn direkte_suche_holt_alle_seiten() {
    let (nodes, list) = crowd(24);
    let key = random_id();
    let many = PEERS_PER_PAGE * 2 + 5;
    for i in 0..many {
        let n = node(KeyStyle::Bytes, 6000 + i as u16);
        n.set_directory(list.clone(), Duration::ZERO);
        assert_eq!(n.announce(key), 8);
    }
    let me = node(KeyStyle::Bytes, 3999);
    me.set_directory(list, Duration::ZERO);
    assert_eq!(me.find_all(key).len(), many);
    assert!(me.find_first(key).len() >= PEERS_PER_PAGE);
    drop(nodes);
}

#[test]
fn direkte_suche_verkraftet_ausfaelle_und_neue_nodes() {
    let (mut nodes, list) = crowd(30);
    let me = node(KeyStyle::Bytes, 3999);
    me.set_directory(list, Duration::ZERO);
    let key = random_id();
    assert_eq!(nodes[0].announce(key), 8);
    // Fünf der acht nächsten fallen aus, danach findet die Suche den Eintrag immer noch
    for _ in 0..5 {
        let id = nearest(&nodes, &key)[0].node_id();
        nodes.retain(|n| n.node_id() != id);
    }
    assert_eq!(me.find_first(key).len(), 1);
    // Wer zweimal in Folge stumm bleibt, fliegt aus der Liste
    for _ in 0..2 {
        assert_eq!(me.find_all(key).len(), 1);
    }
    assert_eq!(me.directory_len(), 25);
    let t = std::time::Instant::now();
    assert_eq!(me.find_all(key).len(), 1);
    assert!(t.elapsed() < Duration::from_millis(1000), "wartet noch auf Tote: {:?}", t.elapsed());
    // Ein neuer Node, den unsere Liste nicht kennt, hält als einziger einen Eintrag: seine Nachbarn nennen ihn
    let other = random_id();
    let mut cfg = Config::new(lo());
    cfg.node_id = other;
    cfg.node_id[HASH_LEN - 1] ^= 1;
    let fresh = Node::start(cfg).unwrap();
    for n in &nodes {
        n.ping(addr(&fresh)).unwrap();
    }
    let token = nodes[3].find_value(addr(&fresh), other, None).unwrap().token.unwrap();
    nodes[3].store(addr(&fresh), other, token).unwrap();
    assert_eq!(me.find_first(other).len(), 1);
}

#[test]
fn ohne_liste_oder_ohne_netz() {
    // ohne Liste: gewöhnliche Suche
    let (nodes, list) = crowd(20);
    let key = random_id();
    nodes[2].announce(key);
    let me = node(KeyStyle::Bytes, 3999);
    assert!(me.directory_age().is_none());
    for c in &list {
        me.ping(c.addr).unwrap();
    }
    assert_eq!((me.directory_len(), me.find_first(key).len(), me.find_all(key).len()), (0, 1, 1));
    // Antwortet niemand, liegt es an unserer Leitung: Die Liste bleibt stehen
    let off = node(KeyStyle::Bytes, 3998);
    let gone: Vec<_> = (1..=40u8).map(|i| lbry_dht::routing::Contact { id: random_id(), addr: SocketAddrV4::new(Ipv4Addr::new(127, 9, 9, i), 4444) }).collect();
    off.set_directory(gone, Duration::ZERO);
    let t = std::time::Instant::now();
    assert!(off.find_first(key).is_empty());
    assert!(t.elapsed() < Duration::from_secs(12), "{:?}", t.elapsed());
    assert_eq!(off.directory_len(), 40);
}

// ---- Fremde Adresse und Einmal-Absender ------------------------------------------------------------------------------

fn server(peer_port: u16) -> Node {
    let mut cfg = Config::new(lo());
    cfg.peer_port = peer_port;
    cfg.rpc_timeout = Duration::from_millis(800);
    cfg.extra_sockets = true;
    Node::start(cfg).unwrap()
}

fn answer(to: &Request, id: [u8; HASH_LEN], result: Value) -> Vec<u8> {
    let r = Message::Response(lbry_dht::wire::Response { rpc_id: to.rpc_id, node_id: id, result });
    encode_message(&r, KeyStyle::Bytes, 1)
}

type Seen = std::sync::Arc<std::sync::Mutex<Vec<(SocketAddr, Request)>>>;

/// Nachgebauter fremder Node. `only`: antwortet nur dieser Adresse (steht hinter einem Router).
/// `home`: Bestätigungen gehen dorthin statt an den Absender (das Original kennt unseren Port und nimmt den).
fn fake(only: Option<SocketAddr>, home: Option<SocketAddr>) -> (SocketAddrV4, UdpSocket, Seen) {
    let sock = UdpSocket::bind(lo()).unwrap();
    let SocketAddr::V4(at) = sock.local_addr().unwrap() else { unreachable!() };
    let seen: Seen = Default::default();
    let (s, log, id) = (sock.try_clone().unwrap(), seen.clone(), random_id());
    std::thread::spawn(move || {
        let mut buf = [0u8; 2048];
        while let Ok((n, src)) = s.recv_from(&mut buf) {
            let Ok(Message::Request(q)) = decode_message(&buf[..n]) else { continue };
            if only.is_some_and(|o| o != src) {
                continue;
            }
            let result = match &q.method {
                Method::Ping => Value::bytes("pong"),
                Method::FindNode { .. } => Value::List(vec![]),
                Method::FindValue { .. } => {
                    let mut d = std::collections::BTreeMap::new();
                    d.insert(b"token".to_vec(), Value::Bytes(vec![7; 48]));
                    d.insert(b"contacts".to_vec(), Value::List(vec![]));
                    Value::Dict(d)
                }
                _ => Value::bytes("OK"),
            };
            let to = if matches!(q.method, Method::Store { .. }) { home.unwrap_or(src) } else { src };
            let _ = s.send_to(&answer(&q, id, result), to);
            log.lock().unwrap().push((src, q));
        }
    });
    (at, sock, seen)
}

/// Meldet sich bei `to`, ohne auf die Antwort zu warten (die liest der nachgebaute Node).
fn knock(sock: &UdpSocket, to: SocketAddrV4) {
    let q = Message::Request(Request { rpc_id: [9; RPC_ID_LEN], node_id: random_id(), method: Method::Ping });
    sock.send_to(&encode_message(&q, KeyStyle::Bytes, 1), to).unwrap();
}

fn stores(seen: &Seen) -> Vec<(SocketAddr, [u8; HASH_LEN], u16)> {
    let g = seen.lock().unwrap();
    g.iter().filter_map(|(a, q)| if let Method::Store { port, .. } = &q.method { Some((*a, q.node_id, *port)) } else { None }).collect()
}

#[test]
fn wer_nur_uns_antwortet_kommt_nicht_auf_die_liste() {
    let me = server(4444);
    let (hidden, sock, seen) = fake(Some(me.local_addr()), None);
    let (open, sock2, _) = fake(None, None);
    knock(&sock, addr(&me));
    knock(&sock2, addr(&me));
    wait_routing(&me, 1);
    std::thread::sleep(Duration::from_millis(600));
    let known: Vec<_> = me.contact_addrs().into_iter().map(|c| c.1).collect();
    assert_eq!(known, vec![open], "nur wer auch Fremden antwortet");
    // Uns selbst würde er antworten, und genau darauf fiele man herein
    assert!(me.ping(hidden).is_ok());
    std::thread::sleep(Duration::from_millis(600));
    assert_eq!(me.routing_len(), 1);
    assert_eq!(seen.lock().unwrap().len(), 1, "die Prüfung kam bei ihm nicht an");
}

#[test]
fn eintraege_verschickt_ein_absender_der_nie_antwortet() {
    let me = server(4444);
    let (at, sock, seen) = fake(None, None);
    assert_eq!(me.bootstrap(&[at]), 1);
    assert_eq!(me.announce(random_id()), 1);
    assert_eq!(me.announce(random_id()), 1);
    assert_eq!(me.announce_port_verbose(random_id(), 7843).stored, 1);
    let s = stores(&seen);
    assert_eq!(s.len(), 3);
    assert_ne!(s[0].0, me.local_addr(), "nicht über den eigenen Port");
    assert_eq!((s[0].1, s[0].2), (me.node_id(), 4444), "aber unter unserer Kennung, sonst zählt jede Erneuerung als neuer Anbieter");
    assert_eq!(s[0].0, s[1].0, "kurz nacheinander derselbe Absender");
    assert_eq!(s[2].2, 7843);
    assert!(s[2].1 != me.node_id() && s[2].0 != s[0].0, "ein anderer Port braucht eine eigene Kennung");
    // Der eigene Port antwortet, der Absender nie. Die Antworten holt der nachgebaute Node ab, deshalb ein eigener Socket
    drop(sock);
    let probe = UdpSocket::bind(lo()).unwrap();
    probe.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
    let mut buf = [0u8; 2048];
    let SocketAddr::V4(from) = s[0].0 else { unreachable!() };
    raw_ping(&probe, from);
    assert!(probe.recv_from(&mut buf).is_err());
    raw_ping(&probe, addr(&me));
    assert!(probe.recv_from(&mut buf).is_ok());
}

#[test]
fn bestaetigung_darf_auch_an_unseren_eigenen_port_gehen() {
    let me = server(4444);
    let (at, _sock, seen) = fake(None, Some(me.local_addr()));
    assert_eq!(me.bootstrap(&[at]), 1);
    let r = me.announce_verbose(random_id());
    assert_eq!((r.stored, r.first_err.as_str()), (1, ""));
    assert_eq!(stores(&seen).len(), 1, "gleich beim ersten Mal erkannt");
}

#[test]
fn gesammelt_mit_absender_und_ohne_doppelte() {
    let (nodes, list) = crowd(20);
    let me = server(4444);
    let (hidden, sock, _) = fake(Some(me.local_addr()), None);
    knock(&sock, addr(&me));
    me.set_directory(list, Duration::ZERO);
    let keys: Vec<_> = (0..60).map(|_| random_id()).collect();
    for _ in 0..2 {
        let mut map = me.net_map(None).expect("Karte");
        assert_eq!(map.len(), 20);
        assert!(me.net_map_check(&map, random_id()).is_some(), "die fremde Adresse kann selbst suchen");
        let res = me.announce_bulk(&mut map, &keys, Duration::from_secs(20));
        assert!(res.len() == 60 && res.iter().all(|b| b.stored == 8), "{res:?}");
    }
    assert!(!me.directory().iter().any(|c| c.addr == hidden));
    for key in &keys {
        let near = nearest(&nodes, key);
        assert!(near[8..].iter().all(|n| n.stored_peer_count(key) == 0));
        for n in &near[..8] {
            let v = me.find_value(addr(n), *key, None).unwrap();
            assert_eq!(v.peers.len(), 1, "nach zwei Runden immer noch ein Eintrag");
            assert_eq!((v.peers[0].node_id, v.peers[0].tcp_port), (me.node_id(), 4444));
        }
    }
}

/// Kommt die fremde Adresse nicht durch (Firewall, Mobilfunknetz nach vielen Anfragen), prüft unsere eigene. Sonst stünde der Node
/// ganz ohne Kontakte da.
#[test]
fn fremde_adresse_kommt_nicht_durch() {
    let me = server(4444);
    let only: Vec<_> = (0..4).map(|_| fake(Some(me.local_addr()), None)).collect();
    // Drei Fremde, die nur uns antworten, reichen als Beleg noch nicht aus, wenn ein anderer der fremden Adresse antwortet
    let (open, _s, _) = fake(None, None);
    let all: Vec<_> = only.iter().map(|x| x.0).collect();
    let mixed: Vec<_> = all.iter().copied().chain([open]).collect();
    assert_eq!(me.bootstrap(&mixed), 1);
    assert_eq!(me.contact_addrs().iter().map(|c| c.1).collect::<Vec<_>>(), vec![open]);
    // Und jetzt eine Adresse, der niemand antwortet
    let me = server(4445);
    let only: Vec<_> = (0..4).map(|_| fake(Some(me.local_addr()), None)).collect();
    let all: Vec<_> = only.iter().map(|x| x.0).collect();
    assert_eq!(me.bootstrap(&all[..2]), 0, "zwei können auch einfach hinter einem Router stehen");
    assert_eq!(me.bootstrap(&all), 4);
    assert_eq!(me.routing_len(), 4);
}

/// Kurz ohne Netz: Wer da nicht antwortet, darf danach wieder herein.
#[test]
fn ohne_antwort_von_irgendwem_wird_niemand_gestrichen() {
    let me = server(4444);
    let sock = UdpSocket::bind(lo()).unwrap();
    knock(&sock, addr(&me));
    std::thread::sleep(Duration::from_secs(17)); // zwei Versuche von beiden Adressen
    assert_eq!(me.routing_len(), 0);
    let s = sock.try_clone().unwrap();
    std::thread::spawn(move || {
        let (mut buf, id) = ([0u8; 2048], random_id());
        while let Ok((n, src)) = s.recv_from(&mut buf) {
            if let Ok(Message::Request(q)) = decode_message(&buf[..n]) {
                let _ = s.send_to(&answer(&q, id, Value::bytes("pong")), src);
            }
        }
    });
    knock(&sock, addr(&me));
    wait_routing(&me, 1);
    assert_eq!(me.routing_len(), 1);
}

/// Nachgebauter Node, der wie das Go-Programm im LBRY-Netz den Token an Adresse, Port und Kennung des Fragenden bindet.
fn strict() -> (lbry_dht::routing::Contact, Seen) {
    let sock = UdpSocket::bind(lo()).unwrap();
    let SocketAddr::V4(at) = sock.local_addr().unwrap() else { unreachable!() };
    let (seen, id): (Seen, _) = (Default::default(), random_id());
    let log = seen.clone();
    std::thread::spawn(move || {
        let mut buf = [0u8; 2048];
        while let Ok((n, src)) = sock.recv_from(&mut buf) {
            let Ok(Message::Request(q)) = decode_message(&buf[..n]) else { continue };
            let own: Vec<u8> = q.node_id.iter().copied().take(46).chain(src.port().to_be_bytes()).collect();
            let result = match &q.method {
                Method::FindValue { .. } => Value::Dict(std::collections::BTreeMap::from([(b"token".to_vec(), Value::Bytes(own)), (b"contacts".to_vec(), Value::List(vec![]))])),
                Method::Store { token, .. } if *token != own => continue,
                Method::Store { .. } => {
                    log.lock().unwrap().push((src, q.clone()));
                    Value::bytes("OK")
                }
                _ => Value::bytes("pong"),
            };
            let _ = sock.send_to(&answer(&q, id, result), src);
        }
    });
    (lbry_dht::routing::Contact { id, addr: at }, seen)
}

/// So trägt sich ein Seeder hinter einem Router ein: Statt der Node-ID steht dort seine iroh-ID mit der IPv6-Adresse, dazu der
/// iroh-Port. Beides muss bei jedem Suchenden unverändert ankommen.
#[test]
fn andere_kennung_und_anderer_port_ohne_rundfrage() {
    let (nodes, mut list) = crowd(20);
    let (hard, seen) = strict();
    list.push(hard);
    let me = server(4444);
    assert!(me.net_map_listed().is_none(), "ohne Liste keine Karte");
    me.set_directory(list, Duration::ZERO);
    let who = random_id();
    let mut keys: Vec<_> = (0..40).map(|_| random_id()).collect();
    keys.push(hard.id); // hier gehört der strenge Node sicher zu den nächsten
    let mut map = me.net_map_listed().expect("Karte aus der Liste");
    let res = me.announce_bulk_as(&mut map, &keys, Duration::from_secs(20), who, 7843);
    assert!(res.len() == keys.len() && res.iter().all(|b| b.stored == 8), "{res:?}");
    assert!(stores(&seen).iter().any(|s| (s.1, s.2) == (who, 7843)), "auch wer den Token streng prüft, nimmt den Eintrag");
    // Gewöhnliche Einträge desselben Nodes laufen daneben weiter unter seiner Node-ID
    assert!(me.announce_bulk(&mut map, &keys[..5], Duration::from_secs(20)).iter().all(|b| b.stored == 8));
    for (i, key) in keys.iter().enumerate() {
        let mut got: Vec<_> = nodes[0].find_all(*key).into_iter().map(|p| (p.node_id, p.tcp_port)).collect();
        got.sort_unstable();
        let mut want = vec![(who, 7843)];
        if i < 5 {
            want.push((me.node_id(), 4444));
        }
        want.sort_unstable();
        assert_eq!(got, want);
    }
    // Ohne eigene Adressen ginge der Eintrag unter der falschen Kennung hinaus
    let (plain, _) = (node(KeyStyle::Bytes, 4445), ());
    assert!(plain.announce_bulk_as(&mut map, &keys, Duration::from_secs(5), who, 7843).is_empty());
}

#[test]
fn ohne_netz_bleibt_die_liste_stehen() {
    let me = server(4444);
    let gone: Vec<_> = (0..20)
        .map(|_| {
            let SocketAddr::V4(a) = UdpSocket::bind(lo()).unwrap().local_addr().unwrap() else { unreachable!() };
            lbry_dht::routing::Contact { id: random_id(), addr: a }
        })
        .collect();
    me.set_directory(gone.clone(), Duration::ZERO);
    assert!(me.net_map(None).is_none());
    assert_eq!(me.directory_len(), 20, "schweigen alle, fehlt uns selbst das Netz");
    assert_eq!(me.bootstrap(&[gone[0].addr]), 0);
    assert_eq!(me.directory_len(), 20);
}

#[test]
fn ungueltige_ports_gibt_der_node_nicht_weiter() {
    let n = node(KeyStyle::Bytes, 3333);
    let (good, bad) = (node(KeyStyle::Bytes, 4444), node(KeyStyle::Bytes, 80));
    let key = random_id();
    for x in [&good, &bad] {
        let t = x.find_value(addr(&n), key, None).unwrap().token.unwrap();
        x.store(addr(&n), key, t).unwrap();
    }
    assert_eq!(n.stored_peer_count(&key), 2);
    let v = good.find_value(addr(&n), key, None).unwrap();
    assert_eq!(v.peers.iter().map(|p| p.tcp_port).collect::<Vec<_>>(), vec![4444]);
}
