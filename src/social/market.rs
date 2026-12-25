//! Markt-Ankündigungen: ein Hinweis im Gossip-Netz, dass jemand LBC gegen einen Partnercoin tauschen möchte.
//!
//! Eine Ankündigung trägt nur Seite, Partnercoin, Menge und Preis. Sie ist nicht mit einem Kanal oder einer Wallet
//! verbunden und nicht signiert (ein Wegwerf-Schlüssel würde gegen Spam nichts helfen, weil man beliebig viele erzeugen kann).
//! Stattdessen gelten feste Grenzen (Format, Wertebereich, wenige je Zeitfenster, Lebensdauer) und die Oberfläche
//! gleicht jede Ankündigung mit dem echten Orderbuch von KDF ab: nur was dort steht, gilt als "bestätigt".
//! Gehandelt wird nie über die Ankündigung, immer über das Orderbuch. Der Speicher liegt nur im Arbeitsspeicher.
//!
//! Zeile (JSON, eine Nachricht): {"mk":1,"ts":1760000000,"s":"sell","r":"LTC","v":"500","p":"0.000015"}
//! s = "sell": LBC wird verkauft; "buy": LBC wird gekauft. p = Preis in Partnercoin je LBC, v = Menge in LBC.

use std::sync::Mutex;
use std::time::Instant;

/// Gossip-Thema (Schlüssel in `feed_net`).
pub const TOPIC: &str = "m:1";
const TTL: u64 = 6 * 3600;
const FUTURE: u64 = 600;
const MAX_ITEMS: usize = 200;
const MAX_LINE: usize = 300;
const RATE_WINDOW: u64 = 600;
const RATE_MAX: usize = 40;
const OWN_PER_HOUR: usize = 5;
const OWN_SAME_SECS: u64 = 1800;

#[derive(Clone, Debug, PartialEq)]
pub struct Ann {
    pub ts: u64,
    pub sell: bool,
    pub rel: String,
    pub vol: f64,
    pub px: f64,
    pub mine: bool,
}

static STORE: Mutex<Vec<Ann>> = Mutex::new(Vec::new());
static RATE: Mutex<Vec<u64>> = Mutex::new(Vec::new());
static OWN: Mutex<Vec<(String, u64)>> = Mutex::new(Vec::new());
type Book = (String, Instant, Vec<(f64, f64)>, Vec<(f64, f64)>);
static BOOKS: Mutex<Vec<Book>> = Mutex::new(Vec::new());

fn now_s() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Einstellung `market_gossip` (Standard an). Der Feed muss zusätzlich laufen, sonst gibt es kein Gossip-Netz.
pub fn enabled() -> bool {
    crate::settings::get("market_gossip").map(|v| v != "0").unwrap_or(true)
}

/// Zuletzt im Feed nach dem Handel geschaut (Reiter „Handel“).
static WATCH: Mutex<Option<Instant>> = Mutex::new(None);
const WATCH_TTL: std::time::Duration = std::time::Duration::from_secs(1800);

fn watching() -> bool {
    WATCH.lock().unwrap_or_else(|e| e.into_inner()).map(|t| t.elapsed() < WATCH_TTL).unwrap_or(false)
}

/// Reiter „Handel“ im Feed geöffnet: 30 Minuten zuhören, auch ohne KDF. Beim ersten Mal das Thema sofort öffnen.
pub fn watch() {
    if !enabled() || !crate::feed_net::enabled() {
        return;
    }
    let joined = wanted();
    *WATCH.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    if !joined {
        crate::feed_net::publish(TOPIC, "");
    }
}

/// Soll der Node dem Markt-Thema gerade beitreten? Mit laufendem KDF, solange im Feed jemand auf den Handel schaut,
/// oder auf Einstiegs-Nodes (`LBRY_WELT_ALWAYS=1`).
pub fn wanted() -> bool {
    enabled() && (crate::kdf::is_running() || watching() || std::env::var("LBRY_WELT_ALWAYS").map(|x| x.trim() == "1").unwrap_or(false))
}

/// Dezimalzahl größer 0 mit höchstens `max_frac` Nachkommastellen, ohne Vorzeichen, Exponent oder Leerzeichen.
fn dec(s: &str, max_frac: usize) -> Option<f64> {
    if s.is_empty() || s.len() > 24 || !s.bytes().all(|b| b.is_ascii_digit() || b == b'.') || s.matches('.').count() > 1 || s.starts_with('.') || s.ends_with('.') {
        return None;
    }
    if let Some((_, f)) = s.split_once('.') {
        if f.len() > max_frac {
            return None;
        }
    }
    let x: f64 = s.parse().ok()?;
    (x.is_finite() && x > 0.0).then_some(x)
}

fn fmt(x: f64, frac: usize) -> String {
    let s = format!("{x:.frac$}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() { "0".into() } else { s.to_string() }
}

pub fn make_line(a: &Ann) -> String {
    format!("{{\"mk\":1,\"ts\":{},\"s\":\"{}\",\"r\":\"{}\",\"v\":\"{}\",\"p\":\"{}\"}}", a.ts, if a.sell { "sell" } else { "buy" }, a.rel, fmt(a.vol, 8), fmt(a.px, 12))
}

fn same(a: &Ann, b: &Ann) -> bool {
    a.sell == b.sell && a.rel == b.rel && (a.vol / b.vol - 1.0).abs() < 1e-6 && (a.px / b.px - 1.0).abs() < 1e-6
}

/// Zeile prüfen und aufnehmen. Ok(true) = neu, Ok(false) = schon bekannt, Err = abgelehnt.
pub fn accept_line(line: &str) -> Result<bool, String> {
    accept_at(line, now_s(), false)
}

fn accept_at(line: &str, now: u64, mine: bool) -> Result<bool, String> {
    if line.len() > MAX_LINE {
        return Err("Markt: Zeile zu lang".into());
    }
    let j = crate::hub::parse_json(line).map_err(|_| "Markt: kein JSON".to_string())?;
    if !matches!(j.get("mk"), Some(crate::hub::Json::Num(n)) if *n == 1.0) {
        return Err("Markt: falsche Version".into());
    }
    if let crate::hub::Json::Obj(kv) = &j {
        if kv.iter().any(|(k, _)| !matches!(k.as_str(), "mk" | "ts" | "s" | "r" | "v" | "p")) {
            return Err("Markt: unbekanntes Feld".into());
        }
    }
    let ts = match j.get("ts") {
        Some(crate::hub::Json::Num(n)) if *n >= 0.0 && n.fract() == 0.0 => *n as u64,
        _ => return Err("Markt: Zeit fehlt".into()),
    };
    if ts + TTL < now || ts > now + FUTURE {
        return Err("Markt: Zeit außerhalb des Fensters".into());
    }
    let sell = match j.get("s").and_then(|x| x.as_str()) {
        Some("sell") => true,
        Some("buy") => false,
        _ => return Err("Markt: Seite ungültig".into()),
    };
    let rel = j.get("r").and_then(|x| x.as_str()).filter(|r| crate::kdf::is_partner(r)).ok_or("Markt: Coin nicht erlaubt")?.to_string();
    let vol = j.get("v").and_then(|x| x.as_str()).and_then(|s| dec(s, 8)).filter(|v| (0.01..=10_000_000.0).contains(v)).ok_or("Markt: Menge ungültig")?;
    let px = j.get("p").and_then(|x| x.as_str()).and_then(|s| dec(s, 12)).filter(|p| (1e-10..=1000.0).contains(p)).ok_or("Markt: Preis ungültig")?;
    let a = Ann { ts, sell, rel, vol, px, mine };
    let mut st = STORE.lock().unwrap_or_else(|e| e.into_inner());
    st.retain(|x| x.ts + TTL >= now);
    if let Some(x) = st.iter_mut().find(|x| same(x, &a)) {
        if a.ts > x.ts {
            x.ts = a.ts;
        }
        x.mine |= mine;
        return Ok(false);
    }
    {
        let mut r = RATE.lock().unwrap_or_else(|e| e.into_inner());
        r.retain(|t| t + RATE_WINDOW >= now);
        if r.len() >= RATE_MAX {
            return Err("Markt: zu viele neue Ankündigungen, bitte später".into());
        }
        r.push(now);
    }
    st.push(a);
    st.sort_by(|a, b| b.ts.cmp(&a.ts));
    st.truncate(MAX_ITEMS);
    Ok(true)
}

/// Die jüngsten Ankündigungen als Zeilen, für neue Nachbarn im Thema.
pub fn recent_lines(n: usize) -> Vec<String> {
    let now = now_s();
    let st = STORE.lock().unwrap_or_else(|e| e.into_inner());
    st.iter().filter(|x| x.ts + TTL >= now).take(n).map(make_line).collect()
}

/// Preise und Mengen (Preis je LBC, Menge LBC) einer Orderbuch-Seite.
fn side_of(j: &crate::hub::Json, k: &str) -> Vec<(f64, f64)> {
    match j.get(k) {
        Some(crate::hub::Json::Arr(a)) => a
            .iter()
            .filter_map(|x| {
                let p = x.get("price").and_then(crate::kdf::num_of)?;
                let v = x.get("base_max_volume").or_else(|| x.get("maxvolume")).and_then(crate::kdf::num_of)?;
                (p > 0.0 && v > 0.0).then_some((p, v))
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Steht im Orderbuch eine passende Order? Preis bis 1 % daneben, Menge mindestens 90 % der angekündigten.
/// Verkauf von LBC steht bei den Angeboten (asks), Kauf von LBC bei den Geboten (bids).
pub fn confirmed(a: &Ann, asks: &[(f64, f64)], bids: &[(f64, f64)]) -> bool {
    let side = if a.sell { asks } else { bids };
    side.iter().any(|(p, v)| (p / a.px - 1.0).abs() <= 0.01 && *v >= a.vol * 0.9)
}

fn books(rel: &str) -> Option<(Vec<(f64, f64)>, Vec<(f64, f64)>)> {
    {
        let b = BOOKS.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(x) = b.iter().find(|x| x.0 == rel && x.1.elapsed().as_secs() < 20) {
            return Some((x.2.clone(), x.3.clone()));
        }
    }
    let t = crate::kdf::orderbook("LBC", rel).ok()?;
    let j = crate::hub::parse_json(&t).ok()?;
    let (asks, bids) = (side_of(&j, "asks"), side_of(&j, "bids"));
    let mut b = BOOKS.lock().unwrap_or_else(|e| e.into_inner());
    b.retain(|x| x.0 != rel);
    b.push((rel.to_string(), Instant::now(), asks.clone(), bids.clone()));
    Some((asks, bids))
}

/// Liste für die Oberfläche. `ok` je Eintrag: true bestätigt, false nicht im Orderbuch, null unbekannt (KDF aus).
pub fn list_json() -> String {
    let now = now_s();
    let items: Vec<Ann> = {
        let mut st = STORE.lock().unwrap_or_else(|e| e.into_inner());
        st.retain(|x| x.ts + TTL >= now);
        st.clone()
    };
    let run = crate::kdf::is_running();
    let mut cache: Vec<(String, Option<(Vec<(f64, f64)>, Vec<(f64, f64)>)>)> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    for a in &items {
        let ok = if run {
            if !cache.iter().any(|(r, _)| *r == a.rel) {
                cache.push((a.rel.clone(), books(&a.rel)));
            }
            match cache.iter().find(|(r, _)| *r == a.rel).and_then(|(_, b)| b.as_ref()) {
                Some((asks, bids)) => confirmed(a, asks, bids).to_string(),
                None => "null".into(),
            }
        } else {
            "null".into()
        };
        out.push(format!("{{\"age\":{},\"sell\":{},\"rel\":\"{}\",\"vol\":{},\"px\":{},\"ok\":{ok},\"mine\":{}}}", now.saturating_sub(a.ts), a.sell, a.rel, fmt(a.vol, 8), fmt(a.px, 12), a.mine));
    }
    format!(
        "{{\"ok\":true,\"enabled\":{},\"feed\":{},\"kdf\":{run},\"neighbors\":{},\"items\":[{}]}}",
        enabled(),
        crate::feed_net::enabled(),
        crate::feed_net::neighbors_of(TOPIC),
        out.join(",")
    )
}

/// Eigene Maker-Order ankündigen. Menge, Preis und Seite kommen aus KDF, nicht aus der Oberfläche,
/// damit nur echte eigene Orders angekündigt werden können.
pub fn announce(uuid: &str) -> Result<String, String> {
    if !enabled() {
        return Err("Markt-Ankündigungen sind in den Einstellungen aus (market_gossip)".into());
    }
    if !crate::feed_net::enabled() {
        return Err("Der Feed ist aus. Ankündigungen laufen über das Gossip-Netz des Feeds (Einstellung feed)".into());
    }
    if uuid.len() < 8 || uuid.len() > 64 || !uuid.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
        return Err("Order-ID ungültig".into());
    }
    let t = crate::kdf::trade_list("orders")?;
    let j = crate::hub::parse_json(&t).map_err(|_| "Antwort von KDF nicht lesbar".to_string())?;
    let mk = j.get("result").and_then(|r| r.get("maker_orders")).or_else(|| j.get("maker_orders")).ok_or("Keine eigenen Orders gefunden")?;
    let o = match mk {
        crate::hub::Json::Obj(kv) => kv.iter().find(|(k, _)| k == uuid).map(|(_, v)| v),
        _ => None,
    }
    .ok_or("Diese Order gibt es nicht (mehr)")?;
    let o = o.get("order").unwrap_or(o);
    let base = o.get("base").and_then(|x| x.as_str()).unwrap_or("");
    let rel = o.get("rel").and_then(|x| x.as_str()).unwrap_or("");
    let price = o.get("price").and_then(crate::kdf::num_of).filter(|p| *p > 0.0).ok_or("Preis der Order unlesbar")?;
    let vol = o.get("max_base_vol").or_else(|| o.get("available_amount")).and_then(crate::kdf::num_of).filter(|v| *v > 0.0).ok_or("Menge der Order unlesbar")?;
    let a = if base == "LBC" && crate::kdf::is_partner(rel) {
        Ann { ts: now_s(), sell: true, rel: rel.to_string(), vol, px: price, mine: true }
    } else if rel == "LBC" && crate::kdf::is_partner(base) {
        // Umgedrehtes Paar: wir verkaufen `base` und bekommen LBC. Preis je LBC = 1/price, Menge in LBC = vol * price.
        Ann { ts: now_s(), sell: false, rel: base.to_string(), vol: vol * price, px: 1.0 / price, mine: true }
    } else {
        return Err("Nur Orders zwischen LBC und einem Partnercoin können angekündigt werden".into());
    };
    let now = now_s();
    {
        let mut own = OWN.lock().unwrap_or_else(|e| e.into_inner());
        own.retain(|(_, t)| t + 3600 >= now);
        if own.iter().any(|(u, t)| u == uuid && t + OWN_SAME_SECS >= now) {
            return Err("Diese Order hast du eben erst angekündigt (30 Minuten Pause)".into());
        }
        if own.len() >= OWN_PER_HOUR {
            return Err("Höchstens 5 Ankündigungen pro Stunde".into());
        }
        own.push((uuid.to_string(), now));
    }
    let line = make_line(&a);
    accept_at(&line, now, true)?;
    crate::feed_net::publish(TOPIC, &line);
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    static T: Mutex<()> = Mutex::new(());

    fn clear() {
        STORE.lock().unwrap().clear();
        RATE.lock().unwrap().clear();
    }

    fn line(ts: u64, s: &str, r: &str, v: &str, p: &str) -> String {
        format!("{{\"mk\":1,\"ts\":{ts},\"s\":\"{s}\",\"r\":\"{r}\",\"v\":\"{v}\",\"p\":\"{p}\"}}")
    }

    #[test]
    fn gueltige_zeile_wird_aufgenommen_und_doppelte_nicht() {
        let _g = T.lock().unwrap_or_else(|e| e.into_inner());
        clear();
        let now = 1_800_000_000;
        assert_eq!(accept_at(&line(now, "sell", "LTC", "500", "0.000015"), now, false), Ok(true));
        assert_eq!(accept_at(&line(now + 5, "sell", "LTC", "500.0", "0.0000150"), now + 5, false), Ok(false));
        assert_eq!(STORE.lock().unwrap().len(), 1);
        assert_eq!(STORE.lock().unwrap()[0].ts, now + 5);
        clear();
    }

    #[test]
    fn ungueltige_zeilen_werden_abgelehnt() {
        let _g = T.lock().unwrap_or_else(|e| e.into_inner());
        clear();
        let now = 1_800_000_000;
        let bad = [
            line(now, "hold", "LTC", "500", "0.1"),
            line(now, "sell", "XRP", "500", "0.1"),
            line(now, "sell", "LTC", "0", "0.1"),
            line(now, "sell", "LTC", "-5", "0.1"),
            line(now, "sell", "LTC", "1e3", "0.1"),
            line(now, "sell", "LTC", "50000000", "0.1"),
            line(now, "sell", "LTC", "500", "0"),
            line(now, "sell", "LTC", "500", "5000"),
            line(now, "sell", "LTC", "500", "0.1234567890123"),
            line(now - TTL - 1, "sell", "LTC", "500", "0.1"),
            line(now + FUTURE + 1, "sell", "LTC", "500", "0.1"),
            "{\"mk\":2,\"ts\":1}".to_string(),
            format!("{{\"mk\":1,\"ts\":{now},\"s\":\"sell\",\"r\":\"LTC\",\"v\":\"5\",\"p\":\"0.1\",\"t\":\"Schick Geld an bc1...\"}}"),
            "kein json".to_string(),
            "x".repeat(400),
        ];
        for b in &bad {
            assert!(accept_at(b, now, false).is_err(), "sollte abgelehnt werden: {b}");
        }
        assert!(STORE.lock().unwrap().is_empty());
        clear();
    }

    #[test]
    fn zu_viele_neue_werden_gebremst() {
        let _g = T.lock().unwrap_or_else(|e| e.into_inner());
        clear();
        let now = 1_800_000_000;
        let mut ok = 0;
        for i in 0..60 {
            if accept_at(&line(now, "sell", "LTC", &format!("{}", 10 + i), "0.00002"), now, false).is_ok() {
                ok += 1;
            }
        }
        assert_eq!(ok, RATE_MAX);
        clear();
    }

    #[test]
    fn abgleich_mit_dem_orderbuch() {
        let a = Ann { ts: 1, sell: true, rel: "LTC".into(), vol: 500.0, px: 0.000015, mine: false };
        assert!(confirmed(&a, &[(0.0000151, 480.0)], &[]));
        assert!(!confirmed(&a, &[(0.0000151, 100.0)], &[]));
        assert!(!confirmed(&a, &[(0.00002, 900.0)], &[]));
        assert!(!confirmed(&a, &[], &[(0.000015, 900.0)]));
        let b = Ann { sell: false, ..a.clone() };
        assert!(confirmed(&b, &[], &[(0.000015, 600.0)]));
    }

    #[test]
    fn zeile_ist_stabil() {
        let a = Ann { ts: 1_800_000_000, sell: false, rel: "DOGE".into(), vol: 1200.5, px: 0.0000031, mine: false };
        let l = make_line(&a);
        assert_eq!(l, "{\"mk\":1,\"ts\":1800000000,\"s\":\"buy\",\"r\":\"DOGE\",\"v\":\"1200.5\",\"p\":\"0.0000031\"}");
        let _g = T.lock().unwrap_or_else(|e| e.into_inner());
        clear();
        assert_eq!(accept_at(&l, 1_800_000_000, false), Ok(true));
        assert_eq!(recent_lines(5), vec![l]);
        clear();
    }
}
