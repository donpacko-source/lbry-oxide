//! HTTPS für den Node über den eingebauten Client (`http.rs`), die Adresse wird vorher geprüft. Optional über
//! Proxy/Tor (LBRY_HTTP_PROXY, z. B. `socks5h://127.0.0.1:9050`), dann sieht der Zielserver nur den Proxy; dafür wird
//! dann das Programm `curl` gebraucht.

use std::time::Duration;

const MAX_BODY: usize = 2_000_000;

fn check_url(url: &str) -> Result<(), String> {
    let ok_scheme = url.starts_with("https://") || url.starts_with("http://127.0.0.1");
    if !ok_scheme || url.len() > 400 || url.chars().any(|c| c.is_whitespace() || c.is_control() || "\"'\\<>`".contains(c)) {
        return Err("Adresse ungültig (nur https)".into());
    }
    Ok(())
}

/// Sendet `body` als JSON per POST und gibt die Antwort zurück.
pub fn post_json(url: &str, body: &str) -> Result<String, String> {
    post(url, body, false)
}

/// Wie `post_json`, für Anfragen, die nur etwas lesen: Die Verbindung bleibt für die nächste offen.
pub fn ask_json(url: &str, body: &str) -> Result<String, String> {
    post(url, body, true)
}

fn post(url: &str, body: &str, keep: bool) -> Result<String, String> {
    check_url(url)?;
    if body.len() > 64 * 1024 {
        return Err("Anfrage zu groß".into());
    }
    let mut r = crate::http::Request::get(url);
    r.method = "POST";
    r.body = body.as_bytes().to_vec();
    r.headers.push(("User-Agent", "blobex/0.2".into()));
    r.headers.push(("Content-Type", "application/json".into()));
    r.headers.push(("Accept", "application/json".into()));
    r.max_body = MAX_BODY as u64;
    r.timeout = Duration::from_secs(20);
    r.allow_http = url.starts_with("http://");
    r.keep = keep;
    // Fehlerstatus liefert oft einen JSON-Fehler im Inhalt: den geben wir weiter
    let resp = crate::http::send(&r).map_err(|e| if e == "Antwort zu groß" { e } else { format!("Server nicht erreichbar: {e}") })?;
    String::from_utf8(resp.body).map_err(|_| "Antwort ist kein Text".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn adressen_und_lokaler_server() {
        assert!(check_url("https://comments.odysee.com/api/v2").is_ok());
        assert!(check_url("http://example.com/").is_err());
        assert!(check_url("http://127.0.0.1:1/x").is_ok());
        assert!(check_url("https://a b").is_err());
        assert!(check_url("file:///etc/passwd").is_err());
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let h = crate::thr::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut buf = [0u8; 4096];
            let mut got = Vec::new();
            loop {
                let n = s.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
                let t = String::from_utf8_lossy(&got).to_string();
                if let Some(p) = t.find("\r\n\r\n") {
                    if t.len() >= p + 4 + 11 {
                        break;
                    }
                }
            }
            let body = "{\"result\":1}";
            let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
            String::from_utf8_lossy(&got).to_string()
        });
        let r = post_json(&format!("http://127.0.0.1:{port}/api"), "{\"a\":\"äb\"}").unwrap();
        assert_eq!(r, "{\"result\":1}");
        let req = h.join().unwrap();
        assert!(req.starts_with("POST /api HTTP/1.1") && req.contains("{\"a\":\"äb\"}"), "{req}");
        // nicht erreichbar
        assert!(post_json("http://127.0.0.1:1/api", "{}").is_err());
    }
}
