//! Anonym-Modus (Tor): alle ausgehenden Verbindungen laufen über einen SOCKS5-Proxy (Tor), sonst gar nicht.
//!
//! Der Modus wird einmal beim Start festgelegt (Einstellung `anon_mode` oder `LBRY_ANON=1`), damit der Node nie
//! halb im einen und halb im anderen Zustand läuft. Eine Änderung wirkt nach einem Neustart.
//!
//! Was dieser Modus tut:
//! - TCP-Verbindungen (Hubs/Wallet-Server, Blob-Peers, Reflektoren) gehen über SOCKS5, Namen löst der Proxy auf (kein DNS-Leck).
//! - Webabrufe nutzen `socks5h://` über denselben Proxy.
//! - Aus sind: DHT, Portmapping (UPnP), iroh (Feed, Brücke, Markt), KDF/Handel, Listener für eingehende Verbindungen,
//!   Reflektor-Server, Seeding. Der Zuschauer-Modus ist damit immer an.
//! - Ist der Proxy nicht erreichbar, schlägt die Verbindung fehl. Es gibt keinen Rückfall auf eine direkte Verbindung.
//!
//! Was er nicht tut: er macht nichts anonym, was auf der Blockchain steht, er schützt nicht vor dem Betreiber des Tor-Ausgangs
//! (unverschlüsselter Verkehr) und nicht vor Spuren auf diesem Gerät. Tor selbst bringt der Node nicht mit.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

pub const DEFAULT_SOCKS: &str = "127.0.0.1:9050";

/// Ist der Anonym-Modus in diesem Prozess an? Wird beim ersten Aufruf festgelegt und ändert sich danach nicht mehr.
pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("LBRY_ANON").map(|v| v.trim() == "1").unwrap_or(false) || crate::settings::get("anon_mode").map(|v| v == "1").unwrap_or(false)
    })
}

/// Adresse des SOCKS5-Proxys (`host:port`).
pub fn socks_addr() -> String {
    if let Ok(v) = std::env::var("LBRY_ANON_SOCKS") {
        if valid_hostport(v.trim()) {
            return v.trim().to_string();
        }
    }
    crate::settings::get("anon_socks").filter(|v| valid_hostport(v)).unwrap_or_else(|| DEFAULT_SOCKS.to_string())
}

pub fn valid_hostport(s: &str) -> bool {
    match s.rsplit_once(':') {
        Some((h, p)) => !h.is_empty() && h.len() <= 100 && h.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') && p.parse::<u16>().map(|n| n > 0).unwrap_or(false),
        None => false,
    }
}

/// Meldung für abgeschaltete Funktionen.
pub fn off_msg(what: &str) -> String {
    format!("{what} ist im Anonym-Modus aus")
}

/// `Err`, wenn der Anonym-Modus an ist. Für Funktionen, die direkt ins Netz gehen würden.
pub fn guard(what: &str) -> Result<(), String> {
    if on() {
        Err(off_msg(what))
    } else {
        Ok(())
    }
}

fn io(e: std::io::Error) -> String {
    e.to_string()
}

/// SOCKS5-Verbindung (RFC 1928, ohne Anmeldung) zu `host:port`. Der Name geht unaufgelöst an den Proxy.
pub fn connect_via(proxy: &str, host: &str, port: u16, timeout: Duration) -> Result<TcpStream, String> {
    use std::net::ToSocketAddrs;
    if host.is_empty() || host.len() > 255 {
        return Err("Anonym-Modus: Zieladresse ungültig".into());
    }
    let pa = proxy.to_socket_addrs().map_err(|e| format!("Anonym-Modus: Proxy {proxy} nicht auflösbar: {e}"))?.next().ok_or("Anonym-Modus: Proxy ohne Adresse")?;
    let t0 = Instant::now();
    let mut s = TcpStream::connect_timeout(&pa, timeout.min(Duration::from_secs(10))).map_err(|e| format!("Anonym-Modus: Proxy {proxy} nicht erreichbar ({e}). Es wird nicht direkt verbunden."))?;
    let left = |t0: Instant| timeout.checked_sub(t0.elapsed()).filter(|d| !d.is_zero()).unwrap_or(Duration::from_secs(1));
    let _ = s.set_read_timeout(Some(left(t0)));
    let _ = s.set_write_timeout(Some(left(t0)));
    s.write_all(&[5, 1, 0]).map_err(io)?;
    let mut r = [0u8; 2];
    s.read_exact(&mut r).map_err(io)?;
    if r != [5, 0] {
        return Err("Anonym-Modus: Proxy verlangt Anmeldung oder spricht kein SOCKS5".into());
    }
    let mut req = vec![5u8, 1, 0];
    match host.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(a)) => {
            req.push(1);
            req.extend_from_slice(&a.octets());
        }
        Ok(std::net::IpAddr::V6(a)) => {
            req.push(4);
            req.extend_from_slice(&a.octets());
        }
        Err(_) => {
            req.push(3);
            req.push(host.len() as u8);
            req.extend_from_slice(host.as_bytes());
        }
    }
    req.extend_from_slice(&port.to_be_bytes());
    s.write_all(&req).map_err(io)?;
    let mut h = [0u8; 4];
    s.read_exact(&mut h).map_err(io)?;
    if h[0] != 5 {
        return Err("Anonym-Modus: ungültige Antwort des Proxys".into());
    }
    if h[1] != 0 {
        let why = match h[1] {
            1 => "allgemeiner Fehler",
            2 => "vom Proxy nicht erlaubt",
            3 => "Netz nicht erreichbar",
            4 => "Ziel nicht erreichbar",
            5 => "Verbindung abgelehnt",
            6 => "Zeitüberschreitung",
            7 => "Befehl nicht unterstützt",
            8 => "Adresstyp nicht unterstützt",
            _ => "unbekannter Fehler",
        };
        return Err(format!("{host}:{port}: {why} (über Proxy)"));
    }
    let skip = match h[3] {
        1 => 4 + 2,
        4 => 16 + 2,
        3 => {
            let mut l = [0u8; 1];
            s.read_exact(&mut l).map_err(io)?;
            l[0] as usize + 2
        }
        _ => return Err("Anonym-Modus: ungültige Antwort des Proxys".into()),
    };
    let mut rest = vec![0u8; skip];
    s.read_exact(&mut rest).map_err(io)?;
    Ok(s)
}

/// Verbindung über den eingestellten Proxy.
pub fn connect(host: &str, port: u16, timeout: Duration) -> Result<TcpStream, String> {
    connect_via(&socks_addr(), host, port, timeout)
}

/// Wie `connect` mit "host:port" (auch "[v6]:port").
pub fn connect_str(addr: &str, timeout: Duration) -> Result<TcpStream, String> {
    let (h, p) = addr.rsplit_once(':').ok_or("Adresse ohne Port")?;
    let port: u16 = p.parse().map_err(|_| "Port ungültig".to_string())?;
    connect(h.trim_start_matches('[').trim_end_matches(']'), port, timeout)
}

static CHECK: Mutex<Option<(Instant, bool, String)>> = Mutex::new(None);

/// Ist der Proxy erreichbar und spricht er SOCKS5? Ergebnis 10 Sekunden zwischengespeichert.
pub fn proxy_check() -> (bool, String) {
    {
        let c = CHECK.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((t, ok, m)) = c.as_ref() {
            if t.elapsed() < Duration::from_secs(10) {
                return (*ok, m.clone());
            }
        }
    }
    let p = socks_addr();
    use std::net::ToSocketAddrs;
    let r: Result<(), String> = (|| {
        let pa = p.to_socket_addrs().map_err(|e| e.to_string())?.next().ok_or("keine Adresse")?;
        let mut s = TcpStream::connect_timeout(&pa, Duration::from_secs(2)).map_err(|e| e.to_string())?;
        let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
        s.write_all(&[5, 1, 0]).map_err(io)?;
        let mut b = [0u8; 2];
        s.read_exact(&mut b).map_err(io)?;
        if b == [5, 0] { Ok(()) } else { Err("kein SOCKS5 ohne Anmeldung".into()) }
    })();
    let (ok, m) = match r {
        Ok(()) => (true, String::new()),
        Err(e) => (false, e),
    };
    *CHECK.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), ok, m.clone()));
    (ok, m)
}

/// Zustand für die Oberfläche.
pub fn status_json() -> String {
    let want = crate::settings::get("anon_mode").map(|v| v == "1").unwrap_or(false);
    let (ok, m) = if on() { proxy_check() } else { (false, String::new()) };
    format!(
        "{{\"ok\":true,\"on\":{},\"want\":{want},\"socks\":{},\"proxy_ok\":{ok},\"proxy_err\":{},\"restart\":{}}}",
        on(),
        crate::stats::json_str(&socks_addr()),
        crate::stats::json_str(&m),
        on() != want && std::env::var("LBRY_ANON").is_err()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// Kleiner Test-Proxy: merkt sich die gewünschte Zieladresse, antwortet mit Erfolg und gibt dann die Bytes zurück (Echo).
    fn fake_proxy(ok: bool) -> (String, std::sync::mpsc::Receiver<(u8, String, u16)>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap().to_string();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut g = [0u8; 3];
            s.read_exact(&mut g).unwrap();
            s.write_all(&[5, 0]).unwrap();
            let mut h = [0u8; 4];
            s.read_exact(&mut h).unwrap();
            let host = match h[3] {
                1 => {
                    let mut a = [0u8; 4];
                    s.read_exact(&mut a).unwrap();
                    std::net::Ipv4Addr::from(a).to_string()
                }
                3 => {
                    let mut n = [0u8; 1];
                    s.read_exact(&mut n).unwrap();
                    let mut v = vec![0u8; n[0] as usize];
                    s.read_exact(&mut v).unwrap();
                    String::from_utf8(v).unwrap()
                }
                _ => String::new(),
            };
            let mut p = [0u8; 2];
            s.read_exact(&mut p).unwrap();
            tx.send((h[3], host, u16::from_be_bytes(p))).unwrap();
            if ok {
                s.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).unwrap();
                let mut b = [0u8; 4];
                if s.read_exact(&mut b).is_ok() {
                    let _ = s.write_all(&b);
                }
            } else {
                s.write_all(&[5, 5, 0, 1, 0, 0, 0, 0, 0, 0]).unwrap();
            }
        });
        (addr, rx)
    }

    #[test]
    fn name_geht_unaufgeloest_an_den_proxy() {
        let (p, rx) = fake_proxy(true);
        let mut s = connect_via(&p, "a-hub1.odysee.com", 50001, Duration::from_secs(3)).unwrap();
        let (typ, host, port) = rx.recv().unwrap();
        assert_eq!((typ, host.as_str(), port), (3, "a-hub1.odysee.com", 50001));
        s.write_all(b"ping").unwrap();
        let mut b = [0u8; 4];
        s.read_exact(&mut b).unwrap();
        assert_eq!(&b, b"ping");
    }

    #[test]
    fn ip_wird_als_ip_gesendet_und_fehler_kommen_an() {
        let (p, rx) = fake_proxy(false);
        let e = connect_via(&p, "203.0.113.7", 5567, Duration::from_secs(3)).unwrap_err();
        assert!(e.contains("abgelehnt"), "{e}");
        assert_eq!(rx.recv().unwrap(), (1, "203.0.113.7".to_string(), 5567));
    }

    #[test]
    fn ohne_proxy_gibt_es_keine_direkte_verbindung() {
        // Port, auf dem niemand lauscht: der Aufruf muss scheitern und nie das Ziel selbst ansprechen.
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let dead = l.local_addr().unwrap().to_string();
        drop(l);
        let e = connect_via(&dead, "127.0.0.1", 9, Duration::from_secs(2)).unwrap_err();
        assert!(e.contains("nicht direkt"), "{e}");
    }

    #[test]
    fn adressen_werden_geprueft() {
        assert!(valid_hostport("127.0.0.1:9050"));
        assert!(valid_hostport("tor.local:9150"));
        assert!(!valid_hostport("127.0.0.1"));
        assert!(!valid_hostport("a b:1"));
        assert!(!valid_hostport("x:0"));
        assert!(!valid_hostport(":9050"));
    }
}
