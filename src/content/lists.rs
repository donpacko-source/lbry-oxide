//! Listen des Besitzers: Reposts, „Später ansehen“ und eigene Playlists. Rein lokal, gespeichert in
//! lists.tsv im Arbeitsordner (eine Zeile je Eintrag, Kopfzeilen mit claim "-"). Nur Standardbibliothek.
//! Der Gast-Zugang hat keinen Zugriff.

use std::io::Write;
use std::sync::Mutex;

const FILE: &str = "lists.tsv";
const MAX_LISTS: usize = 60;
const MAX_ITEMS: usize = 5000;
static LOCK: Mutex<()> = Mutex::new(());

/// Zeile: list_id, list_title, claim_id ("-" = Kopfzeile), zeit, name, titel, kanal, vorschaubild
type Row = [String; 8];

fn clean(s: &str, max: usize) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).take(max).collect::<String>().trim().to_string()
}

fn is_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 24 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn is_hex40(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn jstr(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => o.push(' '),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn read_at(path: &str) -> Vec<Row> {
    let t = std::fs::read_to_string(path).unwrap_or_default();
    let mut rows: Vec<Row> = t
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() < 8 || !is_id(f[0]) {
                return None;
            }
            Some([f[0].into(), f[1].into(), f[2].into(), f[3].into(), f[4].into(), f[5].into(), f[6].into(), f[7].into()])
        })
        .collect();
    for (id, title) in [("later", "Später ansehen")] {
        if !rows.iter().any(|r| r[0] == id && r[2] == "-") {
            rows.push([id.into(), title.into(), "-".into(), "0".into(), String::new(), String::new(), String::new(), String::new()]);
        }
    }
    rows
}

fn write_at(path: &str, rows: &[Row]) -> Result<(), String> {
    let tmp = format!("{path}.tmp");
    let mut f = std::fs::File::create(&tmp).map_err(|e| format!("Listen nicht speicherbar: {e}"))?;
    for r in rows {
        writeln!(f, "{}", r.join("\t")).map_err(|e| format!("Listen nicht speicherbar: {e}"))?;
    }
    drop(f);
    std::fs::rename(&tmp, path).map_err(|e| format!("Listen nicht speicherbar: {e}"))
}

fn json_of(rows: &[Row]) -> String {
    let mut out = String::from("{\"ok\":true,\"lists\":[");
    let heads: Vec<&Row> = rows.iter().filter(|r| r[2] == "-").collect();
    for (i, h) in heads.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!("{{\"id\":{},\"title\":{},\"items\":[", jstr(&h[0]), jstr(&h[1])));
        let mut first = true;
        for r in rows.iter().filter(|r| r[0] == h[0] && r[2] != "-") {
            if !first {
                out.push(',');
            }
            first = false;
            out.push_str(&format!(
                "{{\"claim_id\":{},\"t\":{},\"name\":{},\"title\":{},\"author\":{},\"thumb\":{}}}",
                jstr(&r[2]),
                r[3].parse::<u64>().unwrap_or(0),
                jstr(&r[4]),
                jstr(&r[5]),
                jstr(&r[6]),
                jstr(&r[7])
            ));
        }
        out.push_str("]}");
    }
    out.push_str("]}");
    out
}

pub fn list_json() -> String {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    json_of(&read_at(FILE))
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn new_list_at(path: &str, id: &str, title: &str) -> Result<String, String> {
    let mut rows = read_at(path);
    let title = clean(title, 80);
    if !is_id(id) || title.is_empty() {
        return Err("Ungültiger Listenname".into());
    }
    if rows.iter().any(|r| r[0] == id && r[2] == "-") {
        return Err("Liste gibt es schon".into());
    }
    if rows.iter().filter(|r| r[2] == "-").count() >= MAX_LISTS {
        return Err("Zu viele Listen".into());
    }
    rows.push([id.into(), title.replace('\t', " "), "-".into(), "0".into(), String::new(), String::new(), String::new(), String::new()]);
    write_at(path, &rows)?;
    Ok(json_of(&rows))
}

pub fn rename_at(path: &str, id: &str, title: &str) -> Result<String, String> {
    let mut rows = read_at(path);
    let title = clean(title, 80);
    if title.is_empty() {
        return Err("Name fehlt".into());
    }
    for r in rows.iter_mut().filter(|r| r[0] == id && r[2] == "-") {
        r[1] = title.clone();
    }
    for r in rows.iter_mut().filter(|r| r[0] == id) {
        r[1] = title.clone();
    }
    write_at(path, &rows)?;
    Ok(json_of(&rows))
}

pub fn drop_at(path: &str, id: &str) -> Result<String, String> {
    if id == "later" {
        return Err("Diese Liste ist fest".into());
    }
    let mut rows = read_at(path);
    rows.retain(|r| r[0] != id);
    write_at(path, &rows)?;
    Ok(json_of(&rows))
}

pub fn add_at(path: &str, ts: u64, id: &str, claim: &str, name: &str, title: &str, author: &str, thumb: &str) -> Result<String, String> {
    let claim = claim.to_ascii_lowercase();
    if !is_hex40(&claim) {
        return Err("Claim-ID muss 40 Hex-Zeichen haben".into());
    }
    let mut rows = read_at(path);
    let Some(head) = rows.iter().find(|r| r[0] == id && r[2] == "-").cloned() else {
        return Err("Liste gibt es nicht".into());
    };
    if rows.iter().any(|r| r[0] == id && r[2] == claim) {
        return Ok(json_of(&rows));
    }
    if rows.iter().filter(|r| r[0] == id && r[2] != "-").count() >= MAX_ITEMS {
        return Err("Liste ist voll".into());
    }
    let thumb = if thumb.starts_with("http://") || thumb.starts_with("https://") { clean(thumb, 300) } else { String::new() };
    rows.push([id.into(), head[1].clone(), claim, ts.to_string(), clean(name, 120), clean(title, 200), clean(author, 80), thumb]);
    write_at(path, &rows)?;
    Ok(json_of(&rows))
}

pub fn del_at(path: &str, id: &str, claim: &str) -> Result<String, String> {
    let mut rows = read_at(path);
    let claim = claim.to_ascii_lowercase();
    rows.retain(|r| !(r[0] == id && r[2] == claim));
    write_at(path, &rows)?;
    Ok(json_of(&rows))
}

fn locked<T>(f: impl FnOnce() -> T) -> T {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    f()
}

pub fn new_list(id: &str, title: &str) -> Result<String, String> {
    locked(|| new_list_at(FILE, id, title))
}
pub fn rename(id: &str, title: &str) -> Result<String, String> {
    locked(|| rename_at(FILE, id, title))
}
pub fn drop_list(id: &str) -> Result<String, String> {
    locked(|| drop_at(FILE, id))
}
pub fn add(id: &str, claim: &str, name: &str, title: &str, author: &str, thumb: &str) -> Result<String, String> {
    locked(|| add_at(FILE, now(), id, claim, name, title, author, thumb))
}
pub fn del(id: &str, claim: &str) -> Result<String, String> {
    locked(|| del_at(FILE, id, claim))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(n: &str) -> String {
        let p = std::env::temp_dir().join(format!("lists-test-{n}-{}", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p.to_string_lossy().to_string()
    }

    #[test]
    fn add_del_and_fixed_lists() {
        let p = tmp("a");
        let c = "a".repeat(40);
        let j = add_at(&p, 5, "later", &c, "n", "Titel\tmit Tab", "K", "https://x/y.png").unwrap();
        assert!(j.contains("\"id\":\"later\"") && j.contains(&c));
        assert!(!add_at(&p, 6, "later", &c, "n", "t", "k", "").unwrap().contains("\"t\":6"));
        assert!(add_at(&p, 5, "nope", &c, "n", "t", "k", "").is_err());
        assert!(add_at(&p, 5, "later", "zz", "n", "t", "k", "").is_err());
        let j = del_at(&p, "later", &c).unwrap();
        assert!(!j.contains(&c));
        assert!(drop_at(&p, "later").is_err());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn custom_lists() {
        let p = tmp("b");
        new_list_at(&p, "p1", "Meine\tListe").unwrap();
        assert!(new_list_at(&p, "p1", "x").is_err());
        let c = "b".repeat(40);
        add_at(&p, 1, "p1", &c, "n", "t", "k", "").unwrap();
        let j = rename_at(&p, "p1", "Neu").unwrap();
        assert!(j.contains("\"title\":\"Neu\""));
        let j = drop_at(&p, "p1").unwrap();
        assert!(!j.contains("p1"));
        let _ = std::fs::remove_file(&p);
    }
}
