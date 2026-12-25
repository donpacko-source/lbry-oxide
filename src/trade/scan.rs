//! Aktivste Paare: einmal pro Stunde fragt der Node bei CoinPaprika, auf welchen Börsen LBC gehandelt wird, und merkt sich
//! die Paare mit dem größten Volumen. Daraus entsteht die Liste "Aktivste Paare" mit Preisänderung und Warnzeichen
//! (Ausschlag, dünn). Nur Anzeige: keine Order, kein Konto, kein Zugriff auf Schlüssel. Datei `kdf/scan.tsv`, etwa 30 Tage.

use std::sync::Mutex;
use std::time::Duration;

const URL: &str = "https://api.coinpaprika.com/v1/coins/lbc-lbry-credits/markets?quotes=USD";
const FILE: &str = "kdf/scan.tsv";
const HOUR: u64 = 3600;
const TOP: usize = 15;
const KEEP: usize = 11_000;
const TRIM_TO: usize = 10_000;
/// Preissprung zwischen zwei Messungen, ab dem "Ausschlag" angezeigt wird.
const JUMP: f64 = 0.25;
/// Unter diesem Volumen (USD, 24 h) gilt ein Paar als "dünn".
const THIN: f64 = 1000.0;
static LAST: Mutex<u64> = Mutex::new(0);
/// Ergebnis des letzten Abrufs (Zeit, Text), damit die Seite zeigt, ob etwas schiefging.
static STATUS: Mutex<(u64, String)> = Mutex::new((0, String::new()));

fn set_status(at: u64, msg: &str) {
    *STATUS.lock().unwrap_or_else(|e| e.into_inner()) = (at, msg.to_string());
}

/// Nach einem Fehler in 5 Minuten noch einmal versuchen (statt erst in einer Stunde).
fn retry_soon(now: u64) {
    *LAST.lock().unwrap_or_else(|e| e.into_inner()) = (now + 360).saturating_sub(HOUR).max(1);
}

/// Coins, die sich nicht über Electrum und Atomic Swaps handeln lassen (Stable-Coins, Token, Fiat): kein Knopf "Paar laden".
const NO_SWAP: &[&str] = &["USD", "USDT", "USDC", "DAI", "BUSD", "TUSD", "EUR", "GBP", "TRY", "ETH", "WETH", "WBTC", "BNB", "SOL", "TRX", "MATIC", "XRP", "ADA"];

#[derive(Debug, Clone, PartialEq)]
pub struct Mk {
    pub pair: String,
    pub ex: String,
    pub price: f64,
    pub vol: f64,
    pub outlier: bool,
}

fn now_s() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Antwort von `/v1/coins/{id}/markets` lesen; unbrauchbare Zeilen werden übersprungen.
pub fn parse(body: &str) -> Vec<Mk> {
    let Ok(crate::hub::Json::Arr(a)) = crate::hub::parse_json(body) else { return Vec::new() };
    let mut v = Vec::new();
    for x in &a {
        let (Some(pair), Some(ex)) = (x.get("pair").and_then(|p| p.as_str()), x.get("exchange_name").and_then(|p| p.as_str())) else { continue };
        let Some(q) = x.get("quotes").and_then(|q| q.get("USD")) else { continue };
        let price = q.get("price").and_then(|p| p.as_f64()).unwrap_or(0.0);
        let vol = q.get("volume_24h").and_then(|p| p.as_f64()).unwrap_or(-1.0);
        if !(price.is_finite() && price > 0.0 && vol.is_finite() && vol >= 0.0) {
            continue;
        }
        let ok = |s: &str| s.len() <= 40 && !s.contains(['\t', '\n', '\r']);
        if !ok(pair) || !ok(ex) || other_of(pair).is_none() {
            continue;
        }
        let outlier = matches!(x.get("outlier"), Some(crate::hub::Json::Bool(true)));
        v.push(Mk { pair: pair.to_string(), ex: ex.to_string(), price, vol, outlier });
    }
    v
}

/// Die andere Seite eines Paares mit LBC: "LBC/BTC" und "BTC/LBC" ergeben "BTC".
pub fn other_of(pair: &str) -> Option<String> {
    let (a, b) = pair.split_once('/')?;
    let o = if a == "LBC" { b } else if b == "LBC" { a } else { return None };
    (2..=16).contains(&o.len()).then(|| o.to_string()).filter(|o| o.chars().all(|c| c.is_ascii_alphanumeric()))
}

fn append_all(now: u64, rows: &[Mk]) {
    use std::io::Write;
    let _ = std::fs::create_dir_all("kdf");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(FILE) {
        for m in rows {
            let _ = writeln!(f, "{now}\t{}\t{}\t{}\t{}\t{}", m.pair, m.ex, m.price, m.vol, m.outlier as u8);
        }
    }
    if let Ok(t) = std::fs::read_to_string(FILE) {
        let v: Vec<&str> = t.lines().collect();
        if v.len() > KEEP {
            let _ = std::fs::write(FILE, v[v.len() - TRIM_TO..].join("\n") + "\n");
        }
    }
}

/// Höchstens einmal pro Stunde abrufen (vom Messfaden aus oder beim Öffnen der Seite). Aus bei LBRY_PRICE=off.
pub fn refresh_if_due() {
    if std::env::var("LBRY_PRICE").map(|v| v.trim().eq_ignore_ascii_case("off")).unwrap_or(false) {
        return;
    }
    let now = now_s();
    {
        let mut g = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if *g != 0 && now < *g + HOUR - 60 {
            return;
        }
        if *g == 0 {
            // nach einem Neustart nicht gleich noch einmal messen, wenn die letzte Zeile frisch ist
            if let Some(t) = last_ts() {
                if now < t + HOUR - 60 {
                    *g = t;
                    return;
                }
            }
        }
        *g = now;
    }
    let mut r = crate::http::Request::get(URL);
    r.headers.push(("Accept", "application/json".into()));
    r.max_body = 3_000_000;
    r.timeout = Duration::from_secs(15);
    let resp = match crate::http::send(&r) {
        Ok(x) => x,
        Err(_) => {
            set_status(now, "CoinPaprika nicht erreichbar");
            retry_soon(now);
            return;
        }
    };
    if !(200..300).contains(&resp.head.status) {
        set_status(now, &format!("CoinPaprika antwortet mit HTTP {}", resp.head.status));
        retry_soon(now);
        return;
    }
    let mut v = parse(&String::from_utf8_lossy(&resp.body));
    v.sort_by(|a, b| b.vol.partial_cmp(&a.vol).unwrap_or(std::cmp::Ordering::Equal));
    v.truncate(TOP);
    if v.is_empty() {
        set_status(now, "CoinPaprika-Antwort ohne lesbare Paare");
        retry_soon(now);
    } else {
        append_all(now, &v);
        set_status(now, "ok");
    }
}

fn last_ts() -> Option<u64> {
    std::fs::read_to_string(FILE).ok()?.lines().rev().find_map(|l| l.split('\t').next()?.parse().ok())
}

type Snap = (u64, Vec<Mk>);

fn load() -> Vec<Snap> {
    let t = std::fs::read_to_string(FILE).unwrap_or_default();
    let mut out: Vec<Snap> = Vec::new();
    for l in t.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 6 {
            continue;
        }
        let (Ok(ts), Ok(price), Ok(vol)) = (c[0].parse::<u64>(), c[3].parse::<f64>(), c[4].parse::<f64>()) else { continue };
        let m = Mk { pair: c[1].into(), ex: c[2].into(), price, vol, outlier: c[5] == "1" };
        match out.last_mut() {
            Some((t0, v)) if *t0 == ts => v.push(m),
            _ => out.push((ts, vec![m])),
        }
    }
    out
}

/// Aus den gemessenen Schnappschüssen die Anzeige bauen. `partner` sagt, ob ein Coin schon handelbar ist.
pub fn build(snaps: &[Snap], now: u64, partner: &dyn Fn(&str) -> bool) -> String {
    let Some((t1, cur)) = snaps.last() else { return "{\"ok\":true,\"rows\":[],\"age\":null}".into() };
    let mut rows: Vec<String> = Vec::new();
    for m in cur.iter().take(12) {
        let key = |x: &Mk| x.pair == m.pair && x.ex == m.ex;
        // Preise dieses Paares an dieser Börse der letzten 24 Stunden, älteste zuerst
        let hist: Vec<f64> = snaps.iter().filter(|(t, _)| *t + 86_400 >= *t1).filter_map(|(_, v)| v.iter().find(|x| key(x)).map(|x| x.price)).collect();
        let chg = if hist.len() >= 2 { Some((hist[hist.len() - 1] / hist[hist.len() - 2] - 1.0) * 100.0) } else { None };
        let jump = hist.windows(2).map(|w| (w[1] / w[0] - 1.0).abs()).fold(0.0f64, f64::max);
        let other = other_of(&m.pair).unwrap_or_default();
        let is_p = partner(&other);
        let can = !is_p && !NO_SWAP.contains(&other.as_str());
        rows.push(format!(
            "{{\"pair\":{},\"ex\":{},\"price\":{},\"vol\":{},\"chg\":{},\"jump\":{},\"thin\":{},\"outlier\":{},\"other\":{},\"partner\":{is_p},\"can\":{can}}}",
            crate::stats::json_str(&m.pair),
            crate::stats::json_str(&m.ex),
            m.price,
            m.vol,
            chg.map(|c| format!("{c:.2}")).unwrap_or_else(|| "null".into()),
            hist.len() >= 2 && jump > JUMP,
            m.vol < THIN,
            m.outlier,
            crate::stats::json_str(&other)
        ));
    }
    format!("{{\"ok\":true,\"rows\":[{}],\"age\":{},\"jump\":{JUMP}}}", rows.join(","), now.saturating_sub(*t1))
}

/// Liste aus KDF (`best_orders`): letzter Versuch, letzte gute Liste samt Zeit, Meldung.
#[derive(Default, Clone)]
struct Kp {
    tried: u64,
    good_at: u64,
    list: Vec<Pair>,
    msg: String,
}
/// Coin, Zahl der Angebote, LBC-Menge darin
type Pair = (String, usize, f64);
static KP: Mutex<Kp> = Mutex::new(Kp { tried: 0, good_at: 0, list: Vec::new(), msg: String::new() });
const PAIRS: &str = "kdf/pairs.tsv";
/// Eine gute Liste gilt 5 Minuten. Nach einem Fehler oder einer leeren Antwort (KDF startet noch) kommt der nächste Versuch schon nach 15 s.
const PAIRS_OK: u64 = 300;
const PAIRS_RETRY: u64 = 15;
/// In den ersten Minuten nach dem Start kennt KDF erst einen Teil der Angebote: öfter fragen und eine längere Liste behalten.
const WARM: u64 = 600;
const PAIRS_WARM: u64 = 30;
/// So lange wird die letzte gute Liste noch gezeigt, wenn KDF gerade nicht antwortet.
const PAIRS_KEEP: u64 = 24 * 3600;

fn warm() -> bool {
    crate::kdf::uptime().is_some_and(|s| s < WARM)
}

fn pairs_due(k: &Kp, now: u64, warm: bool) -> bool {
    now >= k.tried + if k.msg != "ok" { PAIRS_RETRY } else if warm { PAIRS_WARM } else { PAIRS_OK }
}

/// Datei: erste Zeile die Zeit, danach je Zeile Coin, Zahl der Angebote und LBC-Menge.
fn pairs_read(t: &str) -> Option<(u64, Vec<Pair>)> {
    let mut l = t.lines();
    let at = l.next()?.trim().parse().ok()?;
    let v: Vec<Pair> = l
        .filter_map(|x| {
            let mut f = x.split('\t');
            Some((f.next()?.to_string(), f.next()?.trim().parse().ok()?, f.next().and_then(|z| z.trim().parse().ok()).unwrap_or(0.0)))
        })
        .filter(|(c, _, _)| (2..=16).contains(&c.len()) && c.chars().all(|z| z.is_ascii_alphanumeric()))
        .collect();
    (!v.is_empty()).then_some((at, v))
}

fn pairs_result(k: &mut Kp, now: u64, warm: bool, r: Result<Vec<Pair>, String>) {
    match r {
        Ok(v) if v.is_empty() => k.msg = "KDF meldet noch keine Angebote gegen LBC".into(),
        // noch nicht alles beisammen: die längere Liste von vorhin ist die bessere
        Ok(v) if warm && v.len() < k.list.len() && k.good_at + PAIRS_KEEP > now => k.msg = "ok".into(),
        Ok(v) => {
            k.msg = "ok".into();
            k.good_at = now;
            k.list = v;
        }
        Err(e) => k.msg = e,
    }
}

fn refresh_kdf_pairs() {
    let now = now_s();
    {
        let mut g = KP.lock().unwrap_or_else(|e| e.into_inner());
        if g.tried == 0 && g.list.is_empty() {
            if let Some((at, v)) = std::fs::read_to_string(PAIRS).ok().and_then(|t| pairs_read(&t)) {
                g.good_at = at;
                g.list = v;
            }
        }
        if !pairs_due(&g, now, warm()) {
            return;
        }
        g.tried = now;
    }
    let r = crate::kdf::best_pair_counts();
    let mut g = KP.lock().unwrap_or_else(|e| e.into_inner());
    pairs_result(&mut g, now_s(), warm(), r);
    if g.msg == "ok" {
        let t = g.list.iter().map(|(c, n, l)| format!("{c}\t{n}\t{l:.2}\n")).collect::<String>();
        let _ = std::fs::create_dir_all("kdf");
        let _ = std::fs::write(PAIRS, format!("{}\n{t}", g.good_at));
    }
}

/// Eigene Messung: die Partner mit den meisten offenen Angeboten, aus den stündlichen Trend-Dateien (ohne Fremddienst).
/// Zeile: (Coin, Angebote, Preisänderung % in 24 h, Ausschlag).
pub fn own_rows(now: u64, partners: &[String]) -> Vec<(String, usize, Option<f64>, bool)> {
    let mut out = Vec::new();
    for c in partners {
        let t = std::fs::read_to_string(format!("kdf/trend_{c}.tsv")).unwrap_or_default();
        // (Zeit, Mitte, Angebote) nur aus vollständigen Messpunkten der letzten 24 Stunden
        let mut v: Vec<(u64, f64, usize)> = Vec::new();
        for l in t.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() < 7 {
                continue;
            }
            let (Ok(ts), Ok(b), Ok(a)) = (f[0].parse::<u64>(), f[1].parse::<f64>(), f[2].parse::<f64>()) else { continue };
            if ts + 86_400 < now || !(b > 0.0 && a > 0.0) {
                continue;
            }
            let n = f[5].parse::<usize>().unwrap_or(0) + f[6].parse::<usize>().unwrap_or(0);
            v.push((ts, (a + b) / 2.0, n));
        }
        let Some(last) = v.last() else { continue };
        if last.0 + 3 * 3600 < now {
            continue; // lange nicht gemessen
        }
        let chg = (v.len() >= 2).then(|| (last.1 / v[0].1 - 1.0) * 100.0);
        let jump = v.windows(2).any(|w| (w[1].1 / w[0].1 - 1.0).abs() > JUMP);
        out.push((c.clone(), last.2, chg, jump));
    }
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out
}

pub fn json() -> String {
    // Aktualisieren, falls fällig, ohne die Anfrage aufzuhalten
    std::thread::spawn(refresh_if_due);
    let j = build(&load(), now_s(), &|c| crate::kdf::is_partner(c));
    let off = std::env::var("LBRY_PRICE").map(|v| v.trim().eq_ignore_ascii_case("off")).unwrap_or(false);
    let (at, msg) = STATUS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let st = if off {
        "abgeschaltet (LBRY_PRICE=off)".to_string()
    } else if msg.is_empty() {
        String::new()
    } else {
        format!("{msg} (vor {} s)", now_s().saturating_sub(at))
    };
    std::thread::spawn(refresh_kdf_pairs);
    let tr = own_rows(now_s(), &crate::kdf::partners());
    let k = KP.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let age = now_s().saturating_sub(k.good_at);
    let kp = if age <= PAIRS_KEEP { k.list } else { Vec::new() };
    let item = |c: &str, n: usize, l: Option<f64>| {
        let t = tr.iter().find(|x| x.0 == c);
        let p = crate::kdf::is_partner(c);
        format!(
            "{{\"other\":{},\"offers\":{n},\"lbc\":{},\"chg\":{},\"jump\":{},\"thin\":{},\"partner\":{p},\"can\":{}}}",
            crate::stats::json_str(c),
            l.filter(|x| *x > 0.0).map(|x| format!("{x:.2}")).unwrap_or_else(|| "null".into()),
            t.and_then(|x| x.2).map(|x| format!("{x:.2}")).unwrap_or_else(|| "null".into()),
            t.map(|x| x.3).unwrap_or(false),
            n <= 2,
            !p && !NO_SWAP.contains(&c)
        )
    };
    // Liste aus KDF (alle Coins mit Angeboten gegen LBC, auch fehlende); sonst die eigenen Trend-Dateien
    let own: Vec<String> = if kp.is_empty() { tr.iter().map(|x| item(&x.0, x.1, None)).collect() } else { kp.iter().map(|(c, n, l)| item(c, *n, Some(*l))).collect() };
    // Statustext und Liste als zusätzliche Felder anhängen. `net`: die Liste stammt wirklich aus dem Swap-Netz, `kage`: ihr Alter in Sekunden,
    // `few`: KDF läuft noch mit der kurzen Coin-Datei und lässt deshalb Coins weg
    let net = !kp.is_empty();
    let kage = if net { age.to_string() } else { "null".into() };
    format!("{},\"status\":{},\"kdf\":{},\"net\":{net},\"warm\":{},\"few\":{},\"kage\":{kage},\"own\":[{}]}}", j.trim_end_matches('}'), crate::stats::json_str(&st), crate::stats::json_str(&k.msg), warm(), crate::kdf::knows_all_coins() == Some(false), own.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"[{"exchange_id":"ex1","exchange_name":"Börse A","pair":"LBC/USDT","category":"Spot","outlier":false,"adjusted_volume_24h_share":50.1,"quotes":{"USD":{"price":0.004,"volume_24h":41200.5}},"trust_score":"high","last_updated":"2026-12-21T10:00:00Z"},
{"exchange_id":"ex2","exchange_name":"Börse B","pair":"VAL/LBC","outlier":true,"quotes":{"USD":{"price":0.002,"volume_24h":466}}},
{"exchange_id":"ex3","exchange_name":"X","pair":"BTC/USDT","quotes":{"USD":{"price":1,"volume_24h":5}}},
{"exchange_id":"ex4","exchange_name":"Y","pair":"LBC/BTC","quotes":{"USD":{"price":0,"volume_24h":5}}}]"#;

    #[test]
    fn kdf_liste_bleibt_bei_fehlern_und_fragt_bald_wieder() {
        let mut k = Kp::default();
        assert!(pairs_due(&k, 1000, false));
        k.tried = 1000;
        pairs_result(&mut k, 1001, false, Err("KDF läuft nicht".into()));
        assert!(!pairs_due(&k, 1010, false) && pairs_due(&k, 1015, false)); // Fehler: schnell noch einmal
        pairs_result(&mut k, 1016, false, Ok(Vec::new()));
        assert!(k.list.is_empty() && k.msg != "ok" && pairs_due(&k, 1015, false));
        pairs_result(&mut k, 1020, false, Ok(vec![("RVN".into(), 7, 12.5), ("ZEC".into(), 3, 0.0)]));
        k.tried = 1020;
        assert!(!pairs_due(&k, 1300, false) && pairs_due(&k, 1320, false));
        pairs_result(&mut k, 1330, false, Err("weg".into()));
        assert_eq!((k.list.len(), k.good_at), (2, 1020)); // letzte gute Liste bleibt
        // direkt nach dem KDF-Start: eine kürzere Liste ersetzt die gute nicht, eine längere schon
        pairs_result(&mut k, 1340, true, Ok(vec![("LTC".into(), 1, 5.0)]));
        assert_eq!((k.list.len(), k.msg.as_str(), k.good_at), (2, "ok", 1020));
        k.tried = 1340;
        assert!(!pairs_due(&k, 1369, true) && pairs_due(&k, 1370, true) && !pairs_due(&k, 1370, false));
        assert_eq!(pairs_read("1020\nRVN\t7\t12.50\nZEC\t3\n"), Some((1020, k.list.clone())));
        assert!(pairs_read("").is_none() && pairs_read("5\n").is_none() && pairs_read("5\nA/B\t1\n").is_none());
    }

    #[test]
    fn eigene_messung_ohne_dateien_ist_leer() {
        assert!(own_rows(1_000_000, &["ZZZ".to_string()]).is_empty());
    }

    #[test]
    fn markets_antwort_wird_gelesen() {
        let v = parse(SAMPLE);
        assert_eq!(v.len(), 2); // BTC/USDT hat kein LBC, LBC/BTC hat Preis 0
        assert_eq!(v[0].pair, "LBC/USDT");
        assert_eq!(v[0].ex, "Börse A");
        assert!(v[1].outlier);
        assert_eq!(other_of("VAL/LBC").as_deref(), Some("VAL"));
        assert_eq!(other_of("LBC/BTC").as_deref(), Some("BTC"));
        assert!(other_of("ETH/BTC").is_none());
    }

    #[test]
    fn ausschlag_duenn_und_knopf() {
        let mk = |p: &str, price: f64, vol: f64| Mk { pair: p.into(), ex: "A".into(), price, vol, outlier: false };
        let snaps: Vec<Snap> = vec![
            (1000, vec![mk("LBC/VAL", 1.0, 500.0), mk("LBC/BTC", 1.0, 90_000.0), mk("LBC/USDT", 1.0, 5000.0)]),
            (4600, vec![mk("LBC/VAL", 2.12, 500.0), mk("LBC/BTC", 1.02, 90_000.0), mk("LBC/USDT", 1.0, 5000.0)]),
        ];
        let j = build(&snaps, 4700, &|c| c == "BTC");
        let p = crate::hub::parse_json(&j).unwrap();
        let crate::hub::Json::Arr(rows) = p.get("rows").unwrap() else { panic!() };
        assert_eq!(rows.len(), 3);
        let val = &rows[0];
        assert!(matches!(val.get("jump"), Some(crate::hub::Json::Bool(true))));
        assert!(matches!(val.get("thin"), Some(crate::hub::Json::Bool(true))));
        assert!(matches!(val.get("can"), Some(crate::hub::Json::Bool(true))));
        assert!((val.get("chg").and_then(|c| c.as_f64()).unwrap() - 112.0).abs() < 0.1);
        let btc = &rows[1];
        assert!(matches!(btc.get("jump"), Some(crate::hub::Json::Bool(false))));
        assert!(matches!(btc.get("partner"), Some(crate::hub::Json::Bool(true))));
        assert!(matches!(btc.get("can"), Some(crate::hub::Json::Bool(false))));
        let usdt = &rows[2];
        assert!(matches!(usdt.get("can"), Some(crate::hub::Json::Bool(false)))); // Stable-Coin: nicht über Swaps
        assert!(build(&[], 1, &|_| false).contains("\"rows\":[]"));
        assert!(crate::hub::parse_json(&json()).is_ok());
    }
}
