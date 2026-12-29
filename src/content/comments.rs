//! Kommentare und Likes über einen Kommentar-Server (Commentron, Standard comments.odysee.com).
//! Das ist kein Teil der Blockchain: Der Server speichert die Kommentare, prüft aber die Signatur deines Kanals.
//! Signiert wird wie im lbry-sdk (`channel_sign`): sha256(Zeitstempel || Kanal-Hash || Daten), kompakt r||s.
//! Beim Kommentieren sind die Daten der Kommentartext, bei Reaktionen der Kanalname.

use crate::claim::sha256;
use crate::hub::{jstr, parse_json, Json};

pub const TEXT_MAX: usize = 2000;
const PAGE_SIZE: u32 = 30;

pub fn server() -> String {
    crate::settings::get("comment_url").or_else(|| std::env::var("LBRY_COMMENT_URL").ok()).unwrap_or_else(|| "https://comments.odysee.com/api/v2".to_string())
}

pub fn sign_digest(ts: &str, channel_hash: &[u8; 20], data: &[u8]) -> [u8; 32] {
    let mut b = Vec::with_capacity(ts.len() + 20 + data.len());
    b.extend_from_slice(ts.as_bytes());
    b.extend_from_slice(channel_hash);
    b.extend_from_slice(data);
    sha256(&b)
}

fn is_hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|c| c.is_ascii_hexdigit())
}

fn request(method: &str, params: &str) -> String {
    format!("{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":{},\"params\":{}}}", jstr(method), params)
}

fn rpc(method: &str, params: &str) -> Result<Json, String> {
    let send = if method.ends_with(".List") { crate::web::ask_json } else { crate::web::post_json };
    parse_result(&send(&server(), &request(method, params))?)
}

/// Wertet eine JSON-RPC-Antwort aus: "result" oder die Fehlermeldung des Servers.
pub fn parse_result(text: &str) -> Result<Json, String> {
    let j = parse_json(text).map_err(|_| "Antwort des Kommentar-Servers nicht lesbar".to_string())?;
    if let Some(e) = j.get("error") {
        let msg = e.get("message").and_then(|m| m.as_str()).unwrap_or("unbekannter Fehler");
        return Err(format!("Kommentar-Server: {msg}"));
    }
    j.get("result").cloned().ok_or_else(|| "Kommentar-Server: keine Antwort".to_string())
}

fn s_of(j: &Json, k: &str) -> String {
    j.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

fn n_of(j: &Json, k: &str) -> u64 {
    j.get(k).and_then(|x| x.as_f64()).filter(|v| *v >= 0.0).map(|v| v as u64).unwrap_or(0)
}

/// Ein Kommentar, soweit ihn die Benachrichtigungen brauchen.
pub struct Fresh {
    pub id: String,
    pub text: String,
    pub channel_name: String,
    pub channel_id: String,
    pub time: u64,
    pub parent_id: String,
}

/// Die neuesten Kommentare unter einem Eintrag, ohne Likes (das spart die zweite Frage).
pub fn latest(claim_id: &str) -> Result<Vec<Fresh>, String> {
    if !is_hex(claim_id, 40) {
        return Err("Claim-ID ungültig".into());
    }
    let r = rpc("comment.List", &format!("{{\"claim_id\":{},\"page\":1,\"page_size\":20,\"include_replies\":true,\"visible\":false,\"hidden\":false,\"top_level\":false,\"sort_by\":0}}", jstr(claim_id)))?;
    let Some(Json::Arr(a)) = r.get("items") else { return Ok(Vec::new()) };
    Ok(a.iter()
        .map(|i| Fresh { id: s_of(i, "comment_id"), text: s_of(i, "comment"), channel_name: s_of(i, "channel_name"), channel_id: s_of(i, "channel_id").to_ascii_lowercase(), time: n_of(i, "timestamp"), parent_id: s_of(i, "parent_id") })
        .filter(|c| is_hex(&c.id, 64) && !c.text.is_empty())
        .collect())
}

/// Seite mit Kommentaren samt Zahl der Likes, als JSON für die Oberfläche.
pub fn list(claim_id: &str, page: u32) -> Result<String, String> {
    if !is_hex(claim_id, 40) {
        return Err("Claim-ID ungültig".into());
    }
    let page = page.clamp(1, 500);
    let r = rpc(
        "comment.List",
        &format!("{{\"claim_id\":{},\"page\":{page},\"page_size\":{PAGE_SIZE},\"include_replies\":true,\"visible\":false,\"hidden\":false,\"top_level\":false,\"sort_by\":0}}", jstr(claim_id)),
    )?;
    let items = match r.get("items") {
        Some(Json::Arr(a)) => a.clone(),
        _ => Vec::new(),
    };
    let ids: Vec<String> = items.iter().map(|i| s_of(i, "comment_id")).filter(|i| is_hex(i, 64)).collect();
    // Likes: Fehler hier sind nicht schlimm, dann gibt es eben keine Zahlen
    let react = if ids.is_empty() { None } else { rpc("reaction.List", &format!("{{\"comment_ids\":{}}}", jstr(&ids.join(",")))).ok() };
    let count = |id: &str, kind: &str| -> u64 {
        react.as_ref().and_then(|r| r.get("others_reactions")).and_then(|o| o.get(id)).map(|x| n_of(x, kind)).unwrap_or(0)
    };
    let out: Vec<String> = items
        .iter()
        .filter_map(|i| {
            let id = s_of(i, "comment_id");
            let text = s_of(i, "comment");
            if !is_hex(&id, 64) || text.is_empty() {
                return None;
            }
            Some(format!(
                "{{\"id\":{},\"text\":{},\"channel_name\":{},\"channel_id\":{},\"time\":{},\"parent_id\":{},\"likes\":{},\"dislikes\":{},\"replies\":{}}}",
                jstr(&id),
                jstr(&text.chars().take(TEXT_MAX).collect::<String>()),
                jstr(&s_of(i, "channel_name").chars().take(120).collect::<String>()),
                jstr(&s_of(i, "channel_id")),
                n_of(i, "timestamp"),
                jstr(&s_of(i, "parent_id")),
                count(&id, "like"),
                count(&id, "dislike"),
                n_of(i, "replies")
            ))
        })
        .collect();
    Ok(format!(
        "{{\"ok\":true,\"server\":{},\"page\":{},\"total_pages\":{},\"total_items\":{},\"items\":[{}]}}",
        jstr(&server()),
        n_of(&r, "page").max(1),
        n_of(&r, "total_pages"),
        n_of(&r, "total_items"),
        out.join(",")
    ))
}

pub struct Signed {
    pub channel_id: String,
    pub channel_name: String,
    pub signature: String,
    pub ts: String,
}

fn signed_fields(s: &Signed) -> String {
    format!("\"channel_id\":{},\"channel_name\":{},\"signature\":{},\"signing_ts\":{}", jstr(&s.channel_id), jstr(&s.channel_name), jstr(&s.signature), jstr(&s.ts))
}

pub fn clean_text(text: &str) -> Result<String, String> {
    let t = text.trim();
    if t.is_empty() {
        return Err("Kommentar ist leer".into());
    }
    if t.chars().count() > TEXT_MAX {
        return Err(format!("Kommentar zu lang (höchstens {TEXT_MAX} Zeichen)"));
    }
    if t.chars().any(|c| c.is_control() && c != '\n') {
        return Err("Kommentar enthält Steuerzeichen".into());
    }
    Ok(t.to_string())
}

/// Kommentar (oder Antwort) abschicken.
pub fn create(channel: &str, claim_id: &str, text: &str, parent_id: &str) -> Result<String, String> {
    if !is_hex(claim_id, 40) {
        return Err("Claim-ID ungültig".into());
    }
    if !parent_id.is_empty() && !is_hex(parent_id, 64) {
        return Err("Antwort-ID ungültig".into());
    }
    let text = clean_text(text)?;
    let s = crate::wallet_run::sign_data(channel, text.as_bytes())?;
    let parent = if parent_id.is_empty() { String::new() } else { format!(",\"parent_id\":{}", jstr(parent_id)) };
    let r = rpc("comment.Create", &format!("{{\"claim_id\":{},\"comment\":{}{},{}}}", jstr(claim_id), jstr(&text), parent, signed_fields(&s)))?;
    Ok(format!("{{\"ok\":true,\"comment_id\":{}}}", jstr(&s_of(&r, "comment_id"))))
}

/// action: like, dislike, unlike, undislike
pub fn react(channel: &str, comment_id: &str, action: &str) -> Result<String, String> {
    if !is_hex(comment_id, 64) {
        return Err("Kommentar-ID ungültig".into());
    }
    let extra = match action {
        "like" => "\"type\":\"like\",\"clear_types\":\"dislike\"",
        "dislike" => "\"type\":\"dislike\",\"clear_types\":\"like\"",
        "unlike" => "\"type\":\"like\",\"remove\":true",
        "undislike" => "\"type\":\"dislike\",\"remove\":true",
        _ => return Err("Unbekannte Aktion".into()),
    };
    let s = crate::wallet_run::sign_data(channel, channel_name_data(channel)?.as_bytes())?;
    rpc("reaction.React", &format!("{{\"comment_ids\":{},{},{}}}", jstr(comment_id), extra, signed_fields(&s)))?;
    Ok("{\"ok\":true}".to_string())
}

/// Kommentar auf einem eigenen Beitrag entfernen (Ersteller). Der Kommentar-Server löscht ihn dann für alle.
/// Signiert wird die Kommentar-ID. Der Server prüft, dass der Kommentar unter einem Inhalt dieses Kanals liegt.
pub fn remove(channel: &str, comment_id: &str) -> Result<String, String> {
    if !is_hex(comment_id, 64) {
        return Err("Kommentar-ID ungültig".into());
    }
    let s = crate::wallet_run::sign_data(channel, comment_id.as_bytes())?;
    rpc("comment.Abandon", &format!("{{\"comment_id\":{},{}}}", jstr(comment_id), mod_fields(&s)))?;
    Ok("{\"ok\":true}".to_string())
}

/// Anmeldung als Ersteller/Moderator: der Kanal tritt als Moderator und als Ersteller auf (Commentron `ModAuthorization`).
fn mod_fields(s: &Signed) -> String {
    format!(
        "\"mod_channel_id\":{id},\"mod_channel_name\":{n},\"creator_channel_id\":{id},\"creator_channel_name\":{n},{}",
        signed_fields(s),
        id = jstr(&s.channel_id),
        n = jstr(&s.channel_name)
    )
}

/// Bei Reaktionen wird der Kanalname (mit @) signiert.
pub fn channel_name_data(channel: &str) -> Result<String, String> {
    crate::channel::channel_name(channel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_wie_lbry_sdk() {
        // Gegenprobe: python3 hashlib.sha256(b"1760000000" + bytes([9])*20 + "hallo ü".encode()).hexdigest()
        let d = sign_digest("1760000000", &[9u8; 20], "hallo ü".as_bytes());
        assert_eq!(crate::claim::to_hex(&d), include_str!("comments_digest.txt").trim());
    }

    #[test]
    fn antworten_lesen() {
        assert!(parse_result("{\"error\":{\"code\":-1,\"message\":\"nope\"}}").unwrap_err().contains("nope"));
        assert!(parse_result("kein json").is_err());
        assert_eq!(parse_result("{\"result\":{\"a\":1}}").unwrap().get("a").and_then(|x| x.as_f64()), Some(1.0));
        assert!(clean_text("  ").is_err());
        assert!(clean_text(&"x".repeat(2001)).is_err());
        assert_eq!(clean_text(" hi\nda ").unwrap(), "hi\nda");
        assert!(react("@x", "zz", "like").is_err());
        assert!(remove("@x", "zz").is_err());
        let m = mod_fields(&Signed { channel_id: "a".repeat(40), channel_name: "@x".into(), signature: "s".into(), ts: "1".into() });
        assert!(m.contains("\"mod_channel_id\":\"aaaa") && m.contains("\"creator_channel_name\":\"@x\"") && m.contains("\"signing_ts\":\"1\""), "{m}");
    }
    #[test]
    fn liste_gegen_nachgebauten_server() {
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let id1 = "ab".repeat(32);
        let id2 = "cd".repeat(32);
        let (i1, i2) = (id1.clone(), id2.clone());
        let h = crate::thr::spawn(move || {
            let mut methods = Vec::new();
            for _ in 0..2 {
                let (mut s, _) = l.accept().unwrap();
                let mut got = Vec::new();
                let mut buf = [0u8; 8192];
                loop {
                    let n = s.read(&mut buf).unwrap();
                    got.extend_from_slice(&buf[..n]);
                    let t = String::from_utf8_lossy(&got).to_string();
                    if let (Some(p), Some(c)) = (t.find("\r\n\r\n"), t.find("content-length: ").or_else(|| t.find("Content-Length: "))) {
                        let len: usize = t[c + 16..].lines().next().unwrap().trim().parse().unwrap();
                        if t.len() >= p + 4 + len {
                            break;
                        }
                    }
                }
                let t = String::from_utf8_lossy(&got).to_string();
                let body = if t.contains("comment.List") {
                    methods.push("list");
                    format!("{{\"result\":{{\"page\":1,\"total_pages\":2,\"total_items\":3,\"items\":[{{\"comment_id\":\"{i1}\",\"comment\":\"Hallo <b>Welt</b>\",\"channel_name\":\"@a\",\"channel_id\":\"11\",\"timestamp\":1700000000,\"parent_id\":\"\",\"replies\":1}},{{\"comment_id\":\"{i2}\",\"comment\":\"Antwort\",\"channel_name\":\"@b\",\"timestamp\":1700000100,\"parent_id\":\"{i1}\"}},{{\"comment_id\":\"kaputt\",\"comment\":\"x\"}}]}}}}")
                } else {
                    methods.push("react");
                    format!("{{\"result\":{{\"others_reactions\":{{\"{i1}\":{{\"like\":5,\"dislike\":2}}}}}}}}")
                };
                let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
            }
            methods
        });
        std::env::set_var("LBRY_COMMENT_URL", format!("http://127.0.0.1:{port}/api/v2"));
        let out = list(&"ef".repeat(20), 1).unwrap();
        std::env::remove_var("LBRY_COMMENT_URL");
        assert_eq!(h.join().unwrap(), vec!["list", "react"]);
        let j = parse_json(&out).unwrap();
        let items = match j.get("items") { Some(Json::Arr(a)) => a.clone(), _ => panic!("{out}") };
        assert_eq!(items.len(), 2, "kaputte ID wird übersprungen");
        assert_eq!(items[0].get("likes").and_then(|x| x.as_f64()), Some(5.0));
        assert_eq!(items[0].get("dislikes").and_then(|x| x.as_f64()), Some(2.0));
        assert_eq!(items[1].get("parent_id").and_then(|x| x.as_str()), Some(id1.as_str()));
        assert_eq!(items[0].get("text").and_then(|x| x.as_str()), Some("Hallo <b>Welt</b>"));
        assert_eq!(j.get("total_pages").and_then(|x| x.as_f64()), Some(2.0));
        assert!(list("zz", 1).is_err());
    }
}
