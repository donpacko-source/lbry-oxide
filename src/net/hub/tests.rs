use super::*;
use crate::claim::tests::{RESOLVE_B64, TX_HEX};
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::sync::Mutex;

const WALLET_PHRASE: &str =
    "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";
static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// (txid, hex) der Vortransaktion, die der Attrappen-Hub für die Münze von Adresse (0,0) liefert.
static PREV: Mutex<Option<(String, String)>> = Mutex::new(None);
/// Für den Verlaufstest: ID -> Hex, und (ID, Höhe)-Liste, die jede benutzte Adresse meldet.
static TXS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
static HIST: Mutex<Vec<(String, i64)>> = Mutex::new(Vec::new());
/// SPV-Test: Header (aneinandergehängt) und Merkle-Beweise je Transaktion (txid -> (pos, Zweig)).
static HDRS: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static MERKLE: Mutex<Vec<(String, u64, Vec<String>)>> = Mutex::new(Vec::new());
static BAD_BROADCAST: Mutex<bool> = Mutex::new(false);

fn b64_encode(b: &[u8]) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        o.push(A[(n >> 18) as usize & 63] as char);
        o.push(A[(n >> 12) as usize & 63] as char);
        o.push(if c.len() > 1 {
            A[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        o.push(if c.len() > 2 {
            A[n as usize & 63] as char
        } else {
            '='
        });
    }
    o
}

#[test]
fn json_lesen_und_schreiben() {
    let v =
        parse_json(r#"{"id": 3, "result": ["a\n\"b\"", 1.5, true, null, {"x": []}], "u": "ä😀"}"#)
            .unwrap();
    assert_eq!(v.get("id").and_then(|x| x.as_f64()), Some(3.0));
    assert_eq!(v.get("u").and_then(|x| x.as_str()), Some("ä😀"));
    match v.get("result") {
        Some(Json::Arr(a)) => {
            assert_eq!(a.len(), 5);
            assert_eq!(a[0].as_str(), Some("a\n\"b\""));
        }
        x => panic!("{x:?}"),
    }
    assert!(parse_json("{\"a\":").is_err());
    assert!(parse_json("[1,2] x").is_err());
    assert!(parse_json(&"[".repeat(100)).is_err());
    assert_eq!(
        parse_json(&jstr("a\"b\\c\n\u{1}ä")).unwrap(),
        Json::Str("a\"b\\c\n\u{1}ä".to_string())
    );
}

#[test]
fn urls_werden_bereinigt() {
    assert_eq!(clean_url(" 2525 ").unwrap(), "lbry://2525");
    assert_eq!(
        clean_url("lbry://@kanal#4/video#7").unwrap(),
        "lbry://@kanal#4/video#7"
    );
    for (a, b) in [
        ("https://odysee.com/@Veritasium:f/teilchen:8", "lbry://@Veritasium#f/teilchen#8"),
        ("https://odysee.com/@Veritasium:f?view=about", "lbry://@Veritasium#f"),
        ("http://www.odysee.com/@M%C3%BCller:4/", "lbry://@Müller#4"),
        ("https://odysee.com/video-ohne-kanal:0c1", "lbry://video-ohne-kanal#0c1"),
        ("https://odysee.com/@a:b:c", "lbry://@a:b#c"),
    ] {
        assert_eq!(clean_url(a).unwrap(), b);
    }
    assert_eq!(clean_url("https://odysee.com/$/embed/x").unwrap(), "lbry://https://odysee.com/$/embed/x");
    assert!(clean_url("").is_err());
    assert!(clean_url("a b").is_err());
    assert!(clean_url("a\"b").is_err());
    assert!(clean_url(&"x".repeat(400)).is_err());
}

/// Attrappen-Hub: beantwortet version, resolve, search und transaction.get mit den echten Daten.
fn fake_hub(break_tx: bool) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for conn in l.incoming() {
            let Ok(s) = conn else { continue };
            std::thread::spawn(move || {
                let mut w = s.try_clone().unwrap();
                for line in BufReader::new(s).lines() {
                    let Ok(line) = line else { break };
                    let v = parse_json(&line).unwrap();
                    let id = v.get("id").and_then(|x| x.as_f64()).unwrap() as u64;
                    let m = v
                        .get("method")
                        .and_then(|x| x.as_str())
                        .unwrap()
                        .to_string();
                    let reply = match m.as_str() {
                        "server.version" => format!("{{\"jsonrpc\":\"2.0\",\"result\":[\"0.107.0\",\"1.2\"],\"id\":{id}}}"),
                        "blockchain.claimtrie.resolve" => {
                            format!("{{\"jsonrpc\":\"2.0\",\"result\":\"{RESOLVE_B64}\",\"id\":{id}}}")
                        }
                        "blockchain.claimtrie.search" => {
                            SEEN.lock().unwrap().push(line.clone());
                            // Gesamtzahl 6 anhängen (Feld 3 = Varint 6)
                            let mut raw = crate::claim::base64_decode(RESOLVE_B64).unwrap();
                            raw.extend_from_slice(&[0x18, 0x06]);
                            format!("{{\"jsonrpc\":\"2.0\",\"result\":\"{}\",\"id\":{id}}}", b64_encode(&raw))
                        }
                        "blockchain.scripthash.get_history" => {
                            let sh = v.get("params").and_then(|p| match p { Json::Arr(a) => a.first().and_then(|x| x.as_str().map(|s| s.to_string())), _ => None }).unwrap_or_default();
                            let acct = crate::lbrykeys::Account::from_phrase(WALLET_PHRASE).unwrap();
                            let hit = [(0u32, 0u32), (0, 2), (1, 0)].iter().any(|(c, i)| {
                                let k = acct.key(*c, *i).unwrap();
                                crate::lbrykeys::electrum_scripthash(&crate::lbrykeys::script_for_public(&k.public)) == sh
                            });
                            let hist = HIST.lock().unwrap().clone();
                            let r = if hit && !hist.is_empty() {
                                format!("[{}]", hist.iter().map(|(i, h)| format!("{{\"tx_hash\":\"{i}\",\"height\":{h}}}")).collect::<Vec<_>>().join(","))
                            } else if hit { "[{\"tx_hash\":\"aa\",\"height\":5}]".to_string() } else { "[]".to_string() };
                            format!("{{\"jsonrpc\":\"2.0\",\"result\":{r},\"id\":{id}}}")
                        }
                        "blockchain.scripthash.get_balance" => {
                            format!("{{\"jsonrpc\":\"2.0\",\"result\":{{\"confirmed\":150000000,\"unconfirmed\":-5}},\"id\":{id}}}")
                        }
                        "blockchain.scripthash.listunspent" => {
                            let prev = PREV.lock().unwrap().clone();
                            let acct = crate::lbrykeys::Account::from_phrase(WALLET_PHRASE).unwrap();
                            let sh = v.get("params").and_then(|p| match p { Json::Arr(a) => a.first().and_then(|x| x.as_str().map(|s| s.to_string())), _ => None }).unwrap_or_default();
                            let k = acct.key(0, 0).unwrap();
                            let mine = crate::lbrykeys::electrum_scripthash(&crate::lbrykeys::script_for_public(&k.public)) == sh;
                            let r = match (mine, prev) {
                                (true, Some((txid, _))) => format!("[{{\"tx_hash\":\"{txid}\",\"tx_pos\":0,\"height\":7,\"value\":999}},{{\"tx_hash\":\"{txid}\",\"tx_pos\":0,\"height\":0,\"value\":1}}]"),
                                _ => "[]".to_string(),
                            };
                            format!("{{\"jsonrpc\":\"2.0\",\"result\":{r},\"id\":{id}}}")
                        }
                        "blockchain.block.headers" => {
                            let ps = match v.get("params") { Some(Json::Arr(a)) => a.iter().filter_map(|x| x.as_f64()).collect::<Vec<_>>(), _ => vec![] };
                            let all = HDRS.lock().unwrap().clone();
                            let (s, n) = (ps[0] as usize, ps[1] as usize);
                            let end = (s + n).min(all.len() / 112);
                            let mut hex = crate::claim::to_hex(&all[(s.min(end)) * 112..end * 112]);
                            if n == 1 && hex.is_empty() {
                                let mut hdr = vec![0u8; 112];
                                hdr[100..104].copy_from_slice(&1_700_000_000u32.to_le_bytes());
                                hex = crate::claim::to_hex(&hdr);
                            }
                            format!("{{\"jsonrpc\":\"2.0\",\"result\":{{\"count\":{},\"hex\":\"{hex}\",\"max\":2016}},\"id\":{id}}}", end - s.min(end))
                        }
                        "blockchain.headers.subscribe" => {
                            let all = HDRS.lock().unwrap().clone();
                            let h = all.len() / 112 - 1;
                            format!("{{\"jsonrpc\":\"2.0\",\"result\":{{\"height\":{h},\"hex\":\"{}\"}},\"id\":{id}}}", crate::claim::to_hex(&all[h * 112..]))
                        }
                        "blockchain.transaction.get_merkle" => {
                            let asked = v.get("params").and_then(|p| match p { Json::Arr(a) => a.first().and_then(|x| x.as_str().map(|s| s.to_string())), _ => None }).unwrap_or_default();
                            let m = MERKLE.lock().unwrap().iter().find(|(i, _, _)| *i == asked).cloned();
                            match m {
                                Some((_, pos, br)) => format!("{{\"jsonrpc\":\"2.0\",\"result\":{{\"block_height\":3,\"pos\":{pos},\"merkle\":[{}]}},\"id\":{id}}}", br.iter().map(|b| format!("\"{b}\"")).collect::<Vec<_>>().join(",")),
                                None => format!("{{\"jsonrpc\":\"2.0\",\"error\":{{\"code\":1,\"message\":\"kein Beweis\"}},\"id\":{id}}}"),
                            }
                        }
                        "blockchain.estimatefee" => format!("{{\"jsonrpc\":\"2.0\",\"result\":0.0001,\"id\":{id}}}"),
                        "blockchain.transaction.broadcast" => {
                            let hex = v.get("params").and_then(|p| match p { Json::Arr(a) => a.first().and_then(|x| x.as_str().map(|s| s.to_string())), _ => None }).unwrap_or_default();
                            let raw = crate::claim::from_hex(&hex).unwrap();
                            let id_hex = if *BAD_BROADCAST.lock().unwrap() { "00".repeat(32) } else { crate::tx::txid_of(&raw) };
                            format!("{{\"jsonrpc\":\"2.0\",\"result\":\"{id_hex}\",\"id\":{id}}}")
                        }
                        "blockchain.transaction.get" => {
                            let asked = v.get("params").and_then(|p| match p { Json::Arr(a) => a.first().and_then(|x| x.as_str().map(|s| s.to_string())), _ => None }).unwrap_or_default();
                            let prev = PREV.lock().unwrap().clone();
                            let mut hex = TX_HEX.to_string();
                            if let Some((_, h)) = TXS.lock().unwrap().iter().find(|(i, _)| *i == asked) {
                                hex = h.clone();
                            }
                            if let Some((txid, h)) = prev {
                                if txid == asked {
                                    hex = h;
                                }
                            }
                            if break_tx {
                                hex.replace_range(300..302, "00");
                            }
                            format!("{{\"jsonrpc\":\"2.0\",\"result\":\"{hex}\",\"id\":{id}}}")
                        }
                        _ => format!("{{\"jsonrpc\":\"2.0\",\"error\":{{\"code\":-32601,\"message\":\"unknown method\"}},\"id\":{id}}}"),
                    };
                    // erst eine fremde Benachrichtigung, dann die Antwort in zwei Stücken
                    let _ = w.write_all(
                        b"{\"method\":\"blockchain.headers.subscribe\",\"params\":[]}\n",
                    );
                    let (a, b) = reply.split_at(reply.len() / 2);
                    let _ = w.write_all(a.as_bytes());
                    let _ = w.flush();
                    std::thread::sleep(Duration::from_millis(5));
                    let _ = w.write_all(format!("{b}\n").as_bytes());
                }
            });
        }
    });
    addr
}

#[test]
fn aufloesen_und_suchen_gegen_attrappen_hub() {
    let good = fake_hub(false);
    let bad = fake_hub(true);
    // 1) unerreichbarer Server zuerst, danach ein guter: es muss weiterprobiert werden
    std::env::set_var("LBRY_HUBS", format!("127.0.0.1:1,{good}"));
    let a = resolve("lbry://2525#74e9985de8bb74aa370f379f0c67cbc7efd2648a").unwrap();
    assert_eq!(a.server, good);
    assert_eq!(a.items.len(), 1);
    assert_eq!(a.rejected, 0);
    let r = &a.items[0];
    assert_eq!(r.claim_id, "74e9985de8bb74aa370f379f0c67cbc7efd2648a");
    assert_eq!(r.info.title, "In the year 2525");
    let js = answer_json(&a, &|h| h.starts_with("bf6164"));
    let parsed = parse_json(&js).unwrap();
    assert_eq!(parsed.get("ok"), Some(&Json::Bool(true)));
    match parsed.get("items") {
        Some(Json::Arr(items)) => {
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].get("local"), Some(&Json::Bool(true)));
            assert_eq!(
                items[0].get("size").and_then(|x| x.as_f64()),
                Some(43344575.0)
            );
            assert_eq!(
                items[0].get("title").and_then(|x| x.as_str()),
                Some("In the year 2525")
            );
        }
        x => panic!("{x:?}"),
    }
    // 2) Suche
    let s = search("2525", 5, "", "").unwrap();
    assert_eq!(s.items.len(), 1);
    // 2a) Kanal-Suche setzt claim_type
    SEEN.lock().unwrap().clear();
    let _ = search("repo", 5, "channel", "").unwrap();
    assert!(SEEN
        .lock()
        .unwrap()
        .last()
        .unwrap()
        .contains("\"claim_type\":\"channel\""));
    SEEN.lock().unwrap().clear();
    let _ = search("repo", 5, "x\"y", "").unwrap();
    assert!(!SEEN.lock().unwrap().last().unwrap().contains("claim_type"));
    // 2b) Kanal-Ansicht: Parameter, Seitenzähler
    SEEN.lock().unwrap().clear();
    let ch = channel("4F97D4081484DBE0693A9E5A0507339A65E13AB5", 5, 12).unwrap();
    assert_eq!(ch.total, 6);
    assert_eq!(ch.offset, 5);
    assert_eq!(ch.items.len(), 1);
    {
        let seen = SEEN.lock().unwrap();
        let req = seen.last().expect("Anfrage gesehen");
        assert!(
            req.contains("\"channel_ids\":[\"4f97d4081484dbe0693a9e5a0507339a65e13ab5\"]"),
            "{req}"
        );
        assert!(
            req.contains("\"offset\":5") && req.contains("\"limit\":12"),
            "{req}"
        );
        assert!(req.contains("\"order_by\":[\"release_time\"]"), "{req}");
    }
    let js = parse_json(&answer_json(&ch, &|_| false)).unwrap();
    assert_eq!(js.get("total").and_then(|x| x.as_f64()), Some(6.0));
    assert_eq!(js.get("offset").and_then(|x| x.as_f64()), Some(5.0));
    assert!(channel("zz", 0, 5).is_err());
    assert!(channel(&"a".repeat(41), 0, 5).is_err());
    // 2c) Wallet-Ansicht: Lücke von 20 überbrückt, benutzte Adressen gefunden, nächste freie Adresse
    let acct = crate::lbrykeys::Account::from_phrase(WALLET_PHRASE).unwrap();
    let xpub = acct.xpub();
    let w = wallet_view(&xpub).unwrap();
    let idx: Vec<(u32, u32)> = w.addrs.iter().map(|a| (a.chain, a.index)).collect();
    assert_eq!(idx, vec![(0, 0), (0, 2), (1, 0)]);
    assert_eq!(w.next_receive, acct.address(0, 1).unwrap());
    assert_eq!(w.scanned, 23 + 7); // Empfang 0..22 (bis 20 leer nach Index 2), Wechselgeld 0..6
    let wj = parse_json(&wallet_json(&w)).unwrap();
    assert_eq!(
        wj.get("confirmed").and_then(|x| x.as_f64()),
        Some(450000000.0)
    );
    assert_eq!(wj.get("unconfirmed").and_then(|x| x.as_f64()), Some(-15.0));
    assert!(wallet_view("xprv9s21ZrQH143K42ovpZygnjfHdAqSd9jo7zceDfPRogM7bkkoNVv7DRNLEoB8HoirMgH969NrgL8jNzLEegqFzPRWM37GXd4uE8uuRkx4LAe").is_err());
    // 2d) Senden: Münzen holen (Vortransaktion wird nachgerechnet), Gebühr vom Server, Broadcast prüfen
    {
        use crate::tx::*;
        let k0 = acct.key(0, 0).unwrap();
        let prev = Tx {
            version: 1,
            inputs: vec![TxIn {
                prev_txid: [9; 32],
                vout: 0,
                script_sig: vec![],
                sequence: 0xffff_ffff,
            }],
            outputs: vec![TxOut {
                value: 3 * DEWIES,
                script: crate::lbrykeys::script_for_public(&k0.public),
            }],
            locktime: 0,
        };
        let praw = prev.serialize();
        *PREV.lock().unwrap() = Some((txid_of(&praw), crate::claim::to_hex(&praw)));
        std::env::set_var("LBRY_HUBS", &good);
        let ctx = spend_context(&xpub).unwrap();
        assert_eq!(ctx.coins.len(), 1); // die unbestätigte (height 0) wird nicht angeboten
        assert_eq!(ctx.coins[0].value, 3 * DEWIES); // Wert aus der Vortransaktion, nicht die 999 des Servers
        assert_eq!(ctx.rate, 10);
        assert_eq!(ctx.fee_source, "Server");
        assert_eq!(ctx.change_address, acct.address(1, 1).unwrap()); // (1,0) ist benutzt
        let to = acct.address(0, 9).unwrap();
        let d = plan(
            &ctx.coins,
            script_for_address(&to).unwrap(),
            Some(DEWIES),
            ctx.rate,
            ctx.change_script.clone(),
        )
        .unwrap();
        let raw = d
            .sign(&|c, i| {
                let k = acct.key(c, i)?;
                Ok((k.private.unwrap(), k.public))
            })
            .unwrap();
        assert_eq!(broadcast(&raw).unwrap(), txid_of(&raw));
        *BAD_BROADCAST.lock().unwrap() = true;
        assert!(broadcast(&raw).unwrap_err().contains("andere ID"));
        *BAD_BROADCAST.lock().unwrap() = false;
        // Server liefert eine andere Vortransaktion als angefragt: Münze wird nicht akzeptiert
        *PREV.lock().unwrap() = Some((
            txid_of(&praw),
            crate::claim::to_hex(&{
                let mut x = praw.clone();
                x[10] ^= 1;
                x
            }),
        ));
        assert!(spend_context(&xpub).is_err());
        *PREV.lock().unwrap() = None;
    }
    // 2e) Verlauf: Empfang und Senden, Beträge/Gebühr selbst berechnet, Zeit aus dem Header
    {
        use crate::tx::*;
        let k0 = acct.key(0, 0).unwrap();
        let k1 = acct.key(1, 0).unwrap();
        let s0 = crate::lbrykeys::script_for_public(&k0.public);
        let s1 = crate::lbrykeys::script_for_public(&k1.public);
        let other = script_for_address(&acct.address(0, 9).unwrap()).unwrap();
        let rx = Tx {
            version: 1,
            inputs: vec![TxIn {
                prev_txid: [5; 32],
                vout: 0,
                script_sig: vec![],
                sequence: 0xffff_ffff,
            }],
            outputs: vec![TxOut {
                value: 3 * DEWIES,
                script: s0,
            }],
            locktime: 0,
        };
        let sp = Tx {
            version: 1,
            inputs: vec![TxIn {
                prev_txid: txid_bytes(&rx.txid()).unwrap(),
                vout: 0,
                script_sig: vec![],
                sequence: 0xffff_ffff,
            }],
            outputs: vec![
                TxOut {
                    value: DEWIES,
                    script: other,
                },
                TxOut {
                    value: 2 * DEWIES - 3100,
                    script: s1,
                },
            ],
            locktime: 0,
        };
        *TXS.lock().unwrap() = vec![
            (rx.txid(), crate::claim::to_hex(&rx.serialize())),
            (sp.txid(), crate::claim::to_hex(&sp.serialize())),
        ];
        *HIST.lock().unwrap() = vec![(rx.txid(), 7), (sp.txid(), 0)];
        std::env::set_var("LBRY_HUBS", &good);
        let (_srv, _, items) = wallet_history(&xpub, 0, HISTORY_PAGE).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].txid, sp.txid()); // unbestätigt zuerst
        assert_eq!(
            (items[0].net, items[0].fee, items[0].kind),
            (-(DEWIES as i64) - 3100, Some(3100), "Gesendet")
        );
        assert_eq!(items[0].time, None);
        assert_eq!(
            (items[1].net, items[1].kind, items[1].time),
            (3 * DEWIES as i64, "Empfangen", Some(1_700_000_000))
        );
        let js = parse_json(&history_json("x", items.len(), &items)).unwrap();
        assert!(matches!(js.get("items"), Some(Json::Arr(a)) if a.len() == 2));
        // Nur die neueste Seite: Die Münze stammt aus einer älteren Zahlung und wird dazugeholt, der Betrag stimmt trotzdem
        let (_, total, page) = wallet_history(&xpub, 0, 1).unwrap();
        assert_eq!((total, page.len(), page[0].net, page[0].fee, page[0].kind), (2, 1, -(DEWIES as i64) - 3100, Some(3100), "Gesendet"));
        let (_, total, page) = wallet_history(&xpub, 1, HISTORY_PAGE).unwrap();
        assert_eq!((total, page.len(), page[0].txid == rx.txid()), (2, 1, true));
        assert!(wallet_history(&xpub, 9, HISTORY_PAGE).unwrap().2.is_empty());
        // Für die Benachrichtigungen: alle Zahlungen, ausgewertet nur die neuen
        let (all, new) = wallet_news(&xpub, 40, |_, h| h > 0).unwrap();
        assert_eq!((all.len(), new.len(), new[0].kind), (2, 1, "Empfangen"));
        // veränderte Transaktion: Hash passt nicht zur ID -> Fehler statt falscher Anzeige
        let mut bad = rx.serialize();
        bad[6] ^= 1;
        *TXS.lock().unwrap() = vec![
            (rx.txid(), crate::claim::to_hex(&bad)),
            (sp.txid(), crate::claim::to_hex(&sp.serialize())),
        ];
        assert!(wallet_history(&xpub, 0, HISTORY_PAGE)
            .unwrap_err()
            .contains("Hash passt nicht"));
        // einzelne fremde Adresse ansehen (Großschreibung der Tastatur wird verziehen)
        *TXS.lock().unwrap() = vec![(rx.txid(), crate::claim::to_hex(&rx.serialize())), (sp.txid(), crate::claim::to_hex(&sp.serialize()))];
        let a0 = acct.address(0, 0).unwrap();
        let up = format!("{}{}", a0[..1].to_uppercase(), &a0[1..]);
        let av = address_view(&up).unwrap();
        assert_eq!(av.address, a0);
        assert_eq!(av.confirmed, 150000000); // Zahl vom Attrappen-Hub
        assert_eq!(av.items.len(), 2);
        let aj = parse_json(&address_json(&av)).unwrap();
        assert_eq!(aj.get("address").and_then(|x| x.as_str()), Some(a0.as_str()));
        assert!(matches!(aj.get("items"), Some(Json::Arr(a)) if a.len() == 2));
        assert!(address_view("xyz").is_err());
        TXS.lock().unwrap().clear();
        HIST.lock().unwrap().clear();
    }
    // 2f) SPV: Header über den Hub holen und prüfen, danach Verlauf mit Merkle-Beweisen
    {
        use crate::tx::*;
        use crate::spv_run::tests::{easy_params, mine};
        let k0 = acct.key(0, 0).unwrap();
        let rx = Tx { version: 1, inputs: vec![TxIn { prev_txid: [5; 32], vout: 0, script_sig: vec![], sequence: 0xffff_ffff }], outputs: vec![TxOut { value: 3 * DEWIES, script: crate::lbrykeys::script_for_public(&k0.public) }], locktime: 0 };
        let other = TxOut { value: 1, script: vec![0x51] };
        let sp = Tx { version: 1, inputs: vec![TxIn { prev_txid: txid_bytes(&rx.txid()).unwrap(), vout: 0, script_sig: vec![], sequence: 0xffff_ffff }], outputs: vec![other], locktime: 0 };
        let (i0, i1) = (txid_bytes(&rx.txid()).unwrap(), txid_bytes(&sp.txid()).unwrap());
        let mut cat = i0.to_vec();
        cat.extend_from_slice(&i1);
        let root = crate::claim::sha256d(&cat);
        let mut p = easy_params(vec![], [0; 32]);
        let mut hs: Vec<Vec<u8>> = Vec::new();
        for i in 0..8usize {
            let h = mine(&p, hs.last().map(|x| &x[..]), if i > 1 { Some(&hs[i - 2][..]) } else { None }, 1_000_000 + i as u32 * 150, if i == 3 { root } else { [i as u8; 32] });
            if i == 0 { p.genesis_hash = crate::spv::block_hash(&h); }
            hs.push(h);
        }
        *HDRS.lock().unwrap() = hs.concat();
        let dir = std::env::temp_dir().join(format!("hubspv-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let hf = dir.join("h.dat");
        std::env::set_var("LBRY_HEADERS_FILE", hf.to_str().unwrap());
        std::env::set_var("LBRY_HUBS", &good);
        let store = crate::spv_run::store();
        let r = spv_sync(&store, &p, &mut |_| {}).unwrap();
        assert_eq!((r.added, r.height, r.tip), (8, Some(7), 7));
        assert_eq!(store.len(), 8);
        // Verlauf: beide Transaktionen in Block 3, Beweise vom Hub
        let disp = |b: &[u8; 32]| crate::spv::hex_internal(b);
        *MERKLE.lock().unwrap() = vec![(rx.txid(), 0, vec![disp(&i1)]), (sp.txid(), 1, vec![disp(&i0)])];
        *TXS.lock().unwrap() = vec![(rx.txid(), crate::claim::to_hex(&rx.serialize())), (sp.txid(), crate::claim::to_hex(&sp.serialize()))];
        *HIST.lock().unwrap() = vec![(rx.txid(), 3), (sp.txid(), 3)];
        let (_s, _, items) = wallet_history(&xpub, 0, HISTORY_PAGE).unwrap();
        assert_eq!(items.len(), 2);
        for it in &items {
            assert_eq!((it.proof, it.confirmations), ("ok", 5), "{:?}", it);
            assert_eq!(it.time, Some(1_000_000 + 3 * 150)); // Zeit aus dem eigenen Header
        }
        let js = parse_json(&history_json("x", items.len(), &items)).unwrap();
        assert!(matches!(js.get("items"), Some(Json::Arr(a)) if a[0].get("proof").and_then(|x| x.as_str()) == Some("ok")));
        // falscher Beweis vom Hub -> "fail"
        *MERKLE.lock().unwrap() = vec![(rx.txid(), 1, vec![disp(&i1)]), (sp.txid(), 1, vec![disp(&i0)])];
        crate::hub::clear_proven_for_tests();
        let (_s, _, items2) = wallet_history(&xpub, 0, HISTORY_PAGE).unwrap();
        let by = |id: &str| items2.iter().find(|i| i.txid == id).unwrap().proof;
        assert_eq!((by(&rx.txid()), by(&sp.txid())), ("fail", "ok"));
        // kein Beweis vom Hub -> "none" (unbekannt), nicht "ok"
        *MERKLE.lock().unwrap() = vec![];
        crate::hub::clear_proven_for_tests();
        let (_s, _, items3) = wallet_history(&xpub, 0, HISTORY_PAGE).unwrap();
        assert!(items3.iter().all(|i| i.proof == "none"));
        *TXS.lock().unwrap() = vec![];
        *HIST.lock().unwrap() = vec![];
        *MERKLE.lock().unwrap() = vec![];
        std::env::remove_var("LBRY_HEADERS_FILE");
        let _ = std::fs::remove_dir_all(&dir);
    }
    // 3) Server liefert eine veränderte Transaktion: Treffer wird verworfen, nicht angezeigt
    crate::hub::clear_txc_for_tests();
    std::env::set_var("LBRY_HUBS", &bad);
    let a = resolve("2525").unwrap();
    assert_eq!(a.items.len(), 0);
    assert_eq!(a.rejected, 1);
    // 4) niemand erreichbar
    std::env::set_var("LBRY_HUBS", "127.0.0.1:1");
    let e = resolve("2525").err().unwrap();
    assert!(e.contains("kein Wallet-Server erreichbar"), "{e}");
    assert!(search("", 5, "", "").is_err());
    assert!(resolve("a b").is_err());
}

#[test]
fn entdecken_parameter() {
    let tags = clean_tags(" Politik, NEWS ,politik,, a/b<c>, x1, y2, z3, w4");
    assert_eq!(tags, vec!["politik", "news", "abc", "x1", "y2"]);
    let neu = discover_params("new", "de", &["news".to_string()], 7, 24, 12, 1_700_000_000);
    assert!(neu.contains("\"order_by\":[\"release_time\"]") && neu.contains("\"release_time\":\"<1700000000\""), "{neu}");
    assert!(neu.contains("\"any_languages\":[\"de\"]") && neu.contains("\"any_tags\":[\"news\"]"), "{neu}");
    assert!(neu.contains("\"offset\":24") && neu.contains("\"limit\":12") && neu.contains("\"valid_channel_signature\":true"), "{neu}");
    assert!(parse_json(&neu).is_ok(), "{neu}");
    let top = discover_params("top", "", &[], 7, 0, 12, 1_700_000_000);
    assert!(top.contains("\"order_by\":[\"effective_amount\"]") && top.contains("\"release_time\":[\">1699395200\",\"<1700604800\"]"), "{top}");
    assert!(!top.contains("any_languages") && !top.contains("any_tags"));
    let ewig = discover_params("top", "", &[], 0, 0, 12, 1_700_000_000);
    // Auch ohne Zeitraum: höchstens eine Woche in die Zukunft (Ankündigung)
    assert!(ewig.contains("\"release_time\":\"<1700604800\""), "{ewig}");
    let tr = discover_params("trend", "xx1", &[], 0, 999_999_999, 500, 5);
    assert!(tr.contains("trending_group") && !tr.contains("any_languages"), "{tr}");
    assert!(tr.contains(&format!("\"release_time\":[\">0\",\"<{}\"]", 5 + FUTURE_SLACK)), "{tr}");
    assert!(tr.contains("\"offset\":100000") && tr.contains(&format!("\"limit\":{}", MAX_SEARCH)), "{tr}");
    assert!(parse_json(&tr).is_ok() && parse_json(&top).is_ok() && parse_json(&ewig).is_ok());
    // Alle Videos: nur das letzte Jahr. Seltene Inhalte und Themen: ohne untere Grenze
    let t = 1_800_000_000;
    let tr = discover_params_k("video", "trend", "de", &[], 0, 0, 12, t);
    assert!(tr.contains(&format!("\"release_time\":[\">{}\",\"<{}\"]", t - 365 * 86400, t + FUTURE_SLACK)), "{tr}");
    for (k, tags) in [("software", vec![]), ("article", vec![]), ("video", vec!["musik".to_string()])] {
        let tr = discover_params_k(k, "trend", "", &tags, 0, 0, 12, t);
        assert!(tr.contains(&format!("\"release_time\":\"<{}\"", t + FUTURE_SLACK)), "{tr}");
    }
    // Unbekannte Sortierung fällt auf "neu" zurück
    assert!(discover_params("quatsch", "", &[], 0, 0, 12, 100).contains("release_time"));
}

#[test]
fn ki_bereich_hat_eigene_typen_und_tags() {
    let (t, tags) = kind_filter("ai");
    assert!(t.contains("binary"));
    assert!(tags.contains(&"gguf") && tags.contains(&"safetensors") && tags.contains(&"lora"));
    let p = discover_params_k("ai", "new", "", &[], 0, 0, 12, 100);
    assert!(p.contains("\"any_tags\":[\"ai\"") && parse_json(&p).is_ok(), "{p}");
    // eigene Tags ersetzen die Standard-Tags
    assert!(discover_params_k("ai", "new", "", &["onnx".to_string()], 0, 0, 12, 100).contains("\"any_tags\":[\"onnx\"]"));
}

/// Hub mit festen Antworten je Methode (`{}` = Fehler „unknown method“).
fn plain_hub(answers: Vec<(&'static str, String)>) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let answers = answers.clone();
            std::thread::spawn(move || {
                let mut w = s.try_clone().unwrap();
                for line in BufReader::new(s).lines().map_while(Result::ok) {
                    let v = parse_json(&line).unwrap();
                    let (id, m) = (v.get("id").and_then(|x| x.as_f64()).unwrap(), v.get("method").and_then(|x| x.as_str()).unwrap().to_string());
                    let r = match answers.iter().find(|a| a.0 == m) {
                        Some((_, r)) => format!("{{\"id\":{id},\"result\":{r}}}\n"),
                        None => format!("{{\"id\":{id},\"error\":{{\"code\":-32601,\"message\":\"unknown method\"}}}}\n"),
                    };
                    let _ = w.write_all(r.as_bytes());
                }
            });
        }
    });
    addr
}

fn answers(genesis: &str, age: u64, search: &str) -> Vec<(&'static str, String)> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let mut h = [0u8; 112];
    h[100..104].copy_from_slice(&((now - age) as u32).to_le_bytes());
    vec![
        ("server.version", "[\"0.107.0\",\"1.2\"]".into()),
        ("server.features", format!("{{\"genesis_hash\":\"{genesis}\",\"protocol_max\":\"0.199.0\"}}")),
        ("server.peers.subscribe", "[\"hub.example:50001\",\"nur-name.example\",\"../boese:1\",[\"203.0.113.7\",\"alt.example\",[\"v1.2\",\"s50002\",\"t50003\"]],7]".into()),
        ("blockchain.headers.subscribe", format!("{{\"height\":2250000,\"hex\":\"{}\"}}", crate::claim::to_hex(&h))),
        ("blockchain.claimtrie.search", format!("\"{search}\"")),
        ("blockchain.transaction.get", format!("\"{TX_HEX}\"")),
    ]
}

#[test]
fn gefundene_hubs_werden_geprueft() {
    let good = plain_hub(answers(GENESIS, 300, RESOLVE_B64));
    let (peers, r) = look(&good, true);
    let r = r.unwrap();
    assert_eq!((r.height, r.at), (2_250_000, Some(good.parse().unwrap())));
    assert_eq!(peers, ["hub.example:50001", "nur-name.example:50001", "alt.example:50003"]);
    let bad = |a: Vec<(&'static str, String)>| look(&plain_hub(a), true).1.err().unwrap();
    assert_eq!(bad(answers(&"00".repeat(32), 300, RESOLVE_B64)), "andere Kette");
    assert_eq!(bad(answers(GENESIS, 7 * 3600, RESOLVE_B64)), "steht seit 7 Stunden still");
    assert_eq!(bad(answers(GENESIS, 300, "")), "Suche ohne prüfbaren Treffer");
    let mut a = answers(GENESIS, 300, RESOLVE_B64);
    a[5].1 = format!("\"{}\"", TX_HEX.replacen("00", "01", 3)); // Transaktion passt nicht zum Treffer
    crate::hub::clear_txc_for_tests();
    assert_eq!(bad(a), "Suche ohne prüfbaren Treffer");
    // Ein fremder Hub, der die Suche gar nicht kennt
    assert!(bad(vec![answers(GENESIS, 300, "").remove(0)]).contains("unknown method"));
}

#[test]
fn stumme_hubs_halten_nicht_auf() {
    let silent = TcpListener::bind("127.0.0.1:0").unwrap(); // nimmt an und schweigt
    let quiet = silent.local_addr().unwrap().to_string();
    let good = plain_hub(answers(GENESIS, 0, ""));
    let t = std::time::Instant::now();
    let mut d = Dial::new(vec!["127.0.0.1:1".into(), quiet, good.clone()], false, false);
    assert!(d.next().unwrap().1.is_err());
    let (addr, c) = d.next().unwrap();
    assert!(addr == good && c.is_ok());
    assert!(t.elapsed() < Duration::from_secs(4), "{:?}", t.elapsed());
    assert!(Dial::new(vec![], false, false).next().is_none());
}

#[test]
fn reihenfolge_der_hubs() {
    let l = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let mut g = HubState { last_good: None, down: Vec::new(), tip: None };
    let show = |g: &HubState| g.groups(l(&["a", "b"]), l(&["x", "y"])).map(|(g, _)| g.concat()).join("|");
    assert_eq!(show(&g), "ab|xy||");
    g.last_good = Some("b".into());
    assert_eq!(show(&g), "ba|xy||"); // zuletzt erfolgreich zuerst
    g.note("a", false);
    assert_eq!(show(&g), "b|xy|a|");
    g.note("b", false);
    g.note("x", false);
    assert_eq!(show(&g), "|y|ab|x");
    g.note("a", true);
    assert_eq!(show(&g), "a|y|b|x");
    // Wer hinterherhinkt, bleibt hinten, auch wenn er antwortet
    g.fresh("a", false);
    g.note("a", true);
    assert_eq!(show(&g), "|y|ab|x");
    g.fresh("a", true);
    assert_eq!(show(&g), "a|y|b|x");
    assert!(lost("lesen: Zeit abgelaufen") && lost("Server hat die Verbindung geschlossen") && !lost("blockchain.transaction.get: No such mempool or blockchain transaction."));
}

#[test]
fn zahlen_grosser_kanaele() {
    // Normale Kanäle: Die Zahlen des Suchservers gelten, auch wenn die eigene Zählung älter ist
    assert_eq!(type_counts([663, 41, 622, 0, 0, 0, 0], Some(600)), ([663, 41, 622, 0, 0, 41], false));
    // Wie RT: Der Suchserver hört bei 10.000 auf, die eigene Zählung nicht. Livestreams ohne Datei stehen nicht in der Liste
    assert_eq!(type_counts([10_000, 10_000, 3, 0, 2, 1, 6], Some(30_512)), ([30_512, 30_500, 3, 0, 2, 30_503], false));
    // Noch nicht gezählt: so viele oder mehr
    assert_eq!(type_counts([10_000, 10_000, 3, 0, 0, 0, 0], None), ([10_000, 10_000, 3, 0, 0, 9_997], true));
    // Neuere Suchserver zählen nur bis 1.000, auch bei mittelgroßen Kanälen
    assert_eq!(type_counts([1_000, 1_000, 40, 0, 0, 0, 0], Some(2_350)), ([2_350, 2_310, 40, 0, 0, 2_310], false));
    // Ohne Dokumente bleibt die Liste ungefiltert, mit allem darin
    assert_eq!(type_counts([1_000, 995, 0, 0, 0, 0, 5], Some(1_000)), ([1_000, 995, 0, 0, 0, 1_000], false));
    // Zwei Arten über der Grenze: Wie sie sich aufteilen, ist offen
    assert_eq!(type_counts([10_000, 10_000, 10_000, 0, 0, 5, 0], Some(30_000)), ([30_000, 10_000, 10_000, 0, 0, 20_000], true));
    // Eine veraltete Zählung macht keine Zahl kleiner
    assert_eq!(type_counts([10_000, 10_000, 500, 0, 0, 0, 0], Some(9_000)), ([10_000, 10_000, 500, 0, 0, 9_500], false));
}

#[test]
fn ende_der_liste_und_zeitgrenzen() {
    assert!(cut_off(10_000, 10_000, false) && !cut_off(10_000, 9_980, false) && !cut_off(9_999, 9_999, false));
    assert!(cut_off(1_000, 1_000, false) && !cut_off(1_000, 980, false) && !cut_off(999, 999, true));
    // Zählt weiter, als er liefert
    assert!(cut_off(10_000, 1_000, true) && cut_off(2_350, 1_000, true) && !cut_off(10_000, 1_000, false) && !cut_off(10_000, 0, true));
    let hub = |t: u64| (t / 360 + 1) * 360; // so rundet der Suchserver
    let new_year = jan1(2020) as u64;
    assert_eq!((hub(hub_time(new_year, false)), hub(hub_time(new_year, true))), (new_year, new_year), "Neujahr sitzt genau");
    for t in [new_year + 1, new_year + 359, new_year + 361, 1_700_000_123] {
        assert!(hub(hub_time(t, false)) >= t && hub(hub_time(t, false)) - t <= 360, "davor: nie zu wenig");
        assert!(hub(hub_time(t, true)) <= t && t - hub(hub_time(t, true)) < 360, "ab: nie zu wenig");
    }
}
