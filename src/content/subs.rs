//! Abos: Kanäle, deren neue Videos der Node automatisch lädt.
//!
//! Reiner Kern ohne Netzwerk: Dateiformat und Vergleich "was ist neu". Die Schleife,
//! die den Hub fragt und Downloads startet, steht in `subs_run.rs`.
//! Dateiformat `subscriptions.txt`: eine Zeile je Abo, mit Tab getrennt:
//!   kanal-id, name, auto (0/1), anbieten (0/1), letzte Prüfung (Unix-Zeit), neue beim letzten Mal

use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub struct Sub {
    pub id: String,
    pub name: String,
    /// Neue Videos automatisch laden.
    pub auto: bool,
    /// Geladene Videos im DHT ankündigen (sonst nur laden).
    pub announce: bool,
    pub last_check: u64,
    pub last_new: u32,
}

pub fn is_hex40(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn is_hex96(s: &str) -> bool {
    s.len() == 96 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Name ohne Tabs, Zeilenumbrüche und Steuerzeichen, höchstens 80 Zeichen.
pub fn clean_name(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(80).collect::<String>().trim().to_string()
}

pub fn parse(text: &str) -> Vec<Sub> {
    let mut out: Vec<Sub> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 4 || !is_hex40(f[0]) {
            continue;
        }
        let id = f[0].to_ascii_lowercase();
        if out.iter().any(|s| s.id == id) {
            continue;
        }
        out.push(Sub {
            id,
            name: clean_name(f[1]),
            auto: f[2] == "1",
            announce: f[3] != "0",
            last_check: f.get(4).and_then(|v| v.parse().ok()).unwrap_or(0),
            last_new: f.get(5).and_then(|v| v.parse().ok()).unwrap_or(0),
        });
    }
    out
}

pub fn serialize(subs: &[Sub]) -> String {
    let mut o = String::new();
    for s in subs {
        o.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            s.id,
            clean_name(&s.name),
            s.auto as u8,
            s.announce as u8,
            s.last_check,
            s.last_new
        ));
    }
    o
}

/// Aus einer Liste von Claim-IDs (neueste zuerst) diejenigen, die noch nicht gesehen wurden,
/// in der Reihenfolge ihres Erscheinens (älteste zuerst, so wird chronologisch geladen).
pub fn new_claims(seen: &HashSet<String>, ids_newest_first: &[String]) -> Vec<String> {
    let mut v: Vec<String> = ids_newest_first.iter().filter(|i| !seen.contains(*i)).cloned().collect();
    v.reverse();
    v
}

/// Beim Abonnieren: alles Vorhandene gilt als gesehen, außer den `backfill` neuesten.
pub fn baseline(ids_newest_first: &[String], backfill: usize) -> Vec<String> {
    ids_newest_first.iter().skip(backfill).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(c: char) -> String {
        std::iter::repeat(c).take(40).collect()
    }

    #[test]
    fn speichern_und_lesen() {
        let subs = vec![
            Sub { id: id('a'), name: "@RT\tNews\n".into(), auto: true, announce: false, last_check: 1700000000, last_new: 3 },
            Sub { id: id('b'), name: "Kanal Ä".into(), auto: false, announce: true, last_check: 0, last_new: 0 },
        ];
        let text = serialize(&subs);
        assert_eq!(text.lines().count(), 2);
        let back = parse(&text);
        assert_eq!(back.len(), 2);
        assert_eq!(back[0].name, "@RTNews");
        assert!(back[0].auto && !back[0].announce);
        assert_eq!(back[0].last_new, 3);
        assert_eq!(back[1].name, "Kanal Ä");
        assert!(!back[1].auto && back[1].announce);
    }

    #[test]
    fn kaputte_zeilen_und_doppelte_werden_ignoriert() {
        let t = format!("müll\n{}\tx\t1\t1\n{}\ty\t0\t0\nzz\t\t\t\n\n{}\tz\t1\n", id('c'), id('c'), id('d'));
        let v = parse(&t);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].name, "x");
        assert!(is_hex40(&id('f')) && !is_hex40("abc") && !is_hex40(&"g".repeat(40)));
        assert!(is_hex96(&"a".repeat(96)) && !is_hex96(&"a".repeat(95)));
    }

    #[test]
    fn neue_claims_chronologisch() {
        let seen: HashSet<String> = [id('c'), id('d')].into_iter().collect();
        // neueste zuerst: a, b sind neu, c, d bekannt
        let ids = vec![id('a'), id('b'), id('c'), id('d')];
        assert_eq!(new_claims(&seen, &ids), vec![id('b'), id('a')]);
        assert!(new_claims(&seen, &[id('c')]).is_empty());
    }

    #[test]
    fn basislinie_beim_abonnieren() {
        let ids = vec![id('a'), id('b'), id('c')];
        assert_eq!(baseline(&ids, 0), ids);
        assert_eq!(baseline(&ids, 1), vec![id('b'), id('c')]);
        assert!(baseline(&ids, 5).is_empty());
    }

    #[test]
    fn namen_werden_begrenzt() {
        assert_eq!(clean_name(&"x".repeat(200)).len(), 80);
        assert_eq!(clean_name("  a\u{0}b\t "), "ab");
    }
}
