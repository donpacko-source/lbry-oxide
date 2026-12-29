//! Preisalarme auf dem Node: laufen weiter, wenn die Seite zu ist (solange Node und KDF laufen).
//! Datei `kdf/alarms.tsv`: `id  coin  richtung  preis  angelegt  ausgelöst  preis_bei_auslösung`
//! (ausgelöst = 0, solange der Alarm offen ist). Sie lösen nichts aus außer einer Meldung, es wird nichts gehandelt.

use std::sync::Mutex;

const FILE: &str = "kdf/alarms.tsv";
const MAX_OPEN: usize = 20;
const MAX_ALL: usize = 100;
static LOCK: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, PartialEq)]
pub struct Alarm {
    pub id: String,
    pub rel: String,
    pub above: bool,
    pub price: f64,
    pub created: u64,
    pub fired: u64,
    pub fired_px: f64,
}

fn now_s() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn parse(l: &str) -> Option<Alarm> {
    let p: Vec<&str> = l.split('\t').collect();
    if p.len() < 7 {
        return None;
    }
    Some(Alarm { id: p[0].into(), rel: p[1].into(), above: p[2] == ">", price: p[3].parse().ok()?, created: p[4].parse().ok()?, fired: p[5].parse().ok()?, fired_px: p[6].parse().ok()? })
}

fn line(a: &Alarm) -> String {
    format!("{}\t{}\t{}\t{}\t{}\t{}\t{}", a.id, a.rel, if a.above { ">" } else { "<" }, a.price, a.created, a.fired, a.fired_px)
}

fn load() -> Vec<Alarm> {
    std::fs::read_to_string(FILE).map(|t| t.lines().filter_map(parse).collect()).unwrap_or_default()
}

fn save(v: &[Alarm]) {
    let _ = std::fs::create_dir_all("kdf");
    let t: String = v.iter().map(|a| line(a) + "\n").collect();
    let tmp = format!("{FILE}.tmp");
    if std::fs::write(&tmp, t).is_ok() {
        let _ = std::fs::rename(&tmp, FILE);
    }
}

pub fn add(rel: &str, dir: &str, price: f64) -> Result<String, String> {
    if !crate::kdf::is_partner(&rel) {
        return Err("Coin nicht erlaubt".into());
    }
    if dir != ">" && dir != "<" {
        return Err("Richtung: > oder <".into());
    }
    if !(price.is_finite() && price > 1e-12 && price < 1e6) {
        return Err("Preis ungültig".into());
    }
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut v = load();
    if v.iter().filter(|a| a.fired == 0).count() >= MAX_OPEN {
        return Err(format!("Höchstens {MAX_OPEN} offene Alarme"));
    }
    let n = v.iter().filter_map(|a| a.id.parse::<u64>().ok()).max().unwrap_or(0) + 1;
    v.push(Alarm { id: n.to_string(), rel: rel.into(), above: dir == ">", price, created: now_s(), fired: 0, fired_px: 0.0 });
    let drop = v.len().saturating_sub(MAX_ALL);
    v.drain(..drop);
    save(&v);
    Ok(n.to_string())
}

pub fn del(id: &str) -> bool {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut v = load();
    let n = v.len();
    v.retain(|a| a.id != id);
    let ch = v.len() != n;
    if ch {
        save(&v);
    }
    ch
}

/// Von der Preisaufzeichnung aufgerufen. Gibt die ausgelösten Alarme zurück.
pub fn check(rel: &str, bid: Option<f64>, ask: Option<f64>) -> Vec<Alarm> {
    let mid = match (bid, ask) {
        (Some(b), Some(a)) => (a + b) / 2.0,
        (Some(x), None) | (None, Some(x)) => x,
        _ => return Vec::new(),
    };
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut v = load();
    let mut hit = Vec::new();
    for a in v.iter_mut().filter(|a| a.fired == 0 && a.rel == rel) {
        if (a.above && mid >= a.price) || (!a.above && mid <= a.price) {
            a.fired = now_s();
            a.fired_px = mid;
            hit.push(a.clone());
        }
    }
    if !hit.is_empty() {
        save(&v);
    }
    hit
}

/// Ausgelöste Alarme, solange sie in der Liste stehen.
pub fn fired() -> Vec<Alarm> {
    load().into_iter().filter(|a| a.fired > 0).collect()
}

pub fn list_json() -> String {
    let rows: Vec<String> = load()
        .iter()
        .map(|a| format!("{{\"id\":{},\"rel\":{},\"dir\":\"{}\",\"price\":{},\"created\":{},\"fired\":{},\"fired_px\":{}}}", crate::stats::json_str(&a.id), crate::stats::json_str(&a.rel), if a.above { ">" } else { "<" }, a.price, a.created, a.fired, a.fired_px))
        .collect();
    format!("{{\"ok\":true,\"alarms\":[{}]}}", rows.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeile_hin_und_zurueck() {
        let a = Alarm { id: "3".into(), rel: "LTC".into(), above: false, price: 0.00001, created: 10, fired: 0, fired_px: 0.0 };
        assert_eq!(parse(&line(&a)), Some(a));
    }

    #[test]
    fn eingaben_werden_geprueft() {
        assert!(add("XRP", ">", 1.0).is_err());
        assert!(add("LTC", "=", 1.0).is_err());
        assert!(add("LTC", ">", 0.0).is_err());
        assert!(add("LTC", ">", f64::NAN).is_err());
    }
}
