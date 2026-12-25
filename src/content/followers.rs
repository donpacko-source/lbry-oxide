//! Follower-Sichtbarkeit pro Kanal. Standard ist AUS. Stufen: 0 = aus, 1 = nur Anzahl, 2 = Anzahl und Namen.
//! Datei `followers.tsv`, Zeilen: `v<TAB>kanal<TAB>stufe` und `f<TAB>kanal<TAB>folger<TAB>name<TAB>zeit`.
//! Die Einträge kommen später von anderen Nodes (freiwillig, signiert). Hier nur Speicher, Prüfung und Anzeige.

use crate::stats::json_str;
use std::collections::BTreeMap;

const FILE: &str = "followers.tsv";
/// Höchstens so viele Folger je Kanal (Schutz vor Müll).
pub const MAX_PER_CHANNEL: usize = 5000;
pub const MAX_NAME: usize = 60;

#[derive(Clone, Debug, PartialEq)]
pub struct Follower {
    pub id: String,
    pub name: String,
    pub at: u64,
}

#[derive(Default, Debug, PartialEq)]
pub struct Book {
    pub vis: BTreeMap<String, u8>,
    pub list: BTreeMap<String, Vec<Follower>>,
}

/// Claim-ID: genau 40 Hex-Zeichen, klein.
pub fn valid_id(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn clean_name(n: &str) -> String {
    n.chars().filter(|c| !c.is_control()).take(MAX_NAME).collect::<String>().trim().to_string()
}

pub fn parse(text: &str) -> Book {
    let mut b = Book::default();
    for l in text.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        match f.as_slice() {
            ["v", ch, v] if valid_id(ch) => {
                if let Ok(n) = v.parse::<u8>() {
                    if n <= 2 {
                        b.vis.insert(ch.to_string(), n);
                    }
                }
            }
            ["f", ch, id, name, at] if valid_id(ch) && valid_id(id) => {
                let l = b.list.entry(ch.to_string()).or_default();
                if l.len() < MAX_PER_CHANNEL && !l.iter().any(|x| x.id == *id) {
                    l.push(Follower { id: id.to_string(), name: clean_name(name), at: at.parse().unwrap_or(0) });
                }
            }
            _ => {}
        }
    }
    b
}

pub fn render(b: &Book) -> String {
    let mut o = String::new();
    for (ch, v) in &b.vis {
        if *v > 0 {
            o.push_str(&format!("v\t{ch}\t{v}\n"));
        }
    }
    for (ch, l) in &b.list {
        for f in l {
            o.push_str(&format!("f\t{ch}\t{}\t{}\t{}\n", f.id, f.name.replace(['\t', '\n'], " "), f.at));
        }
    }
    o
}

pub fn set_vis(b: &mut Book, ch: &str, v: u8) -> Result<(), String> {
    if !valid_id(ch) {
        return Err("Ungültige Kanal-ID".into());
    }
    if v > 2 {
        return Err("Ungültige Stufe".into());
    }
    b.vis.insert(ch.to_string(), v);
    Ok(())
}

/// Folger eintragen (oder Namen/Zeit auffrischen). Nur wenn der Kanal die Anzeige eingeschaltet hat.
pub fn add(b: &mut Book, ch: &str, id: &str, name: &str, at: u64) -> Result<(), String> {
    if !valid_id(ch) || !valid_id(id) {
        return Err("Ungültige ID".into());
    }
    if b.vis.get(ch).copied().unwrap_or(0) == 0 {
        return Err("Dieser Kanal zeigt keine Follower".into());
    }
    let l = b.list.entry(ch.to_string()).or_default();
    if let Some(x) = l.iter_mut().find(|x| x.id == id) {
        x.name = clean_name(name);
        x.at = at;
        return Ok(());
    }
    if l.len() >= MAX_PER_CHANNEL {
        return Err("Zu viele Follower".into());
    }
    l.push(Follower { id: id.to_string(), name: clean_name(name), at });
    Ok(())
}

pub fn remove(b: &mut Book, ch: &str, id: &str) {
    if let Some(l) = b.list.get_mut(ch) {
        l.retain(|x| x.id != id);
    }
}

/// JSON für die Oberfläche. Namen nur bei Stufe 2.
pub fn json_for(b: &Book, ch: &str) -> String {
    let vis = b.vis.get(ch).copied().unwrap_or(0);
    let l: &[Follower] = b.list.get(ch).map(|v| v.as_slice()).unwrap_or(&[]);
    let items = if vis == 2 {
        l.iter().map(|f| format!("{{\"id\":{},\"name\":{},\"at\":{}}}", json_str(&f.id), json_str(&f.name), f.at)).collect::<Vec<_>>().join(",")
    } else {
        String::new()
    };
    format!("{{\"ok\":true,\"vis\":{vis},\"count\":{},\"items\":[{items}]}}", if vis == 0 { 0 } else { l.len() })
}

static BOOK: std::sync::Mutex<Option<Book>> = std::sync::Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Book) -> R) -> R {
    let mut g = BOOK.lock().unwrap_or_else(|e| e.into_inner());
    let b = g.get_or_insert_with(|| parse(&std::fs::read_to_string(FILE).unwrap_or_default()));
    f(b)
}

fn save(b: &Book) -> Result<(), String> {
    let tmp = format!("{FILE}.part");
    std::fs::write(&tmp, render(b)).map_err(|e| format!("Schreiben: {e}"))?;
    std::fs::rename(&tmp, FILE).map_err(|e| format!("Umbenennen: {e}"))
}

pub fn api_get(ch: &str) -> String {
    if !valid_id(ch) {
        return "{\"ok\":false,\"error\":\"Ungültige Kanal-ID\"}".to_string();
    }
    with(|b| json_for(b, ch))
}

pub fn api_set_vis(ch: &str, v: u8) -> String {
    with(|b| match set_vis(b, ch, v).and_then(|_| {
        if v == 0 {
            b.list.remove(ch);
        }
        save(b)
    }) {
        Ok(()) => json_for(b, ch),
        Err(e) => format!("{{\"ok\":false,\"error\":{}}}", json_str(&e)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn id(c: char) -> String {
        c.to_string().repeat(40)
    }

    #[test]
    fn standard_ist_aus() {
        let b = Book::default();
        assert_eq!(json_for(&b, &id('a')), "{\"ok\":true,\"vis\":0,\"count\":0,\"items\":[]}");
    }

    #[test]
    fn nur_wenn_eingeschaltet() {
        let mut b = Book::default();
        assert!(add(&mut b, &id('a'), &id('b'), "X", 1).is_err());
        set_vis(&mut b, &id('a'), 1).unwrap();
        add(&mut b, &id('a'), &id('b'), "Max", 5).unwrap();
        add(&mut b, &id('a'), &id('b'), "Max2", 6).unwrap();
        // Stufe 1: nur Anzahl, keine Namen
        assert_eq!(json_for(&b, &id('a')), "{\"ok\":true,\"vis\":1,\"count\":1,\"items\":[]}");
        set_vis(&mut b, &id('a'), 2).unwrap();
        let j = json_for(&b, &id('a'));
        assert!(j.contains("\"name\":\"Max2\"") && j.contains("\"count\":1"), "{j}");
    }

    #[test]
    fn aus_zeigt_nichts_mehr() {
        let mut b = Book::default();
        set_vis(&mut b, &id('a'), 2).unwrap();
        add(&mut b, &id('a'), &id('b'), "Max", 5).unwrap();
        set_vis(&mut b, &id('a'), 0).unwrap();
        assert_eq!(json_for(&b, &id('a')), "{\"ok\":true,\"vis\":0,\"count\":0,\"items\":[]}");
    }

    #[test]
    fn pruefung() {
        let mut b = Book::default();
        assert!(set_vis(&mut b, "xyz", 1).is_err());
        assert!(set_vis(&mut b, &id('a'), 3).is_err());
        set_vis(&mut b, &id('a'), 2).unwrap();
        assert!(add(&mut b, &id('a'), "kurz", "X", 1).is_err());
        assert!(add(&mut b, &id('A'), &id('b'), "X", 1).is_err(), "Großbuchstaben");
        add(&mut b, &id('a'), &id('b'), &format!("{}\tx\n{}", "ä".repeat(100), "y"), 1).unwrap();
        let n = &b.list[&id('a')][0].name;
        assert!(n.chars().count() <= MAX_NAME && !n.contains('\t') && !n.contains('\n'));
    }

    #[test]
    fn grenze_und_entfernen() {
        let mut b = Book::default();
        set_vis(&mut b, &id('a'), 1).unwrap();
        for i in 0..MAX_PER_CHANNEL {
            let fid = format!("{i:040x}");
            add(&mut b, &id('a'), &fid, "", 0).unwrap();
        }
        assert!(add(&mut b, &id('a'), &id('f'), "", 0).is_err());
        remove(&mut b, &id('a'), &format!("{:040x}", 3));
        assert_eq!(b.list[&id('a')].len(), MAX_PER_CHANNEL - 1);
    }

    #[test]
    fn speichern_und_laden() {
        let mut b = Book::default();
        set_vis(&mut b, &id('a'), 2).unwrap();
        add(&mut b, &id('a'), &id('b'), "Max", 5).unwrap();
        add(&mut b, &id('a'), &id('c'), "Eva", 6).unwrap();
        let t = render(&b);
        assert_eq!(parse(&t), b);
        // kaputte Zeilen werden übergangen
        let m = parse(&format!("müll\nv\tzz\t1\nv\t{}\t9\n{t}", id('d')));
        assert_eq!(m, b);
    }
}
