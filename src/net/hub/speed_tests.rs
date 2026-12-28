use super::*;
use std::io::{BufRead, BufReader, Write};

#[test]
fn call_many_ordnet_antworten_zu() {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    let t = std::thread::spawn(move || {
        let (mut s, _) = l.accept().unwrap();
        let mut r = BufReader::new(s.try_clone().unwrap());
        let mut ids = Vec::new();
        for _ in 0..3 {
            let mut line = String::new();
            r.read_line(&mut line).unwrap();
            let v = parse_json(line.trim()).unwrap();
            ids.push(v.get("id").and_then(|x| x.as_f64()).unwrap() as u64);
        }
        // Benachrichtigung dazwischen, Antworten in umgekehrter Reihenfolge, eine davon als Fehler
        s.write_all(b"{\"method\":\"x\",\"params\":[]}\n").unwrap();
        for (i, id) in ids.iter().enumerate().rev() {
            if i == 1 {
                s.write_all(format!("{{\"id\":{id},\"error\":{{\"message\":\"kaputt\"}}}}\n").as_bytes()).unwrap();
            } else {
                s.write_all(format!("{{\"id\":{id},\"result\":\"r{i}\"}}\n").as_bytes()).unwrap();
            }
        }
    });
    let st = TcpStream::connect(addr).unwrap();
    let mut c = Conn { s: st, buf: Vec::new(), id: 0, old: false, open: Vec::new() };
    let rs = c.call_many("m", &["[1]".to_string(), "[2]".to_string(), "[3]".to_string()]).unwrap();
    t.join().unwrap();
    assert_eq!(rs.len(), 3);
    assert_eq!(rs[0].as_ref().unwrap().as_str(), Some("r0"));
    assert!(rs[1].is_err());
    assert_eq!(rs[2].as_ref().unwrap().as_str(), Some("r2"));
}

/// Zwei Fragen sind unterwegs, dazwischen wird anderes gefragt. Jede Antwort findet zu ihrer Frage, gleich in welcher Reihenfolge sie kommen.
#[test]
fn antworten_duerfen_warten_bis_sie_jemand_abholt() {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    let t = std::thread::spawn(move || {
        let (s, _) = l.accept().unwrap();
        let (mut w, mut r) = (s.try_clone().unwrap(), BufReader::new(s).lines());
        let mut id = || parse_json(&r.next().unwrap().unwrap()).unwrap().get("id").and_then(|x| x.as_f64()).unwrap() as u64;
        let mut say = |id: u64, x: &str| w.write_all(format!("{{\"id\":{id},{x}}}\n").as_bytes()).unwrap();
        let (a, b, c) = (id(), id(), id());
        say(b, "\"error\":{\"message\":\"kaputt\"}");
        say(c, "\"result\":\"c\"");
        let (d, e) = (id(), id());
        say(e, "\"result\":\"e\"");
        say(a, "\"result\":\"a\"");
        say(99, "\"result\":\"fremd\"");
        say(d, "\"result\":\"d\"");
    });
    let mut c = Conn { s: TcpStream::connect(addr).unwrap(), buf: Vec::new(), id: 0, old: false, open: Vec::new() };
    let (a, b) = (c.send("a", "[]").unwrap(), c.send("b", "[]").unwrap());
    assert_eq!(c.call("c", "[]").unwrap().as_str(), Some("c"));
    let r = c.call_many("m", &["[4]".to_string(), "[5]".to_string()]).unwrap();
    assert_eq!(r.iter().map(|x| x.as_ref().unwrap().as_str().unwrap()).collect::<Vec<_>>(), ["d", "e"]);
    assert_eq!(c.take("a", a).unwrap().as_str(), Some("a"));
    assert_eq!(c.take("b", b).unwrap_err(), "b: kaputt");
    assert!(c.open.is_empty());
    t.join().unwrap();
}

/// Ein Server, der zu den Adressen in `used` eine Transaktion kennt. Er zählt mit, wie oft er auf Antwort warten ließ.
fn wallet_server(used: std::collections::HashSet<String>) -> (Conn, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    let rounds = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let r2 = rounds.clone();
    std::thread::spawn(move || {
        let (s, _) = l.accept().unwrap();
        let (mut w, mut r) = (s.try_clone().unwrap(), BufReader::with_capacity(1 << 20, s));
        let mut line = String::new();
        while r.read_line(&mut line).is_ok_and(|n| n > 0) {
            let v = parse_json(line.trim()).unwrap();
            let id = v.get("id").and_then(|x| x.as_f64()).unwrap() as u64;
            let sh = match v.get("params") {
                Some(Json::Arr(a)) => a[0].as_str().unwrap().to_string(),
                _ => String::new(),
            };
            let n = u32::from_str_radix(&sh[..6], 16).unwrap();
            let x = match (v.get("method").and_then(|x| x.as_str()).unwrap(), used.contains(&sh)) {
                ("blockchain.scripthash.get_history", true) => format!("[{{\"tx_hash\":\"{}\",\"height\":{n}}}]", "AB".repeat(32)),
                ("blockchain.scripthash.get_history", false) => "[]".into(),
                _ => format!("{{\"confirmed\":{n},\"unconfirmed\":-{}}}", n / 7),
            };
            w.write_all(format!("{{\"id\":{id},\"result\":{x}}}\n").as_bytes()).unwrap();
            line.clear();
            if r.buffer().is_empty() {
                r2.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
    });
    (Conn { s: TcpStream::connect(addr).unwrap(), buf: Vec::new(), id: 0, old: false, open: Vec::new() }, rounds)
}

/// Ansehen und Senden suchen die Adressen auf verschiedenen Wegen und müssen immer dieselben finden: auch mit Lücken, ganz ohne Adressen
/// und am oberen Ende der Suche.
#[test]
fn wallet_ansehen_findet_dasselbe_wie_senden() {
    let acct = crate::lbrykeys::Account::from_xpub("xpub661MyMwAqRbcGWtPvbWh9sc2BCfw2cTeVDYF23o3N1t6UZ5wv3EMmDgp66FxHuDtWdft3B5eL5xQtyzAtkdmhhC95gjRjLzSTdkho95asu9").unwrap();
    let hash = |chain: u32, i: u32| crate::lbrykeys::electrum_scripthash(&crate::lbrykeys::script_for_public(&acct.key(chain, i).unwrap().public));
    let keys: Vec<Vec<String>> = [MAX_SCAN + 5, 60].iter().zip(0..).map(|(n, c)| (0..*n).map(|i| hash(c, i)).collect()).collect();
    let mut seed = 77u64;
    let mut dice = |n: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % n
    };
    for case in 0..16u64 {
        let mut used = std::collections::HashSet::new();
        for (c, k) in keys.iter().enumerate() {
            let (len, share) = match case {
                0 => (0, 0),
                1 if c == 0 => (400, 100), // alles benutzt, bis zum Ende der Suche
                1 | 2 => (1, 100),
                _ => (dice(40), [100, 60, 30, 12, 5][dice(5) as usize]),
            };
            used.extend(k.iter().take(len as usize).filter(|_| dice(100) < share).cloned());
            if c == 0 && case % 4 == 3 {
                used.insert(k[len as usize + 19].clone()); // letzte Adresse, die noch gefunden wird
            }
        }
        let (mut a, slow) = wallet_server(used.clone());
        let (addrs, next, n) = scan_account(&mut a, &acct).unwrap();
        let (mut b, fast) = wallet_server(used);
        let (seen, next2, n2) = look_account(&mut b, &acct).unwrap();
        assert_eq!((&next, n), (&next2, n2), "Fall {case}");
        assert_eq!(addrs.iter().map(|x| (x.chain, x.index, &x.address)).collect::<Vec<_>>(), seen.iter().map(|x| (x.chain, x.index, &x.address)).collect::<Vec<_>>(), "Fall {case}");
        assert!(seen.iter().all(|x| x.script == crate::lbrykeys::script_for_public(&acct.key(x.chain, x.index).unwrap().public) && x.txs[0].0 == "ab".repeat(32)));
        let (slow, fast) = (slow.load(std::sync::atomic::Ordering::Relaxed), fast.load(std::sync::atomic::Ordering::Relaxed));
        assert!(fast <= 14 && fast * 2 < slow, "Fall {case}: {slow} Wartezeiten vorher, {fast} jetzt");
        if case < 8 {
            println!("Fall {case}: {} Adressen, {slow} Wartezeiten vorher, {fast} jetzt", seen.len());
        }
    }
}

#[test]
fn tx_zwischenspeicher_begrenzt() {
    // Eigener Speicher: Andere Prüfungen leeren den gemeinsamen
    let id = |c: &str| txid_bytes(&c.repeat(32));
    let mut c = TxCache::default();
    c.put(id("a1").unwrap(), &[1, 2, 3]);
    assert_eq!((c.map.len(), c.bytes, id("zz"), txid_bytes("a1")), (1, 3, None, None));
    // Durchgänge über Tausende Einträge heben nichts auf. Das gilt nur für diesen Aufruf, auch wenn darin etwas schiefgeht
    let inner = passing(|| (PASSING.get(), passing(|| PASSING.get()), PASSING.get()));
    assert_eq!((inner, PASSING.get()), ((true, true, true), false));
    let _ = std::panic::catch_unwind(|| passing(|| panic!("Absicht")));
    assert!(!PASSING.get());
}

/// Hub, der nach `per` Antworten auflegt. Zählt Verbindungen und merkt sich die Fragen in der Reihenfolge, in der sie kamen.
fn short_hub(per: usize) -> (String, std::sync::Arc<std::sync::Mutex<Vec<(usize, String)>>>) {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap().to_string();
    let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let out = log.clone();
    std::thread::spawn(move || {
        for (n, s) in l.incoming().flatten().enumerate() {
            let log = log.clone();
            std::thread::spawn(move || {
                let mut w = s.try_clone().unwrap();
                for line in BufReader::new(s).lines().map_while(Result::ok).take(per + 1) {
                    let v = parse_json(&line).unwrap();
                    let (id, m) = (v.get("id").and_then(|x| x.as_f64()).unwrap(), v.get("method").and_then(|x| x.as_str()).unwrap().to_string());
                    log.lock().unwrap().push((n, m.clone()));
                    let r = if m == "server.version" { "[\"x\",\"1.2\"]" } else { "\"ja\"" };
                    let _ = w.write_all(format!("{{\"id\":{id},\"result\":{r}}}\n").as_bytes());
                }
                let _ = w.shutdown(std::net::Shutdown::Both);
            });
        }
    });
    (addr, out)
}

fn one(addr: &str) -> [(Vec<String>, bool); 4] {
    [(vec![addr.to_string()], false), (vec![], true), (vec![], false), (vec![], true)]
}

#[test]
fn verbindung_bleibt_fuer_die_naechste_frage() {
    let q = |c: &mut Conn, _: &str| c.call("frage", "[]").map(|j| j.as_str() == Some("ja"));
    let (addr, log) = short_hub(usize::MAX - 1);
    for _ in 0..4 {
        assert_eq!(ask(one(&addr), true, q), Ok(true));
    }
    let seen: Vec<(usize, String)> = std::mem::take(&mut log.lock().unwrap());
    assert_eq!(seen.iter().map(|x| x.0).max(), Some(0), "nur eine Verbindung: {seen:?}");
    assert_eq!(seen.iter().filter(|x| x.1 == "server.version").count(), 1);
    // Was nicht zweimal ankommen darf, bekommt eine eigene Verbindung
    assert_eq!(ask(one(&addr), false, q), Ok(true));
    assert_eq!(log.lock().unwrap()[0], (1, "server.version".to_string()));
}

#[test]
fn getrennte_verbindung_faellt_nicht_auf() {
    let q = |c: &mut Conn, _: &str| c.call("frage", "[]").map(|j| j.as_str() == Some("ja"));
    let (addr, log) = short_hub(1); // legt nach jeder Antwort auf
    for _ in 0..3 {
        assert_eq!(ask(one(&addr), true, q), Ok(true));
        std::thread::sleep(Duration::from_millis(30));
    }
    assert_eq!(log.lock().unwrap().iter().filter(|x| x.1 == "frage").count(), 3);
    assert!(!hub_state().down.iter().any(|d| d.addr == addr), "der Hub gilt nicht als ausgefallen");
    // Reißt eine neue Verbindung ab, ist es ein Ausfall
    let dead = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().to_string();
    assert!(ask(one(&dead), true, q).is_err());
    assert!(hub_state().down.iter().any(|d| d.addr == dead));
}

/// An einer neuen Liste rechnet der Suchserver länger, als eine tote Verbindung geduldet wird. Das Lebenszeichen vorneweg zeigt, dass er da ist.
#[test]
fn langsame_antwort_auf_offener_verbindung_wird_abgewartet() {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap().to_string();
    let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen = log.clone();
    std::thread::spawn(move || {
        for (n, s) in l.incoming().flatten().enumerate() {
            let seen = seen.clone();
            std::thread::spawn(move || {
                let mut w = s.try_clone().unwrap();
                for line in BufReader::new(s).lines().map_while(Result::ok) {
                    let v = parse_json(&line).unwrap();
                    let (id, m) = (v.get("id").and_then(|x| x.as_f64()).unwrap(), v.get("method").and_then(|x| x.as_str()).unwrap().to_string());
                    seen.lock().unwrap().push((n, m.clone()));
                    if m == "lang" {
                        std::thread::sleep(OLD_WAIT + Duration::from_millis(400));
                    }
                    let r = if m == "server.version" { "[\"x\",\"1.2\"]" } else { "\"ja\"" };
                    let _ = w.write_all(format!("{{\"id\":{id},\"result\":{r}}}\n").as_bytes());
                }
            });
        }
    });
    let frage = |m: &'static str| ask(one(&addr), true, |c, _| c.call(m, "[]"));
    frage("kurz").unwrap();
    let t = std::time::Instant::now();
    assert_eq!(frage("lang").unwrap().as_str(), Some("ja"));
    assert!(t.elapsed() < OLD_WAIT + Duration::from_millis(1500), "nur einmal gefragt: {:?}", t.elapsed());
    let l: Vec<_> = log.lock().unwrap().iter().map(|x| (x.0, x.1.clone())).collect();
    assert_eq!(l, [(0, "server.version"), (0, "kurz"), (0, "server.ping"), (0, "lang")].map(|(n, m)| (n, m.to_string())));
}

#[test]
fn transaktionen_verfallen() {
    let id = |n: u32| -> [u8; 32] { std::array::from_fn(|i| (n >> (8 * (i % 4))) as u8) };
    let mut c = TxCache::default();
    for n in 0..100u32 {
        c.put(id(n), &vec![0u8; 1000]);
    }
    c.put(id(7), &[1, 2]); // ersetzt: zählt nicht doppelt
    assert_eq!((c.map.len(), c.bytes), (100, 99_002));
    std::thread::sleep(Duration::from_millis(20));
    let t = std::time::Instant::now();
    std::thread::sleep(Duration::from_millis(5));
    c.map.get_mut(&id(3)).unwrap().0 = std::time::Instant::now();
    c.keep_after(t);
    assert_eq!((c.map.len(), c.bytes, c.map.contains_key(&id(3))), (1, 1000, true));
    // An der Grenze geht das am längsten unbenutzte Viertel, das Neueste bleibt
    let mut c = TxCache::default();
    let start = std::time::Instant::now();
    for n in 0..100_000u32 {
        c.put(id(n), &[0u8; 500]);
        // Nanosekunden: Auf einem schnellen Rechner läge das sonst schon in der Zukunft, und das Neueste gälte als das Älteste
        c.map.get_mut(&id(n)).unwrap().0 = start + Duration::from_nanos(n as u64);
        assert!(c.bytes <= TXC_MAX_BYTES && c.map.len() <= TXC_MAX_N);
    }
    assert!(c.map.len() > TXC_MAX_N / 2 && c.map.contains_key(&id(99_999)) && !c.map.contains_key(&id(0)));
    assert_eq!(c.bytes, c.map.len() * 500);
}

#[test]
fn geprueft_merkt_sich_die_fassung() {
    let r = |claim: &str, tx: &str| Resolved {
        txid: tx.repeat(32),
        nout: 0,
        height: 1,
        claim_id: claim.repeat(20),
        name: String::new(),
        amount: 0,
        meta: Default::default(),
        info: Default::default(),
        pay_script: Vec::new(),
        sig: None,
    };
    let (a, neu) = (r("a1", "b1"), r("a1", "b2"));
    assert_eq!((sig_key(&a), sig_key(&r("zz", "b1"))), (Some([0xa1a1_a1a1_a1a1_a1a1, 0xb1b1_b1b1_b1b1_b1b1]), None));
    SIG_DONE.lock().unwrap().get_or_insert_with(Default::default).insert(sig_key(&a).unwrap(), true);
    assert!(signed(&a) && !signed(&neu), "eine geänderte Fassung wird neu geprüft");
}
