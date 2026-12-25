//! Livestream-Anzeige für Kanäle: fragt bei Odysee, ob ein Kanal gerade live ist, und liefert die Stream-Adresse (HLS).
//! Das ist KEIN Teil des P2P-Netzes: Livestreams haben keine Blobs, sie laufen über Odysees eigene Server.
//! Der Abruf passiert nur, wenn die Oberfläche ihn für einen Kanal anfordert (Schalter „Live von Odysee", standardmäßig aus).
//! Abschalten mit LBRY_LIVE=off. Wie beim Kurs geht der Abruf über `curl`, optional über LBRY_HTTP_PROXY.
//! Die Antwort wird je Kanal 60 Sekunden zwischengespeichert. Nur Standardbibliothek, damit sich das Modul einzeln testen lässt.
//! Hinweis: Das Antwortformat von Odysee ist hier nicht verifiziert (aus der Erinnerung), deshalb wird tolerant gelesen
//! und jeder Fehler als normale Meldung zurückgegeben.

use std::sync::Mutex;
use std::time::{Duration, Instant};

const API: &str = "https://api.odysee.live/livestream/is_live?channel_claim_id=";
const TTL: Duration = Duration::from_secs(60);
const MAX_BYTES: u64 = 100_000;

static CACHE: Mutex<Vec<(String, Instant, String)>> = Mutex::new(Vec::new());

/// Text-Wert hinter `"key":` lesen (nur einfache Zeichenketten ohne Escapes).
fn str_after(s: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let i = s.find(&pat)? + pat.len();
    let rest = s[i..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].replace("\\/", "/"))
}

fn num_after(s: &str, key: &str) -> Option<u64> {
    let pat = format!("\"{key}\"");
    let i = s.find(&pat)? + pat.len();
    let rest = s[i..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

fn bool_after(s: &str, key: &str) -> Option<bool> {
    let pat = format!("\"{key}\"");
    let i = s.find(&pat)? + pat.len();
    let rest = s[i..].trim_start().strip_prefix(':')?.trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// Nur https-Adressen von Odysee-eigenen Hosts, ohne Leer- oder Sonderzeichen.
pub fn url_ok(u: &str) -> bool {
    url_ok_n(u, 400)
}

fn url_ok_n(u: &str, max: usize) -> bool {
    let Some(rest) = u.strip_prefix("https://") else { return false };
    if u.len() > max || u.chars().any(|c| c.is_whitespace() || c.is_control() || "\"'\\<>".contains(c)) {
        return false;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.split(':').next().unwrap_or("");
    ["odysee.live", "odysee.com", "odycdn.com", "lbry.tv"].iter().any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

/// Antwort von Odysee in unsere JSON-Antwort umwandeln.
pub fn parse(body: &str) -> String {
    if bool_after(body, "success") == Some(false) {
        return "{\"ok\":false,\"error\":\"Odysee meldet einen Fehler\"}".into();
    }
    if bool_after(body, "Live") != Some(true) {
        return "{\"ok\":true,\"live\":false}".into();
    }
    let url = str_after(body, "VideoURL").filter(|u| url_ok(u));
    let Some(url) = url else {
        return "{\"ok\":true,\"live\":false,\"note\":\"keine Stream-Adresse\"}".into();
    };
    let thumb = str_after(body, "ThumbnailURL").filter(|u| url_ok(u)).unwrap_or_default();
    let viewers = num_after(body, "ViewerCount").map(|v| v.to_string()).unwrap_or_else(|| "null".into());
    let claim = str_after(body, "ClaimID").filter(|c| c.len() == 40 && c.bytes().all(|b| b.is_ascii_hexdigit())).unwrap_or_default();
    format!("{{\"ok\":true,\"live\":true,\"url\":\"{url}\",\"thumb\":\"{thumb}\",\"viewers\":{viewers},\"claim\":\"{claim}\"}}")
}

fn fetch(url: &str) -> Result<String, String> {
    let mut r = crate::http::Request::get(url);
    r.headers.push(("Accept", "application/json".into()));
    r.max_body = MAX_BYTES;
    r.timeout = Duration::from_secs(8);
    let resp = crate::http::send(&r).map_err(|_| "Odysee nicht erreichbar".to_string())?;
    if !(200..300).contains(&resp.head.status) {
        return Err("Odysee nicht erreichbar".into());
    }
    String::from_utf8(resp.body).map_err(|_| "Antwort ist kein Text".to_string())
}

/// JSON für die Seite: `{"ok":true,"live":bool,…}` oder `{"ok":false,"error":…}`.
pub fn status(channel_id: &str) -> String {
    if std::env::var("LBRY_LIVE").map(|v| v.trim().eq_ignore_ascii_case("off")).unwrap_or(false) {
        return "{\"ok\":false,\"error\":\"Live-Anzeige ist abgeschaltet (LBRY_LIVE=off)\"}".into();
    }
    let id = channel_id.trim().to_ascii_lowercase();
    if id.len() != 40 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return "{\"ok\":false,\"error\":\"Kanal-ID muss 40 Hex-Zeichen haben\"}".into();
    }
    if let Ok(g) = CACHE.lock() {
        if let Some((_, t, j)) = g.iter().find(|(k, _, _)| *k == id) {
            if t.elapsed() < TTL {
                return j.clone();
            }
        }
    }
    let out = match fetch(&format!("{API}{id}")) {
        Ok(b) => parse(&b),
        Err(e) => format!("{{\"ok\":false,\"error\":\"{e}\"}}"),
    };
    if let Ok(mut g) = CACHE.lock() {
        g.retain(|(k, t, _)| *k != id && t.elapsed() < Duration::from_secs(600));
        if g.len() > 100 {
            g.clear();
        }
        g.push((id, Instant::now(), out.clone()));
    }
    out
}

fn pct(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{b:02X}"));
        }
    }
    o
}

/// Relative oder absolute Adresse aus einer Playlist gegen die Adresse der Playlist auflösen.
fn resolve(base: &str, r: &str) -> String {
    let r = r.trim();
    if r.starts_with("https://") {
        return r.to_string();
    }
    if let Some(x) = r.strip_prefix("//") {
        return format!("https://{x}");
    }
    let clean = base.split(['?', '#']).next().unwrap_or(base);
    let host_end = clean[8..].find('/').map(|i| i + 8).unwrap_or(clean.len());
    if r.starts_with('/') {
        return format!("{}{}", &clean[..host_end], r);
    }
    let dir = match clean.rfind('/') {
        Some(i) if i >= host_end => &clean[..=i],
        _ => &clean[..],
    };
    format!("{dir}{r}")
}

fn prox(base: &str, r: &str) -> String {
    format!("/api/livehls?u={}", pct(&resolve(base, r)))
}

/// Playlist so umschreiben, dass jede Teil-Adresse wieder über den Node läuft.
pub fn rewrite_playlist(base: &str, text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 256);
    for line in text.lines() {
        let l = line.trim_end();
        if l.is_empty() {
            out.push('\n');
        } else if let Some(_) = l.strip_prefix('#') {
            let mut rest = l;
            while let Some(i) = rest.find("URI=\"") {
                out.push_str(&rest[..i + 5]);
                let after = &rest[i + 5..];
                match after.find('"') {
                    Some(j) => {
                        out.push_str(&prox(base, &after[..j]));
                        rest = &after[j..];
                    }
                    None => {
                        rest = after;
                        break;
                    }
                }
            }
            out.push_str(rest);
            out.push('\n');
        } else {
            out.push_str(&prox(base, l));
            out.push('\n');
        }
    }
    out
}

/// Holt eine Stream-Datei von Odysee (mit Odysee als Referer) und gibt Typ und Inhalt zurück.
/// Nur https-Adressen von Odysee-Hosts. Playlists werden umgeschrieben.
pub fn hls(u: &str) -> Option<(&'static str, Vec<u8>)> {
    if std::env::var("LBRY_LIVE").map(|v| v.trim().eq_ignore_ascii_case("off")).unwrap_or(false) || !url_ok_n(u, 1500) {
        return None;
    }
    let path = u.split(['?', '#']).next().unwrap_or(u);
    let pl = path.ends_with(".m3u8");
    let limit: u64 = if pl { 1_000_000 } else { 40_000_000 };
    let mut r = crate::http::Request::get(u);
    r.headers.push(("Referer", "https://odysee.com/".into()));
    r.max_body = limit;
    r.timeout = Duration::from_secs(20);
    let resp = crate::http::send(&r).ok()?;
    if !(200..300).contains(&resp.head.status) {
        return None;
    }
    let buf = resp.body;
    if pl {
        let t = String::from_utf8(buf).ok()?;
        if !t.trim_start().starts_with("#EXTM3U") {
            return None;
        }
        return Some(("application/vnd.apple.mpegurl", rewrite_playlist(u, &t).into_bytes()));
    }
    let ct = if path.ends_with(".ts") {
        "video/mp2t"
    } else if path.ends_with(".m4s") || path.ends_with(".mp4") {
        "video/mp4"
    } else if path.ends_with(".aac") {
        "audio/aac"
    } else {
        "application/octet-stream"
    };
    Some((ct, buf))
}

/// hls.js (Player für HLS im Browser): einmalig von jsDelivr holen und im Arbeitsordner als `hls.min.js` ablegen.
/// Version ist fest gewählt; danach läuft alles ohne Internet-Abruf der Seite.
pub fn hls_js() -> Option<Vec<u8>> {
    const FILE: &str = "hls.min.js";
    const URL: &str = "https://cdn.jsdelivr.net/npm/hls.js@1.5.17/dist/hls.min.js";
    let ok = |b: &[u8]| b.len() > 100_000 && b.len() < 3_000_000 && b.windows(3).any(|w| w == b"Hls");
    if let Ok(b) = std::fs::read(FILE) {
        if ok(&b) {
            return Some(b);
        }
    }
    let mut r = crate::http::Request::get(URL);
    r.max_body = 3_000_000;
    r.timeout = Duration::from_secs(30);
    let resp = crate::http::send_follow(&r, 5, &mut |n: &str| if n.starts_with("https://") { Ok(None) } else { Err("Weiterleitung nicht erlaubt".to_string()) }).ok()?;
    if !(200..300).contains(&resp.head.status) || !ok(&resp.body) {
        return None;
    }
    let buf = resp.body;
    let _ = std::fs::write(FILE, &buf);
    Some(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_antwort() {
        let b = r#"{"success":true,"error":null,"data":{"ActiveClaim":{"ClaimID":"0123456789abcdef0123456789abcdef01234567","CreatedAt":"x"},"Live":true,"VideoURL":"https:\/\/cloud.odysee.live\/content\/abc\/master.m3u8","ThumbnailURL":"https://thumbnails.odycdn.com/x.jpg","ViewerCount":3200}}"#;
        let j = parse(b);
        assert!(j.contains("\"live\":true"), "{j}");
        assert!(j.contains("https://cloud.odysee.live/content/abc/master.m3u8"), "{j}");
        assert!(j.contains("\"viewers\":3200"), "{j}");
        assert!(j.contains("\"claim\":\"0123456789abcdef0123456789abcdef01234567\""), "{j}");
    }

    #[test]
    fn nicht_live_und_fehler() {
        assert_eq!(parse(r#"{"success":true,"data":{"Live":false}}"#), "{\"ok\":true,\"live\":false}");
        assert!(parse(r#"{"success":false,"error":"x"}"#).contains("\"ok\":false"));
        assert!(parse("kaputt").contains("\"live\":false"));
    }

    #[test]
    fn fremde_adresse_wird_verworfen() {
        let b = r#"{"success":true,"data":{"Live":true,"VideoURL":"https://evil.example/x.m3u8"}}"#;
        assert!(parse(b).contains("keine Stream-Adresse"));
        assert!(!url_ok("http://cloud.odysee.live/a.m3u8"));
        assert!(!url_ok("https://odysee.live.evil.com/a"));
        assert!(url_ok("https://cloud.odysee.live/a.m3u8"));
    }

    #[test]
    fn playlist_umschreiben() {
        let base = "https://cloud.odysee.live/content/abc/master.m3u8?x=1";
        let t = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1\nindex_720.m3u8\n#EXT-X-KEY:METHOD=AES-128,URI=\"key.bin\",IV=0x1\n#EXTINF:4.0,\nhttps://cloud.odysee.live/s/1.ts\n/abs/2.ts\n//cdn.odycdn.com/3.ts\n";
        let o = rewrite_playlist(base, t);
        assert!(o.contains("/api/livehls?u=https%3A%2F%2Fcloud.odysee.live%2Fcontent%2Fabc%2Findex_720.m3u8\n"), "{o}");
        assert!(o.contains("URI=\"/api/livehls?u=https%3A%2F%2Fcloud.odysee.live%2Fcontent%2Fabc%2Fkey.bin\",IV=0x1"), "{o}");
        assert!(o.contains("u=https%3A%2F%2Fcloud.odysee.live%2Fs%2F1.ts\n"), "{o}");
        assert!(o.contains("u=https%3A%2F%2Fcloud.odysee.live%2Fabs%2F2.ts\n"), "{o}");
        assert!(o.contains("u=https%3A%2F%2Fcdn.odycdn.com%2F3.ts\n"), "{o}");
        assert!(hls("https://evil.example/a.m3u8").is_none());
    }
}
