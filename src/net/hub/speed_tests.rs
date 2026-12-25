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
    let mut c = Conn { s: st, buf: Vec::new(), id: 0 };
    let rs = c.call_many("m", &["[1]".to_string(), "[2]".to_string(), "[3]".to_string()]).unwrap();
    t.join().unwrap();
    assert_eq!(rs.len(), 3);
    assert_eq!(rs[0].as_ref().unwrap().as_str(), Some("r0"));
    assert!(rs[1].is_err());
    assert_eq!(rs[2].as_ref().unwrap().as_str(), Some("r2"));
}

#[test]
fn tx_zwischenspeicher_begrenzt() {
    txc_put("t-a", &[1, 2, 3]);
    assert_eq!(txc_get("t-a"), Some(vec![1, 2, 3]));
    assert_eq!(txc_get("t-fehlt"), None);
    txc_put("t-riesig", &vec![0u8; (1 << 20) + 1]);
    assert_eq!(txc_get("t-riesig"), None);
}
