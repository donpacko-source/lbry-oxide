//! Releases öffentlicher GitHub-Projekte lesen, damit sich alle Dateien auf einmal veröffentlichen lassen.
//! Hier wird nur gelesen. Laden, Vorbereiten und Veröffentlichen macht die Warteschlange in `ytsync.rs`.

use crate::hub::Json;
use crate::stats::json_str as q;
use std::time::Duration;

fn part_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= 100 && !s.starts_with('.') && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

/// "owner/name" aus einer Eingabe oder einer eingefügten GitHub-Adresse.
pub fn repo_of(s: &str) -> Option<(String, String)> {
    let s = s.trim().trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.").trim_start_matches("github.com/");
    let mut p = s.split(['/', '?', '#']);
    let (o, r) = (p.next()?.trim(), p.next()?.trim().trim_end_matches(".git"));
    (part_ok(o) && part_ok(r)).then(|| (o.to_string(), r.to_string()))
}

/// Nur für Tests: anderer Server auf demselben Gerät.
pub fn test_base() -> Option<String> {
    std::env::var("LBRY_GITHUB_TEST").ok().filter(|b| b.starts_with("http://127.0.0.1:"))
}

/// Darf der Node diese Datei laden? Nur Release-Dateien von GitHub.
pub fn url_ok(u: &str) -> bool {
    if test_base().map(|b| u.starts_with(&(b + "/"))).unwrap_or(false) {
        return true;
    }
    let Some(r) = u.strip_prefix("https://github.com/") else { return false };
    let p: Vec<&str> = r.split('/').collect();
    u.len() < 600 && u.bytes().all(|b| b > 0x20 && b < 0x7f && b != b'"' && b != b'\\') && p.len() >= 6 && part_ok(p[0]) && part_ok(p[1]) && p[2] == "releases" && p[3] == "download" && !p.contains(&"..")
}

fn get(path: &str) -> Result<Json, String> {
    let base = test_base();
    let url = format!("{}{path}", base.as_deref().unwrap_or("https://api.github.com"));
    let mut r = crate::http::Request::get(&url);
    r.timeout = Duration::from_secs(30);
    r.max_body = 6 * 1024 * 1024;
    r.allow_http = base.is_some();
    r.headers.push(("User-Agent", "lbry-node".into()));
    r.headers.push(("Accept", "application/vnd.github+json".into()));
    let a = crate::http::send(&r).map_err(|e| format!("GitHub antwortet nicht: {e}"))?;
    match a.head.status {
        200 => {}
        404 => return Err("Projekt nicht gefunden. Es muss öffentlich sein.".into()),
        301 | 302 | 307 | 308 => return Err("Das Projekt ist umgezogen. Gib die neue Adresse ein.".into()),
        403 | 429 => return Err("GitHub erlaubt gerade keine weiteren Abfragen. Versuche es in einer Stunde noch einmal.".into()),
        s => return Err(format!("GitHub antwortet mit {s}")),
    }
    crate::hub::parse_json(&String::from_utf8_lossy(&a.body)).map_err(|_| "Antwort von GitHub nicht lesbar".to_string())
}

pub fn github(repo: &str) -> Result<String, String> {
    let (o, r) = repo_of(repo).ok_or("Gib das Projekt als name/projekt ein, zum Beispiel lbryio/lbcd")?;
    let info = get(&format!("/repos/{o}/{r}"))?;
    let rel = get(&format!("/repos/{o}/{r}/releases?per_page=15"))?;
    Ok(shape(&o, &r, &info, &rel))
}

/// Name des neuesten fertigen Releases mit Dateien. Leer: Es gibt keins.
pub fn latest(repo: &str) -> Result<String, String> {
    let (o, r) = repo_of(repo).ok_or("Projekt ungültig")?;
    let j = get(&format!("/repos/{o}/{r}/releases?per_page=10"))?;
    let yes = |x: &Json, k: &str| matches!(x.get(k), Some(Json::Bool(true)));
    let Json::Arr(a) = j else { return Ok(String::new()) };
    let t = a.iter().find(|x| !yes(x, "draft") && !yes(x, "prerelease") && matches!(x.get("assets"), Some(Json::Arr(f)) if !f.is_empty()));
    Ok(t.and_then(|x| x.get("tag_name")).and_then(|x| x.as_str()).unwrap_or("").to_string())
}

/// Datei im GitHub-Projekt, in der der Entwickler seinen Kanal nennt.
const PROOF: &str = "lbry-channel.txt";

fn names_channel(text: &str, cid: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w.eq_ignore_ascii_case(cid))
}

/// Nennt das GitHub-Projekt diesen Kanal? Wer die Datei dort ablegen kann, dem gehört das Projekt.
pub fn source(repo: &str, cid: &str) -> Result<String, String> {
    let (o, r) = repo_of(repo).ok_or("Die Quelle ist kein GitHub-Projekt")?;
    if !crate::subs::is_hex40(cid) {
        return Err("Kanal ungültig".into());
    }
    let ok = match get(&format!("/repos/{o}/{r}/contents/{PROOF}")) {
        Ok(j) => {
            let c = j.get("content").and_then(|x| x.as_str()).unwrap_or("").replace(['\n', '\r'], "");
            names_channel(&String::from_utf8_lossy(&crate::claim::base64_decode(&c)?), cid)
        }
        Err(e) if e.starts_with("Projekt nicht gefunden") => false,
        Err(e) => return Err(e),
    };
    Ok(format!("{{\"ok\":true,\"confirmed\":{ok},\"file\":{}}}", q(PROOF)))
}

/// Die README der Hauptseite eines Projekts.
pub fn readme(repo: &str) -> Result<String, String> {
    let (o, r) = repo_of(repo).ok_or("Gib das Projekt als name/projekt ein, zum Beispiel lbryio/lbcd")?;
    let j = get(&format!("/repos/{o}/{r}/readme")).map_err(|e| if e.starts_with("Projekt nicht gefunden") { "Dieses Projekt hat keine README oder ist nicht öffentlich".to_string() } else { e })?;
    let s = |k: &str| j.get(k).and_then(|x| x.as_str()).unwrap_or("");
    if s("encoding") != "base64" || s("content").is_empty() {
        return Err("Die README ist zu groß für diesen Weg. Lade die Datei selbst herunter und wähle sie aus.".into());
    }
    let b = crate::claim::base64_decode(&s("content").replace(['\n', '\r'], ""))?;
    let t = String::from_utf8(b).map_err(|_| "Das ist keine Textdatei (UTF-8)".to_string())?;
    Ok(format!("{{\"ok\":true,\"repo\":{},\"text\":{}}}", q(&format!("{o}/{r}")), q(t.trim_start_matches('\u{feff}'))))
}

/// Antwort von GitHub auf das Nötige kürzen.
fn shape(o: &str, r: &str, info: &Json, rel: &Json) -> String {
    let s = |j: &Json, k: &str| j.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let yes = |j: &Json, k: &str| matches!(j.get(k), Some(Json::Bool(true)));
    let lic = info.get("license").map(|l| s(l, "spdx_id")).filter(|l| l != "NOASSERTION").unwrap_or_default();
    let none = Vec::new();
    let list = |j: &Json| -> Vec<Json> { if let Json::Arr(a) = j { a.clone() } else { Vec::new() } };
    let rows: Vec<String> = list(rel)
        .iter()
        .filter(|x| !yes(x, "draft"))
        .map(|x| {
            let files: Vec<String> = x
                .get("assets")
                .map(&list)
                .unwrap_or(none.clone())
                .iter()
                .filter(|a| url_ok(&s(a, "browser_download_url")))
                .map(|a| {
                    let sha = s(a, "digest").strip_prefix("sha256:").unwrap_or("").to_string();
                    format!("{{\"name\":{},\"size\":{},\"url\":{},\"sha\":{}}}", q(&s(a, "name")), a.get("size").and_then(|v| v.as_f64()).unwrap_or(0.0) as u64, q(&s(a, "browser_download_url")), q(&sha))
                })
                .collect();
            let body: String = s(x, "body").replace('\r', "").chars().filter(|c| !c.is_control() || *c == '\n').take(6000).collect();
            format!("{{\"tag\":{},\"name\":{},\"pre\":{},\"at\":{},\"body\":{},\"files\":[{}]}}", q(&s(x, "tag_name")), q(&s(x, "name")), yes(x, "prerelease"), q(&s(x, "published_at")), q(&body), files.join(","))
        })
        .collect();
    format!("{{\"ok\":true,\"repo\":{},\"name\":{},\"about\":{},\"license\":{},\"releases\":[{}]}}", q(&format!("{o}/{r}")), q(&s(info, "name")), q(&s(info, "description")), q(&lic), rows.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eingaben_und_adressen() {
        let w = |s: &str| repo_of(s).map(|(a, b)| format!("{a}/{b}"));
        for s in ["lbryio/lbcd", " https://github.com/lbryio/lbcd ", "github.com/lbryio/lbcd/releases/tag/v1", "https://github.com/lbryio/lbcd.git", "http://www.github.com/lbryio/lbcd?x=1"] {
            assert_eq!(w(s).as_deref(), Some("lbryio/lbcd"), "{s}");
        }
        for s in ["", "lbcd", "a/", "../x", "a/b c", "https://gitlab.com/a/b\"", "a/..", "ä/b"] {
            assert!(w(s).is_none() || s.starts_with("https://gitlab"), "{s}");
        }
        assert!(url_ok("https://github.com/lbryio/lbcd/releases/download/v0.22.119/lbcd.tar.gz"));
        for u in ["http://github.com/a/b/releases/download/v/x", "https://github.com.evil.de/a/b/releases/download/v/x", "https://github.com/a/b/raw/main/x/y", "https://github.com/a/b/releases/download/../x", "https://github.com/a/b/releases/download/v/x y", "http://127.0.0.1:1/x"] {
            assert!(!url_ok(u), "{u}");
        }
    }

    #[test]
    fn kanal_im_projekt() {
        let c = "ab".repeat(20);
        assert!(names_channel(&format!("# Kanal\n@ich#{}\n", c.to_uppercase()), &c) && names_channel(&c, &c));
        assert!(!names_channel(&format!("{c}0"), &c) && !names_channel("", &c) && !names_channel(&c[..39], &c));
        assert!(source("a/b", "xy").is_err());
    }

    #[test]
    fn antwort_kuerzen() {
        let info = crate::hub::parse_json(r#"{"name":"tool","description":null,"license":{"spdx_id":"MIT"}}"#).unwrap();
        let rel = crate::hub::parse_json(&format!(r#"[{{"tag_name":"v1.2","name":"Eins","draft":false,"prerelease":true,"published_at":"2026-01-02T00:00:00Z","body":"- neu\r\n- schnell","assets":[{{"name":"t.zip","size":5,"browser_download_url":"https://github.com/a/tool/releases/download/v1.2/t.zip","digest":"sha256:{0}"}},{{"name":"bad","size":5,"browser_download_url":"https://evil.example/x"}}]}},{{"tag_name":"v2","draft":true,"assets":[]}}]"#, "ab".repeat(32))).unwrap();
        let t = shape("a", "tool", &info, &rel);
        let j = crate::hub::parse_json(&t).unwrap();
        assert_eq!(j.get("license").and_then(|x| x.as_str()), Some("MIT"));
        assert!(t.contains("\"sha\":\"abab") && t.contains("- neu\\n- schnell") && !t.contains("evil") && !t.contains("\"v2\""), "{t}");
    }
}
