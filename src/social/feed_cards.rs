//! Karten für „Entdecken“ im Feed, gebaut aus der Blockchain (über den Hub, jeder Node fragt selbst).
//!
//! Arten: `new` (neues Video), `trend` (im Trend), `top` (viel unterstützt, letzte 7 Tage) und `sup` (neue Unterstützung).
//! Einzelne Unterstützungen liefert der Hub nicht, nur die Summe je Claim. `sup` entsteht deshalb aus dem Vergleich mit
//! der zuletzt gesehenen Summe. Das gilt nur für Claims, die in einer der Listen auftauchen, und mehrere kleine
//! Unterstützungen erscheinen als eine. Der letzte Stand liegt in `feed/supports.tsv`.
//!
//! Abgefragt wird nur, wenn die Oberfläche fragt, höchstens alle 10 Minuten je Sprache.

use crate::claim::Resolved;
use crate::hub::jstr;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

const FRESH: u64 = 600;
/// Nach einem Fehler nicht sofort wieder fragen.
const RETRY: u64 = 60;
const MAX_CARDS: usize = 30;
const PER_CHANNEL: usize = 2;
const FILE: &str = "feed/supports.tsv";
/// Ältere Vergleichswerte ergeben keine Karte: der Zuwachs wäre dann keine Neuigkeit mehr.
const BASE_MAX_AGE: u64 = 48 * 3600;
const EVENT_TTL: u64 = 48 * 3600;
const KEEP_BASE: u64 = 14 * 86400;
const MAX_BASE: usize = 2000;
/// 1 LBC in kleinsten Einheiten; kleinere Zuwächse ergeben keine Karte.
const MIN_ADD: u64 = 100_000_000;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Seen {
    /// Zuletzt gesehene Summe der Unterstützungen und wann das war.
    sum: u64,
    at: u64,
    /// Letzter Zuwachs (0 = keiner) und wann er bemerkt wurde.
    add: u64,
    add_at: u64,
}

/// Neue Summe eintragen. Ein Zuwachs innerhalb eines Tages wird mit dem vorigen zusammengezählt.
fn observe(m: &mut HashMap<String, Seen>, id: &str, sum: u64, now: u64) {
    match m.get_mut(id) {
        None => {
            m.insert(id.to_string(), Seen { sum, at: now, add: 0, add_at: 0 });
        }
        Some(s) => {
            let grown = sum.saturating_sub(s.sum);
            if grown >= MIN_ADD && now.saturating_sub(s.at) <= BASE_MAX_AGE {
                s.add = if now.saturating_sub(s.add_at) < 86400 { s.add.saturating_add(grown) } else { grown };
                s.add_at = now;
                s.sum = sum;
            } else if grown == 0 || grown >= MIN_ADD {
                if sum < s.sum {
                    // Unterstützung zurückgezogen: der alte Zuwachs stimmt nicht mehr
                    s.add = 0;
                }
                s.sum = sum;
            }
            // sonst: kleiner Zuwachs, alte Summe behalten, damit sich viele kleine aufaddieren
            s.at = now;
        }
    }
}

fn is_id(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn parse(text: &str) -> HashMap<String, Seen> {
    let mut m = HashMap::new();
    for l in text.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() != 5 || !is_id(f[0]) {
            continue;
        }
        let n: Vec<u64> = f[1..].iter().filter_map(|x| x.parse().ok()).collect();
        if n.len() == 4 {
            m.insert(f[0].to_string(), Seen { sum: n[0], at: n[1], add: n[2], add_at: n[3] });
        }
    }
    m
}

fn to_text(m: &HashMap<String, Seen>, now: u64) -> String {
    let mut v: Vec<(&String, &Seen)> = m.iter().filter(|(_, s)| now.saturating_sub(s.at) <= KEEP_BASE).collect();
    v.sort_by(|a, b| b.1.at.cmp(&a.1.at).then(a.0.cmp(b.0)));
    v.truncate(MAX_BASE);
    v.iter().map(|(k, s)| format!("{k}\t{}\t{}\t{}\t{}\n", s.sum, s.at, s.add, s.add_at)).collect()
}

/// Claims mit einem Zuwachs in den letzten 48 Stunden, neueste zuerst.
fn events(m: &HashMap<String, Seen>, now: u64) -> Vec<(String, u64, u64)> {
    let mut v: Vec<(String, u64, u64)> = m.iter().filter(|(_, s)| s.add >= MIN_ADD && now.saturating_sub(s.add_at) <= EVENT_TTL).map(|(k, s)| (k.clone(), s.add, s.add_at)).collect();
    v.sort_by(|a, b| b.2.cmp(&a.2).then(b.1.cmp(&a.1)).then(a.0.cmp(&b.0)));
    v.truncate(20);
    v
}

pub(crate) fn adult(tags: &[String]) -> bool {
    tags.iter().any(|t| matches!(t.trim().to_ascii_lowercase().as_str(), "mature" | "nsfw" | "porn" | "xxx" | "sex" | "adult" | "18+"))
}

#[derive(Clone)]
struct Card {
    why: &'static str,
    ts: u64,
    add: u64,
    r: Resolved,
}

/// Reihum aus den Listen nehmen, jeden Claim einmal, höchstens zwei Karten je Kanal, ohne gesperrte Kanäle und ab 18.
fn mix(lists: Vec<Vec<Card>>, blocked: &dyn Fn(&str) -> bool) -> Vec<Card> {
    let mut its: Vec<std::vec::IntoIter<Card>> = lists.into_iter().map(|l| l.into_iter()).collect();
    let mut seen: HashSet<String> = HashSet::new();
    let mut per: HashMap<String, usize> = HashMap::new();
    let mut out = Vec::new();
    loop {
        let mut any = false;
        for it in its.iter_mut() {
            for c in it.by_ref() {
                let ch = c.r.info.channel_id.clone().unwrap_or_default().to_ascii_lowercase();
                if seen.contains(&c.r.claim_id) || adult(&c.r.info.tags) || (!ch.is_empty() && blocked(&ch)) {
                    continue;
                }
                let n = per.entry(ch).or_default();
                if *n >= PER_CHANNEL {
                    continue;
                }
                *n += 1;
                seen.insert(c.r.claim_id.clone());
                out.push(c);
                any = true;
                break;
            }
            if out.len() >= MAX_CARDS {
                return out;
            }
        }
        if !any {
            return out;
        }
    }
}

struct Cached {
    lang: String,
    at: u64,
    cards: Vec<Card>,
    err: String,
}

static CACHE: Mutex<Vec<Cached>> = Mutex::new(Vec::new());
/// Nur eine Abfragerunde zugleich; wer wartet, bekommt danach das frische Ergebnis aus dem Speicher.
static BUSY: Mutex<()> = Mutex::new(());

/// Abgelaufene Karten hergeben.
pub fn tidy() {
    let now = crate::blobtrack::now();
    CACHE.lock().unwrap_or_else(|e| e.into_inner()).retain(|c| now.saturating_sub(c.at) < FRESH);
}

fn cached(lang: &str, now: u64) -> Option<(Vec<Card>, String)> {
    let g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let c = g.iter().find(|c| c.lang == lang)?;
    let keep = if c.err.is_empty() { FRESH } else { RETRY };
    (now.saturating_sub(c.at) < keep).then(|| (c.cards.clone(), c.err.clone()))
}

fn fetch(lang: &str, now: u64) -> Result<Vec<Card>, String> {
    let hs: Vec<(&'static str, _)> = [("new", 0u64), ("trend", 0), ("top", 7)]
        .into_iter()
        .map(|(o, days)| {
            let ask = crate::hublists::Ask { kind: "video".into(), order: o.into(), lang: lang.into(), days, ..Default::default() };
            (o, crate::thr::spawn(move || crate::hublists::one(&ask)))
        })
        .collect();
    let mut lists: Vec<Vec<Card>> = Vec::new();
    let mut err = String::new();
    for (o, h) in hs {
        match h.join() {
            Ok(Ok(a)) => lists.push(a.items.iter().filter(|r| is_id(&r.claim_id)).map(|r| Card { why: o, ts: r.info.release_time.max(0) as u64, add: 0, r: r.clone() }).collect()),
            Ok(Err(e)) => err = e,
            Err(_) => err = "Abfrage abgebrochen".into(),
        }
    }
    if lists.is_empty() {
        return Err(err);
    }
    let mut m = parse(&std::fs::read_to_string(FILE).unwrap_or_default());
    let mut known: HashMap<String, Resolved> = HashMap::new();
    for c in lists.iter().flatten() {
        if known.insert(c.r.claim_id.clone(), c.r.clone()).is_none() {
            observe(&mut m, &c.r.claim_id, c.r.meta.support_amount, now);
        }
    }
    // Claims mit frischem Zuwachs, die gerade in keiner Liste stehen, einmal nachladen
    let missing: Vec<String> = events(&m, now).into_iter().map(|e| e.0).filter(|id| !known.contains_key(id)).collect();
    if !missing.is_empty() {
        if let Ok(a) = crate::hub::by_ids(&missing) {
            for r in a.items {
                observe(&mut m, &r.claim_id, r.meta.support_amount, now);
                known.insert(r.claim_id.clone(), r);
            }
        }
    }
    let sup: Vec<Card> = events(&m, now).into_iter().filter_map(|(id, add, at)| known.get(&id).map(|r| Card { why: "sup", ts: at, add, r: r.clone() })).collect();
    let _ = std::fs::create_dir_all("feed");
    let tmp = "feed/supports.tmp";
    if std::fs::write(tmp, to_text(&m, now)).is_ok() {
        let _ = std::fs::rename(tmp, FILE);
    }
    lists.insert(0, sup);
    Ok(mix(lists, &|ch| crate::modlist::is_blocked(ch)))
}

fn cards(lang: &str) -> (Vec<Card>, String) {
    if let Some(x) = cached(lang, crate::feed::now_secs()) {
        return x;
    }
    let _b = BUSY.lock().unwrap_or_else(|e| e.into_inner());
    let now = crate::feed::now_secs();
    if let Some(x) = cached(lang, now) {
        return x;
    }
    let r = fetch(lang, now);
    let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let old = g.iter().position(|c| c.lang == lang).map(|i| g.remove(i));
    let (cards, err) = match r {
        Ok(c) => (c, String::new()),
        // Hub gerade nicht erreichbar: die letzten Karten weiter zeigen
        Err(e) => (old.map(|o| o.cards).unwrap_or_default(), e),
    };
    g.push(Cached { lang: lang.to_string(), at: now, cards: cards.clone(), err: err.clone() });
    if g.len() > 4 {
        g.remove(0);
    }
    (cards, err)
}

/// Antwort für `GET /api/feed/cards?lang=de`.
pub fn json(lang: &str) -> String {
    let lang = if lang.len() == 2 && lang.bytes().all(|b| b.is_ascii_lowercase()) { lang } else { "" };
    let (list, err) = cards(lang);
    if list.is_empty() && !err.is_empty() {
        return crate::hub::error_json(&err);
    }
    let v: Vec<String> = list
        .iter()
        // auch Karten aus dem Speicher: ein eben gesperrter Kanal verschwindet sofort
        .filter(|c| !c.r.info.channel_id.as_deref().map(|x| crate::modlist::is_blocked(&x.to_ascii_lowercase())).unwrap_or(false))
        .map(|c| {
            let local = c.r.info.sd_hash.len() == 96 && crate::streams::mine(&c.r.info.sd_hash);
            format!("{{\"why\":\"{}\",\"ts\":{},\"add\":{},\"sum\":{},\"item\":{}}}", c.why, c.ts, c.add, c.r.meta.support_amount, crate::hub::item_json(&c.r, local))
        })
        .collect();
    format!("{{\"ok\":true,\"note\":{},\"cards\":[{}]}}", jstr(&err), v.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    const L: u64 = 100_000_000;
    fn id(n: u8) -> String {
        format!("{n:02x}").repeat(20)
    }

    #[test]
    fn zuwachs_erst_ab_dem_zweiten_mal() {
        let mut m = HashMap::new();
        observe(&mut m, &id(1), 270 * L, 1000);
        assert!(events(&m, 1000).is_empty(), "beim ersten Mal gibt es keinen Vergleich");
        observe(&mut m, &id(1), 320 * L, 2000);
        assert_eq!(events(&m, 2000), vec![(id(1), 50 * L, 2000)]);
        // unverändert: Zeit und Betrag bleiben
        observe(&mut m, &id(1), 320 * L, 3000);
        assert_eq!(events(&m, 3000), vec![(id(1), 50 * L, 2000)]);
        // weiterer Zuwachs am selben Tag zählt dazu
        observe(&mut m, &id(1), 330 * L, 4000);
        assert_eq!(events(&m, 4000), vec![(id(1), 60 * L, 4000)]);
        assert!(events(&m, 4000 + EVENT_TTL + 1).is_empty());
    }

    #[test]
    fn kleine_zuwaechse_sammeln_sich_und_rueckzug_loescht() {
        let mut m = HashMap::new();
        observe(&mut m, &id(1), 10 * L, 1000);
        observe(&mut m, &id(1), 10 * L + L / 2, 2000);
        assert!(events(&m, 2000).is_empty());
        observe(&mut m, &id(1), 11 * L, 3000);
        assert_eq!(events(&m, 3000), vec![(id(1), L, 3000)]);
        observe(&mut m, &id(1), 5 * L, 4000);
        assert!(events(&m, 4000).is_empty());
    }

    #[test]
    fn alter_vergleichswert_ergibt_keine_karte() {
        let mut m = HashMap::new();
        observe(&mut m, &id(1), 10 * L, 1000);
        let later = 1000 + BASE_MAX_AGE + 1;
        observe(&mut m, &id(1), 99 * L, later);
        assert!(events(&m, later).is_empty());
        observe(&mut m, &id(1), 100 * L, later + 600);
        assert_eq!(events(&m, later + 600)[0].1, L);
    }

    #[test]
    fn datei_hin_und_zurueck() {
        let mut m = HashMap::new();
        observe(&mut m, &id(1), 10 * L, 1000);
        observe(&mut m, &id(1), 20 * L, 2000);
        observe(&mut m, &id(2), 0, 2000);
        assert_eq!(parse(&to_text(&m, 2000)), m);
        assert!(parse("kaputt\n\t\t\t\t\n").is_empty());
        assert!(to_text(&m, 2000 + KEEP_BASE + 1).is_empty());
    }

    fn card(n: u8, ch: u8, tag: &str) -> Card {
        let info = crate::claim::ClaimInfo { channel_id: Some(id(ch)), tags: vec![tag.to_string()], ..Default::default() };
        let r = Resolved { txid: String::new(), nout: 0, height: 0, claim_id: id(n), name: String::new(), amount: 0, meta: Default::default(), info, pay_script: Vec::new(), sig: None };
        Card { why: "new", ts: 0, add: 0, r }
    }

    #[test]
    fn mischen_ohne_doppelte_gesperrte_und_erwachsene() {
        let a = vec![card(1, 100, ""), card(2, 100, ""), card(3, 100, ""), card(4, 101, "Mature")];
        let b = vec![card(1, 100, ""), card(5, 102, ""), card(6, 103, "")];
        let out = mix(vec![a, b], &|c| c == id(103));
        let ids: Vec<String> = out.iter().map(|c| c.r.claim_id.clone()).collect();
        assert_eq!(ids, vec![id(1), id(5), id(2)]);
    }
}
