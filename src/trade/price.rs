//! LBC-Kurs für das Laufband (nur Anzeige). Der Node fragt zuerst DexScreener (Uniswap-Pool von wLBC), sonst CoinPaprika, damit der Browser dort nicht auftaucht.
//! Feste Adresse (keine Eingabe von außen), höchstens alle 5 Minuten ein Abruf, Fehler werden 60 s lang gemerkt.
//! Abschalten mit LBRY_PRICE=off. Wie bei den Vorschaubildern geht der Abruf über `curl`, optional über LBRY_HTTP_PROXY.
//! Nur Standardbibliothek, damit sich das Modul einzeln testen lässt.

use std::sync::Mutex;
use std::time::{Duration, Instant};

const URL: &str = "https://api.coinpaprika.com/v1/tickers/lbc-lbry-credits";
/// wLBC (Wrapped LBRY Credits) auf Ethereum, wie auf Uniswap angezeigt. Quelle: DexScreener (Pool mit der meisten Liquidität).
const WLBC: &str = "0xb0f2c4f8b7c0f088f7844947ecbf1220bfca08c1";
const TTL_OK: Duration = Duration::from_secs(300);
const TTL_ERR: Duration = Duration::from_secs(60);
const MAX_BYTES: u64 = 200_000;

struct Cached {
    at: Instant,
    ok: bool,
    usd: f64,
    chg24: Option<f64>,
    cap: Option<f64>,
    src: &'static str,
    liq: Option<f64>,
}

static CACHE: Mutex<Option<Cached>> = Mutex::new(None);

/// Zahl hinter `"key":` lesen (auch `null` → None).
fn num_after(s: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{key}\"");
    let i = s.find(&pat)? + pat.len();
    let rest = s[i..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E'))).unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    rest[..end].parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Preis (USD), Änderung 24 h in Prozent und Marktwert aus der Antwort ziehen.
pub fn parse(body: &str) -> Option<(f64, Option<f64>, Option<f64>)> {
    let q = &body[body.find("\"USD\"")?..];
    let price = num_after(q, "price")?;
    if !(price > 0.0 && price < 1_000_000.0) {
        return None;
    }
    Some((price, num_after(q, "percent_change_24h"), num_after(q, "market_cap")))
}

/// DexScreener-Antwort: bester Ethereum-Pool (nach Liquidität) mit WLBC als Basis-Token → (Preis USD, Änderung 24 h, Liquidität USD).
pub fn parse_dex(body: &str) -> Option<(f64, Option<f64>, Option<f64>)> {
    let mut best: Option<(f64, Option<f64>, Option<f64>)> = None;
    for chunk in body.split("\"chainId\":\"").skip(1) {
        let low = chunk.to_ascii_lowercase();
        if !low.starts_with("ethereum") {
            continue;
        }
        let Some(b) = low.find("\"basetoken\"") else { continue };
        if !low[b..].chars().take(120).collect::<String>().contains(WLBC) {
            continue;
        }
        let Some(i) = chunk.find("\"priceUsd\":\"") else { continue };
        let rest = &chunk[i + 12..];
        let Some(price) = rest.split('"').next().and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite() && *v > 0.0 && *v < 1_000_000.0) else { continue };
        let liq = chunk.find("\"liquidity\"").and_then(|k| num_after(&chunk[k..], "usd"));
        let chg = chunk.find("\"priceChange\"").and_then(|k| num_after(&chunk[k..], "h24"));
        if best.as_ref().map(|b| liq.unwrap_or(0.0) > b.2.unwrap_or(0.0)).unwrap_or(true) {
            best = Some((price, chg, liq));
        }
    }
    best
}

/// Marktvolumen 24 h (USD, alle Börsen) und Marktwert aus der CoinPaprika-Antwort.
pub fn parse_volume(body: &str) -> Option<(f64, Option<f64>)> {
    let q = &body[body.find("\"USD\"")?..];
    let v = num_after(q, "volume_24h")?;
    (v >= 0.0 && v < 1e15).then(|| (v, num_after(q, "market_cap")))
}

/// Eigener Abruf für die Langzeitaufzeichnung (höchstens stündlich vom Aufrufer). Geht nicht, wenn LBRY_PRICE=off.
pub fn market_volume() -> Option<(f64, Option<f64>)> {
    if std::env::var("LBRY_PRICE").map(|v| v.trim().eq_ignore_ascii_case("off")).unwrap_or(false) {
        return None;
    }
    fetch().ok().and_then(|b| parse_volume(&b))
}

fn fetch() -> Result<String, String> {
    fetch_url(URL)
}

fn fetch_url(url: &str) -> Result<String, String> {
    let mut r = crate::http::Request::get(url);
    r.headers.push(("Accept", "application/json".into()));
    r.max_body = MAX_BYTES;
    r.timeout = Duration::from_secs(8);
    let resp = crate::http::send(&r).map_err(|_| "Kurs nicht erreichbar".to_string())?;
    if !(200..300).contains(&resp.head.status) {
        return Err("Kurs nicht erreichbar".into());
    }
    String::from_utf8(resp.body).map_err(|_| "Antwort ist kein Text".to_string())
}

/// LBC-Kurs in US-Dollar (zwischengespeichert), None wenn nicht verfügbar.
pub fn usd() -> Option<f64> {
    let j = crate::hub::parse_json(&get()).ok()?;
    j.get("usd").and_then(|x| x.as_f64()).filter(|v| v.is_finite() && *v > 0.0)
}

/// JSON für die Seite: `{"ok":true,"usd":…,"chg24":…,"cap":…,"age":Sekunden}` oder `{"ok":false,"error":…}`.
pub fn get() -> String {
    if std::env::var("LBRY_PRICE").map(|v| v.trim().eq_ignore_ascii_case("off")).unwrap_or(false) {
        return "{\"ok\":false,\"error\":\"aus\"}".into();
    }
    // Die Sperre bleibt während des Abrufs gehalten: gleichzeitige Anfragen warten auf dasselbe Ergebnis.
    let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let fresh = g.as_ref().map(|c| c.at.elapsed() < if c.ok { TTL_OK } else { TTL_ERR }).unwrap_or(false);
    if !fresh {
        let dex = fetch_url(&format!("https://api.dexscreener.com/latest/dex/tokens/{WLBC}")).ok().and_then(|b| parse_dex(&b));
        *g = Some(if let Some((usd, chg24, liq)) = dex {
            Cached { at: Instant::now(), ok: true, usd, chg24, cap: None, src: "uniswap", liq }
        } else {
            match fetch().and_then(|b| parse(&b).ok_or_else(|| "Antwort nicht lesbar".to_string())) {
                Ok((usd, chg24, cap)) => Cached { at: Instant::now(), ok: true, usd, chg24, cap, src: "coinpaprika", liq: None },
                Err(_) => Cached { at: Instant::now(), ok: false, usd: 0.0, chg24: None, cap: None, src: "", liq: None },
            }
        });
    }
    let c = g.as_ref().unwrap();
    if !c.ok {
        return "{\"ok\":false,\"error\":\"Kurs nicht verfügbar\"}".into();
    }
    let opt = |v: Option<f64>| v.map(|x| format!("{x}")).unwrap_or_else(|| "null".into());
    format!("{{\"ok\":true,\"usd\":{},\"chg24\":{},\"cap\":{},\"liq\":{},\"src\":\"{}\",\"age\":{}}}", c.usd, opt(c.chg24), opt(c.cap), opt(c.liq), c.src, c.at.elapsed().as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lesen() {
        let body = r#"{"id":"lbc-lbry-credits","symbol":"LBC","quotes":{"USD":{"price":0.0123456,"volume_24h":1200.5,"market_cap":4500000,"percent_change_24h":-1.25,"percent_change_7d":3.1}}}"#;
        assert_eq!(parse_volume(body), Some((1200.5, Some(4500000.0))));
        let (p, c, m) = parse(body).unwrap();
        assert!((p - 0.0123456).abs() < 1e-12);
        assert_eq!(c, Some(-1.25));
        assert_eq!(m, Some(4_500_000.0));
    }

    #[test]
    fn fehler_und_null() {
        assert!(parse("{}").is_none());
        assert!(parse(r#"{"quotes":{"USD":{"price":0}}}"#).is_none());
        assert!(parse(r#"{"quotes":{"USD":{"price":-3}}}"#).is_none());
        assert!(parse(r#"{"quotes":{"USD":{"price":"x"}}}"#).is_none());
        let (_, c, m) = parse(r#"{"quotes":{"USD":{"price":1.5,"market_cap":null,"percent_change_24h":null}}}"#).unwrap();
        assert!(c.is_none() && m.is_none());
        assert_eq!(parse(r#"{"quotes":{"USD":{"price":2e-3}}}"#).unwrap().0, 0.002);
    }

    #[test]
    fn dex_lesen() {
        let b = r#"{"pairs":[{"chainId":"ethereum","dexId":"uniswap","baseToken":{"address":"0xB0F2C4f8b7c0f088f7844947EcBf1220bFCa08C1","symbol":"WLBC"},"priceUsd":"0.0016","priceChange":{"h24":29.18},"volume":{"h24":5},"liquidity":{"usd":1000.5}},
{"chainId":"ethereum","dexId":"uniswap","baseToken":{"address":"0xB0F2C4f8b7c0f088f7844947EcBf1220bFCa08C1"},"priceUsd":"0.0017","priceChange":{"h24":1.5},"liquidity":{"usd":90000}},
{"chainId":"ethereum","baseToken":{"address":"0xdead"},"priceUsd":"5","liquidity":{"usd":9e9}},
{"chainId":"base","baseToken":{"address":"0xB0F2C4f8b7c0f088f7844947EcBf1220bFCa08C1"},"priceUsd":"9","liquidity":{"usd":9e9}}]}"#;
        let (p, c, l) = parse_dex(b).unwrap();
        assert_eq!(p, 0.0017);
        assert_eq!(c, Some(1.5));
        assert_eq!(l, Some(90000.0));
        assert!(parse_dex("{}").is_none() && parse_dex(r#"{"pairs":null}"#).is_none());
    }

    #[test]
    fn schalter_aus() {
        std::env::set_var("LBRY_PRICE", "off");
        assert!(get().contains("\"ok\":false"));
        std::env::remove_var("LBRY_PRICE");
    }
}
