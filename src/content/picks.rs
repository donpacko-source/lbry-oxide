//! Empfehlungen: Videos, Beiträge und Kommentare, die der Besitzer auf seiner Seite hervorhebt.
//! Rein lokal (keine Transaktion, kostet nichts), gespeichert in picks.tsv im Arbeitsordner.
//! Nur für den Besitzer sichtbar (Reiter „Mein Kanal"), der Gast-Zugang hat keinen Zugriff. Nur Standardbibliothek.

use std::io::Write;
use std::sync::Mutex;

const FILE: &str = "picks.tsv";
const MAX_PICKS: usize = 100;
static LOCK: Mutex<()> = Mutex::new(());

fn is_hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn clean(s: &str, max: usize) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).take(max).collect::<String>().trim().to_string()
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

/// Zeilen: time, kind, id, claim_id, name, author, title, text (durch Tabulator getrennt), neueste zuletzt.
fn read_at(path: &str) -> Vec<Vec<String>> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|l| l.split('\t').map(|x| x.to_string()).collect::<Vec<_>>())
        .filter(|f| f.len() == 8)
        .collect()
}

fn json_of(rows: &[Vec<String>]) -> String {
    let items: Vec<String> = rows
        .iter()
        .rev()
        .map(|f| {
            format!(
                "{{\"time\":{},\"kind\":{},\"id\":{},\"claim_id\":{},\"name\":{},\"author\":{},\"title\":{},\"text\":{}}}",
                f[0].parse::<u64>().unwrap_or(0),
                jstr(&f[1]),
                jstr(&f[2]),
                jstr(&f[3]),
                jstr(&f[4]),
                jstr(&f[5]),
                jstr(&f[6]),
                jstr(&f[7])
            )
        })
        .collect();
    format!("{{\"ok\":true,\"picks\":[{}]}}", items.join(","))
}

fn write_at(path: &str, rows: &[Vec<String>]) -> Result<(), String> {
    let tmp = format!("{path}.tmp");
    let mut f = std::fs::File::create(&tmp).map_err(|e| format!("Schreiben: {e}"))?;
    for r in rows {
        writeln!(f, "{}", r.join("\t")).map_err(|e| format!("Schreiben: {e}"))?;
    }
    drop(f);
    std::fs::rename(&tmp, path).map_err(|e| format!("Schreiben: {e}"))
}

pub fn add_at(path: &str, now: u64, kind: &str, id: &str, claim_id: &str, name: &str, author: &str, title: &str, text: &str) -> Result<String, String> {
    match kind {
        "stream" if is_hex(id, 40) => {}
        "comment" if is_hex(id, 64) && (claim_id.is_empty() || is_hex(claim_id, 40)) => {}
        _ => return Err("Eintrag ungültig".into()),
    }
    if kind == "stream" && !claim_id.is_empty() && claim_id != id {
        return Err("Eintrag ungültig".into());
    }
    let claim_id = if kind == "stream" { id.to_string() } else { claim_id.to_string() };
    let mut rows = read_at(path);
    rows.retain(|r| r[2] != id);
    rows.push(vec![
        now.to_string(),
        kind.to_string(),
        id.to_ascii_lowercase(),
        claim_id.to_ascii_lowercase(),
        clean(name, 200).replace('\t', " "),
        clean(author, 120),
        clean(title, 200),
        clean(text, 300),
    ]);
    if rows.len() > MAX_PICKS {
        let cut = rows.len() - MAX_PICKS;
        rows.drain(..cut);
    }
    write_at(path, &rows)?;
    Ok(json_of(&rows))
}

pub fn del_at(path: &str, id: &str) -> Result<String, String> {
    let mut rows = read_at(path);
    rows.retain(|r| r[2] != id.to_ascii_lowercase());
    write_at(path, &rows)?;
    Ok(json_of(&rows))
}

pub fn list_json() -> String {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    json_of(&read_at(FILE))
}

pub fn add(kind: &str, id: &str, claim_id: &str, name: &str, author: &str, title: &str, text: &str) -> Result<String, String> {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    add_at(FILE, now, kind, id, claim_id, name, author, title, text)
}

pub fn del(id: &str) -> Result<String, String> {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    del_at(FILE, id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(n: &str) -> String {
        let p = std::env::temp_dir().join(format!("picks_test_{n}_{}.tsv", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p.to_string_lossy().to_string()
    }

    #[test]
    fn anlegen_ersetzen_loeschen() {
        let p = tmp("a");
        let id = "a".repeat(40);
        let j = add_at(&p, 5, "stream", &id, "", "node-setup", "@kerstin", "Titel\tmit\nTab", "").unwrap();
        assert!(j.contains("\"title\":\"Titel mit Tab\"") && j.contains("\"claim_id\":\"aaaa"));
        let j = add_at(&p, 6, "stream", &id, &id, "node-setup", "@kerstin", "Neu", "").unwrap();
        assert_eq!(j.matches("\"kind\"").count(), 1);
        assert!(j.contains("\"time\":6"));
        let cid = "b".repeat(64);
        let j = add_at(&p, 7, "comment", &cid, &id, "", "@marc \"x\"", "Video", "Hallo \\ Welt").unwrap();
        assert!(j.contains("\\\"x\\\"") && j.contains("Hallo \\\\ Welt"));
        assert!(j.find("\"kind\":\"comment\"").unwrap() < j.find("\"kind\":\"stream\"").unwrap());
        let j = del_at(&p, &id).unwrap();
        assert_eq!(j.matches("\"kind\"").count(), 1);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn ungueltig() {
        let p = tmp("b");
        assert!(add_at(&p, 1, "stream", "xyz", "", "n", "", "t", "").is_err());
        assert!(add_at(&p, 1, "comment", &"a".repeat(40), "", "", "", "", "").is_err());
        assert!(add_at(&p, 1, "stream", &"a".repeat(40), &"c".repeat(40), "n", "", "t", "").is_err());
        assert!(add_at(&p, 1, "foo", &"a".repeat(40), "", "", "", "", "").is_err());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn grenze() {
        let p = tmp("c");
        for i in 0..(MAX_PICKS + 5) {
            add_at(&p, i as u64, "stream", &format!("{:040x}", i), "", "n", "", "t", "").unwrap();
        }
        assert_eq!(read_at(&p).len(), MAX_PICKS);
        assert_eq!(read_at(&p)[0][0], "5");
        let _ = std::fs::remove_file(&p);
    }
}
