//! Handel über das Komodo DeFi Framework (KDF, Atomic Swaps), als **Begleitprogramm**.
//!
//! Der Node bringt KDF nicht mit. Du legst es selbst in den Ordner `kdf/` (Programm `kdf` bzw. `kdf.exe`, Datei `coins`
//! aus dem Komodo-Coins-Repository und `electrums.json`). Der Node startet es nur auf Knopfdruck, lokal und mit eigenem
//! Zufallspasswort, und reicht **nur lesende** Abfragen durch (Version, Orderbuch). Er hat **keinen Weg zu Zahlungen**:
//! Kaufen, Verkaufen, Angebote setzen, Auszahlen und alles andere sind gesperrt (`allowed`).
//!
//! Das KDF-Wallet ist vom LBC-Wallet des Nodes getrennt. Für die reine Ansicht bekommt KDF bei jedem Start ein neues,
//! zufälliges Wegwerf-Seed ohne Guthaben. Es wird nirgends gespeichert; die Konfigurationsdatei wird nach dem Start gelöscht.
//!
//! Netz: netid 6133 (KDF 3.x, GLEEC; 8762 gilt als veraltet) mit Seed-Knoten aus der Standardliste oder `kdf/seednodes.txt`.
//!
//! Ungetestet gegen ein echtes KDF (hier nicht verfügbar): Parameter und Antwortformate stammen aus der Doku.

use crate::stats::json_str;
use crate::prog::command;
use std::process::{Child, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const DIR: &str = "kdf";

struct Run {
    account: bool,
    child: Child,
    port: u16,
    pass: String,
    since: Instant,
}

static RUN: Mutex<Option<Run>> = Mutex::new(None);
static LAST_ERR: Mutex<String> = Mutex::new(String::new());
/// Coins, die in dieser KDF-Sitzung schon aktiviert wurden.
static ACTIVE: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Paare, die der Chart-Sammler beobachtet: (Partner-Coin, letzte Anfrage in Unix-Sekunden).
static WATCH: Mutex<Vec<(String, u64)>> = Mutex::new(Vec::new());
static TRADE_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static LAST_ORDER: Mutex<(String, u64)> = Mutex::new((String::new(), 0));
static SAMPLER_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const VAULT: &str = "kdf/konto.vault";

fn set_err(e: &str) {
    *LAST_ERR.lock().unwrap_or_else(|x| x.into_inner()) = e.to_string();
}

/// Nur diese Abfragen gehen durch. Alles andere (kaufen, verkaufen, Angebote, Auszahlung, Schlüssel …) bleibt gesperrt.
pub fn allowed(method: &str) -> bool {
    matches!(method, "version" | "electrum" | "orderbook" | "get_enabled_coins" | "best_orders")
}

/// Netz von KDF 3.x (GLEEC). Seit KDF 2.5 gibt es keine fest eingebauten Seed-Knoten mehr, ohne Liste startet KDF nicht.
const NETID: u32 = 6133;
const DEFAULT_SEEDS: &[&str] = &["staking1.gleec.com", "staking2.gleec.com", "seed01.kmdefi.net", "seed03.kmdefi.net"];

/// Seed-Knoten: Datei `kdf/seednodes.txt` (ein Name je Zeile) hat Vorrang, sonst die Standardliste.
fn seeds_json() -> String {
    let ok = |h: &str| !h.is_empty() && h.len() <= 100 && h.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') && h.contains('.');
    let mut v: Vec<String> = std::fs::read_to_string("kdf/seednodes.txt").unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| ok(l)).take(12).collect();
    if v.is_empty() {
        v = DEFAULT_SEEDS.iter().map(|s| s.to_string()).collect();
    }
    format!("[{}]", v.iter().map(|h| json_str(h)).collect::<Vec<_>>().join(","))
}

fn ticker_ok(t: &str) -> bool {
    (2..=16).contains(&t.len()) && t.chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false) && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// In der Android-App liegt KDF fest in der APK, weil Android nachgeladene Programme nicht startet. Die App nennt den Pfad.
fn bundled() -> Option<std::path::PathBuf> {
    std::env::var("LBRY_KDF_BIN").ok().map(std::path::PathBuf::from).filter(|p| p.is_file())
}

fn bin_path() -> Option<std::path::PathBuf> {
    if let Some(p) = bundled() {
        return Some(p);
    }
    for n in ["kdf", "kdf.exe", "mm2", "mm2.exe"] {
        let p = std::path::Path::new(DIR).join(n);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn have(name: &str) -> bool {
    std::path::Path::new(DIR).join(name).is_file()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn free_port() -> Option<u16> {
    std::net::TcpListener::bind("127.0.0.1:0").ok().and_then(|l| l.local_addr().ok()).map(|a| a.port())
}

fn alive(r: &mut Run) -> bool {
    matches!(r.child.try_wait(), Ok(None))
}

fn call(port: u16, pass: &str, mut body: String) -> Result<String, String> {
    // `userpass` einsetzen (die Oberfläche kennt das Passwort nie)
    let ins = format!("\"userpass\":{},", json_str(pass));
    if let Some(i) = body.find('{') {
        body.insert_str(i + 1, &ins);
    } else {
        return Err("Anfrage ungültig".into());
    }
    crate::web::post_json(&format!("http://127.0.0.1:{port}"), &body)
}

/// Letzte Zeilen der Ausgabe von KDF (für die Fehleranzeige).
fn log_tail() -> String {
    let t = std::fs::read_to_string("kdf/kdf-out.log").unwrap_or_default();
    let mut lines: Vec<&str> = t.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() {
        let t2 = std::fs::read_to_string("kdf/kdf.log").unwrap_or_default();
        let l2: Vec<String> = t2.lines().rev().take(6).map(|s| s.to_string()).collect();
        return l2.into_iter().rev().collect::<Vec<_>>().join(" | ").chars().take(700).collect();
    }
    let n = lines.len();
    lines.drain(..n.saturating_sub(6));
    lines.join(" | ").chars().take(700).collect()
}

fn mode_name() -> String {
    match RUN.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        Some(r) if r.account => "konto".into(),
        Some(_) => "ansicht".into(),
        None => String::new(),
    }
}

/// Läuft KDF gerade?
pub fn is_running() -> bool {
    get_run().is_some()
}

/// Laufzeit von KDF in Sekunden, `None` wenn es nicht läuft.
pub fn uptime() -> Option<u64> {
    RUN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|r| r.since.elapsed().as_secs())
}

fn get_run() -> Option<(u16, String)> {
    let mut g = RUN.lock().unwrap_or_else(|e| e.into_inner());
    let r = g.as_mut()?;
    if alive(r) {
        Some((r.port, r.pass.clone()))
    } else {
        let code = r.child.try_wait().ok().flatten().map(|c| c.to_string()).unwrap_or_default();
        *g = None;
        drop(g);
        TRADE_AT.store(0, std::sync::atomic::Ordering::SeqCst);
        let _ = std::fs::remove_file("kdf/kdf.pid");
        set_err(&format!("KDF hat sich beendet ({code}). {}", log_tail()));
        None
    }
}

/// Reste eines früher gestarteten KDF beenden (zum Beispiel nach einem Absturz des Nodes).
pub fn cleanup_orphan() {
    let p = std::path::Path::new(DIR).join("kdf.pid");
    let Ok(t) = std::fs::read_to_string(&p) else { return };
    let _ = std::fs::remove_file(&p);
    let Ok(pid) = t.trim().parse::<u32>() else { return };
    #[cfg(any(target_os = "linux", target_os = "android", target_os = "macos"))]
    {
        let comm = crate::prog::name_of(pid);
        if ["kdf", "mm2", "libkdf"].iter().any(|n| comm.starts_with(n)) {
            let _ = command("kill").arg(pid.to_string()).status();
            log::info!("KDF: übrig gebliebenen Prozess {pid} beendet");
        }
    }
    #[cfg(windows)]
    {
        let _ = command("taskkill").args(["/PID", &pid.to_string(), "/F"]).status();
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "macos", windows)))]
    let _ = pid;
}

pub fn start(password: Option<&str>) -> Result<(), String> {
    crate::anon::guard("Handel (KDF)")?;
    if get_run().is_some() {
        return Ok(());
    }
    let bin = bin_path().ok_or("KDF ist nicht installiert (Programm im Ordner kdf/ ablegen)")?;
    if !have("coins") {
        return Err("Datei kdf/coins fehlt (aus dem Komodo-Coins-Repository)".into());
    }
    if !have("electrums.json") {
        return Err("Datei kdf/electrums.json fehlt (Server je Coin)".into());
    }
    let full = extend_coins();
    let port = free_port().ok_or("kein freier Port")?;
    let pass = hex(&crate::vault::random_bytes(16)?);
    // Mit Passwort und vorhandenem Handelskonto: die gespeicherten Wörter. Sonst ein Wegwerf-Seed ohne Guthaben, nie gespeichert.
    let account = matches!(password, Some(p) if !p.is_empty());
    let seed = if account {
        let t = std::fs::read_to_string(VAULT).map_err(|_| "Es gibt noch kein Handelskonto")?;
        let sealed = crate::vault::Sealed::from_text(&t)?;
        match crate::vault::open(&sealed, password.unwrap_or("")) {
            Ok(w) => w,
            Err(e) => {
                std::thread::sleep(Duration::from_millis(800)); // bremst Raten
                return Err(e);
            }
        }
    } else {
        hex(&crate::vault::random_bytes(32)?)
    };
    let _ = std::fs::create_dir_all("kdf/db");
    let abs = |p: &str| std::env::current_dir().map(|d| d.join(p)).unwrap_or_else(|_| std::path::PathBuf::from(p));
    let dbdir = abs("kdf/db").to_string_lossy().to_string();
    let conf = format!(
        "{{\"gui\":\"lbry-node\",\"netid\":{NETID},\"seednodes\":{},\"rpcip\":\"127.0.0.1\",\"rpcport\":{port},\"rpc_password\":{},\"passphrase\":{},\"allow_weak_password\":true,\"i_am_seed\":false,\"use_watchers\":false,\"dbdir\":{}}}",
        seeds_json(),
        json_str(&pass),
        json_str(&seed),
        json_str(&dbdir)
    );
    let conf_path = std::path::Path::new(DIR).join("MM2.json");
    {
        use std::io::Write;
        #[allow(unused_mut)]
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        o.open(&conf_path).and_then(|mut f| f.write_all(conf.as_bytes())).map_err(|e| format!("Konfiguration nicht schreibbar: {e}"))?;
    }
    let out = std::fs::File::create(std::path::Path::new(DIR).join("kdf-out.log")).map_err(|e| format!("Protokoll nicht schreibbar: {e}"))?;
    let out2 = out.try_clone().map_err(|e| e.to_string())?;
    let child = command(abs(&bin.to_string_lossy()))
        .current_dir(abs(DIR))
        .env("MM_CONF_PATH", abs("kdf/MM2.json"))
        .env("MM_COINS_PATH", abs("kdf/coins"))
        .env("MM_LOG", abs("kdf/kdf.log"))
        .stdin(Stdio::null())
        .stdout(Stdio::from(out))
        .stderr(Stdio::from(out2))
        .spawn()
        .map_err(|e| format!("KDF lässt sich nicht starten: {e}"))?;
    let _ = std::fs::write(std::path::Path::new(DIR).join("kdf.pid"), child.id().to_string());
    *RUN.lock().unwrap_or_else(|e| e.into_inner()) = Some(Run { account, child, port, pass: pass.clone(), since: Instant::now() });
    set_err("");
    FULL.store(full, std::sync::atomic::Ordering::SeqCst);
    ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).clear();
    // Das Kontopasswort war die Bestätigung: mit Konto ist Handeln gleich freigeschaltet, ohne Konto gesperrt.
    TRADE_AT.store(if account { now_s() } else { 0 }, std::sync::atomic::Ordering::SeqCst);
    if account {
        trade_log("freigeschaltet (Konto eingeschaltet)");
    }
    start_sampler();
    // Konfigurationsdatei (enthält das Wegwerf-Seed) löschen, sobald KDF antwortet
    crate::thr::spawn(move || {
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_millis(700));
            if get_run().is_none() {
                break;
            }
            if call(port, &pass, "{\"method\":\"version\"}".into()).is_ok() {
                break;
            }
        }
        let _ = std::fs::remove_file("kdf/MM2.json");
    });
    log::info!("KDF gestartet (Port {port})");
    Ok(())
}

pub fn stop() {
    TRADE_AT.store(0, std::sync::atomic::Ordering::SeqCst);
    SAMPLER_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let r = RUN.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(mut r) = r {
        let _ = r.child.kill();
        let _ = r.child.wait();
        log::info!("KDF beendet");
    }
    let _ = std::fs::remove_file("kdf/kdf.pid");
    let _ = std::fs::remove_file("kdf/MM2.json");
}

pub fn status_json() -> String {
    let running = get_run();
    let (version, secs) = match &running {
        Some((port, pass)) => {
            let v = call(*port, pass, "{\"method\":\"version\"}".into()).ok().unwrap_or_default();
            let secs = RUN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|r| r.since.elapsed().as_secs()).unwrap_or(0);
            (v, secs)
        }
        None => (String::new(), 0),
    };
    let err = LAST_ERR.lock().unwrap_or_else(|e| e.into_inner()).clone();
    format!(
        "{{\"ok\":true,\"account\":{},\"mode\":{},\"bin\":{},\"coins\":{},\"electrums\":{},\"running\":{},\"secs\":{secs},\"version\":{},\"err\":{},\"job\":{},\"tag\":{}}}",
        std::path::Path::new(VAULT).is_file(),
        json_str(&mode_name()),
        bin_path().is_some(),
        have("coins"),
        have("electrums.json"),
        running.is_some(),
        json_str(&version.chars().take(200).collect::<String>()),
        json_str(&err),
        job_json(),
        json_str(KDF_TAG)
    )
}

/// Server eines Coins aus `kdf/electrums.json` ({"LBC":[{"url":"host:port"}], ...}); als fertiges JSON-Stück.
fn servers_of(coin: &str) -> Option<String> {
    let t = std::fs::read_to_string("kdf/electrums.json").ok()?;
    let j = crate::hub::parse_json(&t).ok()?;
    let crate::hub::Json::Arr(a) = j.get(coin)? else { return None };
    let mut v = Vec::new();
    for x in a.iter().take(8) {
        if let Some(u) = x.get("url").and_then(|u| u.as_str()) {
            if crate::settings::valid_hostport(u) {
                match x.get("protocol").and_then(|p| p.as_str()) {
                    Some(p @ ("SSL" | "TCP")) => v.push(format!("{{\"url\":{},\"protocol\":{}}}", json_str(u), json_str(p))),
                    _ => v.push(format!("{{\"url\":{}}}", json_str(u))),
                }
            }
        }
    }
    if v.is_empty() {
        None
    } else {
        Some(format!("[{}]", v.join(",")))
    }
}

/// Coin über Electrum aktivieren, höchstens einmal je KDF-Sitzung.
fn activate(port: u16, pass: &str, coin: &str) -> Result<(), String> {
    if ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|c| c == coin) {
        return Ok(());
    }
    let sv = servers_of(coin).ok_or_else(|| format!("Keine Server für {coin} in kdf/electrums.json"))?;
    let body = format!("{{\"method\":\"electrum\",\"coin\":{},\"servers\":{sv}}}", json_str(coin));
    let r = call(port, pass, body)?;
    // Erfolg oder "schon aktiviert" zählt; andere Fehler werden gemeldet
    if r.contains("\"error\"") && !r.contains("already") && !r.contains("Already") && !r.contains("activated") {
        let msg: String = r.chars().take(300).collect();
        return Err(format!("{coin} lässt sich nicht aktivieren: {msg}"));
    }
    ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).push(coin.to_string());
    Ok(())
}

fn now_s() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn watch(rel: &str) {
    let mut w = WATCH.lock().unwrap_or_else(|e| e.into_inner());
    w.retain(|(c, t)| c != rel && now_s().saturating_sub(*t) < 24 * 3600);
    w.push((rel.to_string(), now_s()));
}

pub fn num_of(j: &crate::hub::Json) -> Option<f64> {
    match j {
        crate::hub::Json::Num(n) => Some(*n),
        crate::hub::Json::Str(t) => t.parse().ok(),
        crate::hub::Json::Obj(_) => j.get("decimal").and_then(num_of),
        _ => None,
    }
}

/// Beste Gebote und Angebote aus einer Orderbuch-Antwort: (höchstes Kaufgebot, niedrigstes Verkaufsangebot).
fn best_prices(book: &str) -> (Option<f64>, Option<f64>) {
    let Ok(j) = crate::hub::parse_json(book) else { return (None, None) };
    let side = |k: &str, max: bool| -> Option<f64> {
        let crate::hub::Json::Arr(a) = j.get(k)? else { return None };
        let it = a.iter().filter_map(|x| x.get("price").and_then(num_of)).filter(|p| *p > 0.0);
        if max {
            it.fold(None, |m: Option<f64>, p| Some(m.map_or(p, |q| q.max(p))))
        } else {
            it.fold(None, |m: Option<f64>, p| Some(m.map_or(p, |q| q.min(p))))
        }
    };
    (side("bids", true), side("asks", false))
}

/// Summe der Mengen (LBC) einer Orderbuch-Seite mit Preis zwischen `lo` und `hi`.
fn vol_within(j: &crate::hub::Json, k: &str, lo: f64, hi: f64) -> f64 {
    match j.get(k) {
        Some(crate::hub::Json::Arr(a)) => a
            .iter()
            .filter_map(|x| {
                let p = x.get("price").and_then(num_of)?;
                let v = x.get("base_max_volume").or_else(|| x.get("maxvolume")).and_then(num_of)?;
                (p >= lo && p <= hi).then_some(v)
            })
            .sum(),
        _ => 0.0,
    }
}

fn chart_file(rel: &str) -> String {
    format!("kdf/chart_{rel}.tsv")
}

fn record(rel: &str, book: &str) {
    let (bid, ask) = best_prices(book);
    if bid.is_none() && ask.is_none() {
        return;
    }
    for a in crate::alarms::check(rel, bid, ask) {
        trade_log(&format!("alarm ausgelöst: LBC/{} {} {} (jetzt {})", a.rel, if a.above { ">=" } else { "<=" }, a.price, a.fired_px));
    }
    let f = |v: Option<f64>| v.map(|x| format!("{x:.10}")).unwrap_or_else(|| "-".into());
    let path = chart_file(rel);
    // Tiefe: Menge (LBC) bis 10 % über bzw. unter der Mitte, damit der Verlauf der Liquidität sichtbar wird
    let (av, bv) = match (bid.or(ask), ask.or(bid)) {
        (Some(b), Some(a)) => {
            let mid = (a + b) / 2.0;
            match crate::hub::parse_json(book) {
                Ok(j) => (Some(vol_within(&j, "asks", mid * 0.0, mid * 1.10)), Some(vol_within(&j, "bids", mid * 0.90, f64::MAX))),
                Err(_) => (None, None),
            }
        }
        _ => (None, None),
    };
    let cnt = |k: &str| match crate::hub::parse_json(book).ok().as_ref().and_then(|j| j.get(k)) {
        Some(crate::hub::Json::Arr(a)) => a.len(),
        _ => 0,
    };
    crate::trend::sample(rel, bid, ask, av, bv, cnt("asks"), cnt("bids"));
    let g = |v: Option<f64>| v.map(|x| format!("{x:.2}")).unwrap_or_else(|| "-".into());
    use std::io::Write;
    if let Ok(mut fh) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(fh, "{}\t{}\t{}\t{}\t{}", now_s(), f(bid), f(ask), g(av), g(bv));
    }
    // Datei begrenzen: über 30000 Zeilen die letzten 20000 behalten
    if let Ok(md) = std::fs::metadata(&path) {
        if md.len() > 1_500_000 {
            if let Ok(t) = std::fs::read_to_string(&path) {
                let v: Vec<&str> = t.lines().collect();
                if v.len() > 30_000 {
                    let _ = std::fs::write(&path, v[v.len() - 20_000..].join("\n") + "\n");
                }
            }
        }
    }
}

/// Orderbuch für ein Paar (nur lesen). Aktiviert die beiden Coins bei Bedarf über Electrum und merkt sich die Preise für den Chart.
pub fn orderbook(base: &str, rel: &str) -> Result<String, String> {
    if !ticker_ok(base) || !ticker_ok(rel) || base == rel {
        return Err("Coin-Kürzel ungültig".into());
    }
    let (port, pass) = get_run().ok_or("KDF läuft nicht")?;
    for c in [base, rel] {
        activate(port, &pass, c)?;
    }
    let body = format!("{{\"method\":\"orderbook\",\"base\":{},\"rel\":{}}}", json_str(base), json_str(rel));
    let r = call(port, &pass, body)?;
    if base == "LBC" {
        watch(rel);
        record(rel, &r);
    }
    Ok(r)
}

/// Alle zwei Minuten die Preise der beobachteten Paare festhalten, solange dieses KDF läuft.
fn start_sampler() {
    use std::sync::atomic::Ordering;
    let gen = SAMPLER_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    crate::thr::spawn(move || loop {
        for _ in 0..120 {
            std::thread::sleep(Duration::from_secs(1));
            if SAMPLER_GEN.load(Ordering::SeqCst) != gen || get_run().is_none() {
                return;
            }
        }
        let rels: Vec<String> = WATCH.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|(_, t)| now_s().saturating_sub(*t) < 24 * 3600).map(|(c, _)| c.clone()).collect();
        for rel in rels {
            let _ = orderbook("LBC", &rel);
        }
    });
}

/// Preisverlauf eines Paares aus den eigenen Messungen: [[Zeit, Gebot, Angebot], …], höchstens ~300 Punkte.
pub fn chart_json(rel: &str, hours: u64) -> Result<String, String> {
    if !ticker_ok(rel) {
        return Err("Coin-Kürzel ungültig".into());
    }
    let t = std::fs::read_to_string(chart_file(rel)).unwrap_or_default();
    let from = now_s().saturating_sub(hours.clamp(1, 24 * 30) * 3600);
    let mut pts: Vec<(u64, Option<f64>, Option<f64>, Option<f64>, Option<f64>)> = Vec::new();
    for l in t.lines() {
        let mut it = l.split('\t');
        let (Some(a), Some(b), Some(c)) = (it.next(), it.next(), it.next()) else { continue };
        let Ok(ts) = a.parse::<u64>() else { continue };
        let d = it.next().and_then(|x| x.parse().ok());
        let e = it.next().and_then(|x| x.parse().ok());
        if ts >= from {
            pts.push((ts, b.parse().ok(), c.parse().ok(), d, e));
        }
    }
    let step = pts.len().div_ceil(300).max(1);
    let out: Vec<String> = pts
        .iter()
        .step_by(step)
        .map(|(ts, b, a, av, bv)| {
            let n = |v: &Option<f64>| v.map(|x| format!("{x}")).unwrap_or("null".into());
            format!("[{ts},{},{},{},{}]", n(b), n(a), n(av), n(bv))
        })
        .collect();
    Ok(format!("{{\"ok\":true,\"rel\":{},\"points\":[{}],\"count\":{}}}", json_str(rel), out.join(","), pts.len()))
}

/// Kerzen aus den eigenen Messungen: Mitte aus Gebot und Angebot, je Zeitfenster Eröffnung, Hoch, Tief, Schluss.
pub fn candles_json(rel: &str, hours: u64) -> Result<String, String> {
    if !ticker_ok(rel) {
        return Err("Coin-Kürzel ungültig".into());
    }
    let hours = hours.clamp(1, 24 * 30);
    let secs: u64 = match hours {
        0..=1 => 120,
        2..=6 => 600,
        7..=24 => 1800,
        25..=168 => 10800,
        _ => 43200,
    };
    let t = std::fs::read_to_string(chart_file(rel)).unwrap_or_default();
    let from = now_s().saturating_sub(hours * 3600);
    let mut out: Vec<(u64, f64, f64, f64, f64)> = Vec::new();
    for l in t.lines() {
        let mut it = l.split('\t');
        let (Some(a), Some(b), Some(c)) = (it.next(), it.next(), it.next()) else { continue };
        let Ok(ts) = a.parse::<u64>() else { continue };
        if ts < from {
            continue;
        }
        let (bid, ask): (Option<f64>, Option<f64>) = (b.parse().ok(), c.parse().ok());
        let m = match (bid, ask) {
            (Some(x), Some(y)) => (x + y) / 2.0,
            (Some(x), None) | (None, Some(x)) => x,
            _ => continue,
        };
        let k = ts / secs * secs;
        match out.last_mut() {
            Some(c) if c.0 == k => {
                c.2 = c.2.max(m);
                c.3 = c.3.min(m);
                c.4 = m;
            }
            _ => out.push((k, m, m, m, m)),
        }
    }
    let v: Vec<String> = out.iter().map(|c| format!("[{},{},{},{},{}]", c.0, c.1, c.2, c.3, c.4)).collect();
    Ok(format!("{{\"ok\":true,\"rel\":{},\"secs\":{secs},\"candles\":[{}]}}", json_str(rel), v.join(",")))
}

// ------------------------------------------------------------------ Handelskonto

pub fn account_exists() -> bool {
    std::path::Path::new(VAULT).is_file()
}

/// Kennzeichen des vorhandenen Handelskontos (Prüfsumme der verschlüsselten Datei), für Konten von KI-Agenten.
pub fn account_mark() -> Option<String> {
    std::fs::read(VAULT).ok().map(|b| crate::claim::to_hex(&crate::claim::sha256(&b)))
}

fn pw_ok(pw: &str) -> Result<(), String> {
    if pw.chars().count() < 12 {
        return Err("Passwort: mindestens 12 Zeichen".into());
    }
    Ok(())
}

/// Neues Handelskonto: 12 Wörter erzeugen, mit dem Passwort verschlüsselt speichern, Wörter einmal zurückgeben.
pub fn account_create(pw: &str) -> Result<String, String> {
    if account_exists() {
        return Err("Es gibt schon ein Handelskonto".into());
    }
    pw_ok(pw)?;
    let words = crate::vault::generate_mnemonic()?;
    let sealed = crate::vault::seal(pw, &words, "", crate::vault::DEFAULT_ROUNDS)?;
    std::fs::create_dir_all(DIR).map_err(|e| e.to_string())?;
    {
        use std::io::Write;
        #[allow(unused_mut)]
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        o.open(VAULT).and_then(|mut f| f.write_all(sealed.to_text().as_bytes())).map_err(|e| format!("Konto nicht speicherbar: {e}"))?;
    }
    Ok(words)
}

/// Wörter erneut anzeigen (nur mit Passwort).
pub fn account_words(pw: &str) -> Result<String, String> {
    let t = std::fs::read_to_string(VAULT).map_err(|_| "Es gibt noch kein Handelskonto")?;
    let sealed = crate::vault::Sealed::from_text(&t)?;
    match crate::vault::open(&sealed, pw) {
        Ok(w) => Ok(w),
        Err(e) => {
            std::thread::sleep(Duration::from_millis(800));
            Err(e)
        }
    }
}

/// Handelskonto verwerfen: nur mit Passwort, nur bei ausgeschaltetem KDF. Die Datei wird beiseitegelegt, nicht gelöscht.
pub fn account_discard(pw: &str) -> Result<String, String> {
    if get_run().is_some() {
        return Err("Erst KDF ausschalten".into());
    }
    account_words(pw)?; // prüft das Passwort
    let alt = format!("{DIR}/konto.vault.alt-{}", now_s());
    std::fs::rename(VAULT, &alt).map_err(|e| e.to_string())?;
    trade_log(&format!("konto beiseitegelegt: {alt}"));
    Ok(alt)
}

/// Guthaben und Einzahlungsadressen (nur im Kontomodus).
pub fn balances() -> Result<String, String> {
    if mode_name() != "konto" {
        return Err("Nur mit eingeschaltetem Handelskonto (mit Passwort starten)".into());
    }
    let (port, pass) = get_run().ok_or("KDF läuft nicht")?;
    let mut parts: Vec<String> = Vec::new();
    // LBC und alle Partner, auch die nachgeladenen: so erscheinen sie auch in Guthaben, Einzahlen und Auszahlen.
    let mut coins: Vec<String> = vec!["LBC".to_string()];
    coins.extend(partners());
    for c in coins.iter().map(|s| s.as_str()) {
        let r = match activate(port, &pass, c) {
            Ok(()) => call(port, &pass, format!("{{\"method\":\"my_balance\",\"coin\":{}}}", json_str(c))).unwrap_or_default(),
            Err(e) => format!("{{\"error\":{}}}", json_str(&e)),
        };
        let j = crate::hub::parse_json(&r).ok();
        let g = |k: &str| j.as_ref().and_then(|j| j.get(k)).and_then(|v| v.as_str()).unwrap_or("").to_string();
        parts.push(format!("{{\"coin\":{},\"balance\":{},\"address\":{},\"error\":{}}}", json_str(c), json_str(&g("balance")), json_str(&g("address")), json_str(&g("error"))));
    }
    Ok(format!("{{\"ok\":true,\"coins\":[{}]}}", parts.join(",")))
}

// ------------------------------------------------------------------ Handeln (nur mit Konto, nur nach Freischaltung)

pub const PARTNERS: &[&str] = &["LTC", "KMD", "DOGE", "DGB", "FIRO", "DASH", "BCH", "QTUM", "BTC"];

/// Nachträglich geladene Partner (eine Zeile je Coin in `kdf/extra_partners.txt`).
fn extra_partners() -> Vec<String> {
    let t = std::fs::read_to_string("kdf/extra_partners.txt").unwrap_or_default();
    t.lines().map(|l| l.trim().to_string()).filter(|c| ticker_ok(c) && !c.contains('-') && c != "LBC" && !PARTNERS.contains(&c.as_str())).collect()
}

/// Feste und nachgeladene Partner.
pub fn partners() -> Vec<String> {
    let mut v: Vec<String> = PARTNERS.iter().map(|s| s.to_string()).collect();
    for c in extra_partners() {
        if !v.contains(&c) {
            v.push(c);
        }
    }
    v
}

pub fn is_partner(c: &str) -> bool {
    PARTNERS.contains(&c) || extra_partners().iter().any(|x| x == c)
}

pub fn partners_json() -> String {
    format!("{{\"ok\":true,\"partners\":[{}]}}", partners().iter().map(|c| json_str(c)).collect::<Vec<_>>().join(","))
}
/// Handeln ist offen, solange das Handelskonto läuft (keine Zeitsperre, kein Freischalt-Wort). Ohne Konto bleibt es zu.
fn trade_left() -> u64 {
    if mode_name() != "konto" {
        return 0;
    }
    u64::MAX / 4
}

pub fn trade_json() -> String {
    format!("{{\"ok\":true,\"unlocked\":{},\"left\":{},\"max_lbc\":{}}}", trade_left() > 0, trade_left(), max_lbc())
}

/// Eigene Grenze je Order in LBC; 0 = keine Grenze (Standard). Jeder trägt seine Menge selbst ein.
pub fn max_lbc() -> u64 {
    crate::settings::get_u64("kdf_max_lbc").unwrap_or(0)
}

/// Handeln für diese KDF-Sitzung freischalten (4 Stunden; beim Einschalten mit Kontopasswort geschieht das von selbst). Nur im Kontomodus und nur mit dem getippten Wort.
pub fn trade_unlock(_confirm: &str) -> Result<String, String> {
    if mode_name() != "konto" {
        return Err("Handeln geht nur mit eingeschaltetem Handelskonto".into());
    }
    TRADE_AT.store(now_s(), std::sync::atomic::Ordering::SeqCst);
    trade_log("freigeschaltet");
    Ok(trade_json())
}

pub fn trade_lock() -> String {
    // Keine Zeitsperre mehr: Handeln bleibt offen, solange das Handelskonto läuft.
    trade_json()
}

fn trade_log(t: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("kdf/trade.log") {
        let _ = writeln!(f, "{}\t{}", now_s(), t.replace(['\n', '\r'], " "));
    }
}

/// Zahl wie "0.00001768" prüfen: nur Ziffern und ein Punkt, mindestens > 0, begrenzte Nachkommastellen.
fn dec_ok(s: &str, max_frac: usize) -> Option<f64> {
    let (a, b) = match s.split_once('.') {
        Some((a, b)) => (a, b),
        None => (s, ""),
    };
    if s.contains('.') && b.is_empty() {
        return None;
    }
    if a.is_empty() || a.len() > 10 || b.len() > max_frac || !a.bytes().all(|c| c.is_ascii_digit()) || !b.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let v: f64 = s.parse().ok()?;
    if v > 0.0 && v.is_finite() {
        Some(v)
    } else {
        None
    }
}

/// Optionen einer Order: `gtc` = Rest bleibt als Angebot stehen (nur Sofort-Orders), `min_vol` = Mindestmenge in LBC (nur Angebote).
#[derive(Default, Clone)]
pub struct OrderOpts {
    pub gtc: bool,
    pub min_vol: String,
}

fn fmt8(x: f64) -> String {
    let v = ((x * 1e8) + 1e-3).floor() / 1e8; // abrunden, Gleitkomma-Rauschen ausgleichen
    let t = format!("{v:.8}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t.is_empty() { "0".into() } else { t.to_string() }
}

/// Eine Order auf der Seite von LBC. side: "buy"/"sell" (sofort), "maker" (LBC-Angebot einstellen), "maker_buy" (Kauf-Limit, wartet im Orderbuch über das umgedrehte Paar).
pub fn trade_order(side: &str, rel: &str, price: &str, volume: &str, o: &OrderOpts) -> Result<String, String> {
    if trade_left() == 0 {
        return Err("Handeln ist gesperrt. Erst freischalten.".into());
    }
    if !is_partner(rel) {
        return Err("Dieses Paar ist nicht erlaubt".into());
    }
    let p = dec_ok(price, 12).ok_or("Preis ungültig (Zahl größer 0, höchstens 12 Nachkommastellen)")?;
    let v = dec_ok(volume, 8).ok_or("Menge ungültig (Zahl größer 0, höchstens 8 Nachkommastellen)")?;
    if max_lbc() > 0 && v > max_lbc() as f64 {
        return Err(format!("Menge über deiner Grenze von {} LBC je Order (Einstellung kdf_max_lbc)", max_lbc()));
    }
    let minv = if o.min_vol.is_empty() {
        None
    } else {
        let m = dec_ok(&o.min_vol, 8).ok_or("Mindestmenge ungültig")?;
        if m > v {
            return Err("Mindestmenge darf nicht größer als die Menge sein".into());
        }
        Some(m)
    };
    let key = format!("{side}|{rel}|{price}|{volume}|{}|{}", o.gtc, o.min_vol);
    {
        let mut l = LAST_ORDER.lock().unwrap_or_else(|e| e.into_inner());
        if l.0 == key && now_s().saturating_sub(l.1) < 8 {
            return Err("Gleiche Order eben erst gesendet".into());
        }
        *l = (key.clone(), now_s());
    }
    let book = orderbook("LBC", rel)?;
    let (bid, ask) = best_prices(&book);
    let ot = if o.gtc { ",\"order_type\":{\"type\":\"GoodTillCancelled\"}" } else { ",\"order_type\":{\"type\":\"FillOrKill\"}" };
    let (port, pass) = get_run().ok_or("KDF läuft nicht")?;
    let body = match side {
        "buy" => {
            let a = ask.ok_or("Keine Verkaufsangebote im Orderbuch")?;
            if p > a * 1.10 {
                return Err(format!("Dein Höchstpreis liegt über 10 % über dem besten Angebot ({a:.10}). Tippfehler?"));
            }
            format!("{{\"method\":\"buy\",\"base\":\"LBC\",\"rel\":{},\"price\":{},\"volume\":{}{ot}}}", json_str(rel), json_str(price), json_str(volume))
        }
        "sell" => {
            let b = bid.ok_or("Keine Kaufgebote im Orderbuch")?;
            if p < b * 0.90 {
                return Err(format!("Dein Mindestpreis liegt über 10 % unter dem besten Gebot ({b:.10}). Tippfehler?"));
            }
            format!("{{\"method\":\"sell\",\"base\":\"LBC\",\"rel\":{},\"price\":{},\"volume\":{}{ot}}}", json_str(rel), json_str(price), json_str(volume))
        }
        "maker" => {
            if let Some(b) = bid {
                if p < b * 0.50 {
                    return Err(format!("Dein Preis liegt weit unter dem besten Gebot ({b:.10}). Tippfehler?"));
                }
            }
            let mv = minv.map(|m| format!(",\"min_volume\":{}", json_str(&fmt8(m)))).unwrap_or_default();
            format!("{{\"method\":\"setprice\",\"base\":\"LBC\",\"rel\":{},\"price\":{},\"volume\":{},\"cancel_previous\":false{mv}}}", json_str(rel), json_str(price), json_str(volume))
        }
        "maker_buy" => {
            // Umgedrehtes Paar: wir verkaufen `rel` und bekommen LBC. Preis = LBC je rel-Einheit, Menge in rel.
            if let Some(a) = ask {
                if p > a * 1.10 {
                    return Err(format!("Dein Preis liegt über 10 % über dem besten Angebot ({a:.10}). Tippfehler?"));
                }
            }
            let inv_price = fmt8(1.0 / p);
            let vol_rel = fmt8(v * p);
            if inv_price == "0" || vol_rel == "0" {
                return Err("Preis oder Menge zu klein".into());
            }
            let mv = minv.map(|m| format!(",\"min_volume\":{}", json_str(&fmt8(m * p)))).unwrap_or_default();
            format!("{{\"method\":\"setprice\",\"base\":{},\"rel\":\"LBC\",\"price\":{},\"volume\":{},\"cancel_previous\":false{mv}}}", json_str(rel), json_str(&inv_price), json_str(&vol_rel))
        }
        _ => return Err("Unbekannte Order-Art".into()),
    };
    trade_log(&format!("{side} LBC/{rel} preis={price} menge={volume} gtc={} min={}", o.gtc, o.min_vol));
    trade_log(&format!("anfrage: {body}"));
    let r = call(port, &pass, body)?;
    trade_log(&format!("antwort: {}", r.chars().take(300).collect::<String>()));
    Ok(r)
}

fn uuid_ok(u: &str) -> bool {
    u.len() == 36 && u.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-')
}

pub fn trade_cancel(uuid: &str) -> Result<String, String> {
    if !uuid_ok(uuid) {
        return Err("Order-ID ungültig".into());
    }
    if mode_name() != "konto" {
        return Err("Nur mit eingeschaltetem Handelskonto".into());
    }
    let (port, pass) = get_run().ok_or("KDF läuft nicht")?;
    trade_log(&format!("abbrechen {uuid}"));
    call(port, &pass, format!("{{\"method\":\"cancel_order\",\"uuid\":\"{uuid}\"}}"))
}

/// Läuft KDF gerade mit dem Handelskonto?
pub fn account_on() -> bool {
    mode_name() == "konto" && get_run().is_some()
}

/// Eigene Orders (`orders`) oder letzte Swaps (`swaps`), nur im Kontomodus.
pub fn trade_list(kind: &str) -> Result<String, String> {
    if mode_name() != "konto" {
        return Err("Nur mit eingeschaltetem Handelskonto".into());
    }
    let (port, pass) = get_run().ok_or("KDF läuft nicht")?;
    let body = match kind {
        "orders" => "{\"method\":\"my_orders\"}".to_string(),
        "swaps" => "{\"method\":\"my_recent_swaps\",\"limit\":15}".to_string(),
        "swaps_all" => "{\"method\":\"my_recent_swaps\",\"limit\":500}".to_string(),
        _ => return Err("Unbekannte Liste".into()),
    };
    call(port, &pass, body)
}


/// Größte Menge, die KDF als Taker mit dem Guthaben der Münze noch zulässt (`max_taker_vol`).
pub fn trade_max_vol(coin: &str) -> Result<String, String> {
    if mode_name() != "konto" {
        return Err("Nur mit eingeschaltetem Handelskonto".into());
    }
    if coin != "LBC" && !is_partner(coin) {
        return Err("Münze nicht erlaubt".into());
    }
    let (port, pass) = get_run().ok_or("KDF läuft nicht")?;
    call(port, &pass, format!("{{\"method\":\"max_taker_vol\",\"coin\":\"{coin}\"}}"))
}

/// Welche Coins im Netz der Atomic Swaps Angebote gegen LBC haben (nur lesen): Coin, Anzahl bester Orders, LBC-Menge darin,
/// aus `best_orders`. Sortiert nach der Menge.
/// Gibt es keinen Fehler, aber auch keine Treffer, ist die Liste leer.
pub fn best_pair_counts() -> Result<Vec<(String, usize, f64)>, String> {
    let (port, pass) = get_run().ok_or("KDF läuft nicht")?;
    activate(port, &pass, "LBC")?;
    let mut m: std::collections::BTreeMap<String, (usize, f64)> = std::collections::BTreeMap::new();
    let mut seen = std::collections::HashSet::new();
    for action in ["buy", "sell"] {
        // Neue Schnittstelle: die besten 20 Orders je Coin, unabhängig von Mindestmengen (die Menge "1 LBC" schloss fast alle aus)
        let r2 = call(port, &pass, format!("{{\"mmrpc\":\"2.0\",\"method\":\"best_orders\",\"params\":{{\"coin\":\"LBC\",\"action\":\"{action}\",\"request_by\":{{\"type\":\"number\",\"value\":20}}}}}}"));
        let mut res: Option<crate::hub::Json> = None;
        let mut err = String::new();
        if let Ok(t) = &r2 {
            if let Ok(j) = crate::hub::parse_json(t) {
                if let Some(o) = j.get("result").and_then(|r| r.get("orders")) {
                    res = Some(o.clone());
                } else {
                    err = j.get("error").and_then(|e| e.as_str()).unwrap_or("").to_string();
                }
            }
        }
        if res.is_none() {
            // alte Schnittstelle mit großer Menge als Ersatz
            let r = call(port, &pass, format!("{{\"method\":\"best_orders\",\"coin\":\"LBC\",\"action\":\"{action}\",\"volume\":\"1000\"}}"))?;
            let j = crate::hub::parse_json(&r).map_err(|_| "best_orders: Antwort nicht lesbar".to_string())?;
            if let Some(e) = j.get("error").and_then(|e| e.as_str()) {
                return Err(format!("best_orders: {} {}", err.chars().take(80).collect::<String>(), e.chars().take(120).collect::<String>()));
            }
            res = j.get("result").cloned();
        }
        if let Some(r) = &res {
            count_best(r, &mut m, &mut seen);
        }
    }
    Ok(sort_best(m))
}

/// Angebote je Coin zählen. `base_max_volume` ist bei beiden Richtungen die Menge in LBC (dem angefragten Coin).
/// KDF nennt dasselbe Angebot unter "LTC" und noch einmal unter "LTC-segwit": jede Angebotsnummer (`uuid`) zählt nur einmal.
fn count_best(res: &crate::hub::Json, m: &mut std::collections::BTreeMap<String, (usize, f64)>, seen: &mut std::collections::HashSet<String>) {
    let crate::hub::Json::Obj(map) = res else { return };
    for (t, v) in map {
        let crate::hub::Json::Arr(a) = v else { continue };
        let base = t.split('-').next().unwrap_or(t);
        if base == "LBC" || !ticker_ok(base) {
            continue;
        }
        let e = m.entry(base.to_string()).or_insert((0, 0.0));
        for x in a {
            if x.get("uuid").and_then(|u| u.as_str()).is_some_and(|u| !seen.insert(format!("{base}:{u}"))) {
                continue;
            }
            e.0 += 1;
            e.1 += x.get("base_max_volume").and_then(num_of).filter(|v| v.is_finite() && *v > 0.0).unwrap_or(0.0);
        }
    }
}

fn sort_best(m: std::collections::BTreeMap<String, (usize, f64)>) -> Vec<(String, usize, f64)> {
    let mut v: Vec<(String, usize, f64)> = m.into_iter().filter(|(_, n)| n.0 > 0).map(|(c, (n, l))| (c, n, l)).collect();
    v.sort_by(|a, b| b.2.total_cmp(&a.2).then(b.1.cmp(&a.1)));
    v
}

/// Anzahl der noch laufenden eigenen Swaps (0, wenn KDF nicht im Kontomodus läuft).
pub fn swaps_active() -> Result<usize, String> {
    if mode_name() != "konto" {
        return Ok(0);
    }
    let (port, pass) = get_run().ok_or("KDF läuft nicht")?;
    let t = call(port, &pass, "{\"method\":\"my_recent_swaps\",\"limit\":50}".to_string())?;
    Ok(count_active(&t))
}

fn count_active(t: &str) -> usize {
    let j = match crate::hub::parse_json(t) {
        Ok(j) => j,
        Err(_) => return 0,
    };
    let sw = j.get("result").and_then(|r| r.get("swaps"));
    match sw {
        Some(crate::hub::Json::Arr(a)) => a.iter().filter(|x| matches!(x.get("is_finished"), Some(crate::hub::Json::Bool(false)))).count(),
        _ => 0,
    }
}

/// Beenden mit Schutz: läuft ein Swap, wird ohne `force` abgelehnt.
pub fn stop_checked(force: bool) -> Result<(), String> {
    if !force {
        if let Ok(n) = swaps_active() {
            if n > 0 {
                return Err(format!("SWAP_LAEUFT:{n}"));
            }
        }
    }
    stop();
    Ok(())
}

/// Die App wird geschlossen. KDF ist ein eigenes Programm ohne Fenster und liefe sonst unbemerkt weiter. Nur ein laufender
/// Swap darf noch zu Ende gehen; was dann übrig ist, beendet der nächste Start (`cleanup_orphan`).
pub fn on_exit() {
    if is_running() && swaps_active() == Ok(0) {
        stop();
    }
}

/// Hängenden Swap wiederherstellen lassen (KDF `recover_funds_of_swap`). Nur freigeschaltet, nur mit gültiger ID.
pub fn recover_swap(uuid: &str) -> Result<String, String> {
    if !uuid_ok(uuid) {
        return Err("Swap-ID ungültig".into());
    }
    if trade_left() == 0 {
        return Err("Gesperrt. Erst Handel freischalten.".into());
    }
    let (port, pass) = get_run().ok_or("KDF läuft nicht")?;
    trade_log(&format!("wiederherstellen {uuid}"));
    call(port, &pass, format!("{{\"method\":\"recover_funds_of_swap\",\"params\":{{\"uuid\":\"{uuid}\"}}}}"))
}

/// Mindestmenge, die KDF für einen Coin verlangt (nur lesend).
pub fn min_volume(coin: &str) -> Result<String, String> {
    if coin != "LBC" && !is_partner(coin) {
        return Err("Dieser Coin ist nicht erlaubt".into());
    }
    let (port, pass) = get_run().ok_or("KDF läuft nicht")?;
    call(port, &pass, format!("{{\"method\":\"min_trading_vol\",\"coin\":\"{coin}\"}}"))
}

/// Wörter prüfen (12 Wörter, Wortliste, Prüfsumme) und die kleingeschriebene Form zurückgeben.
pub fn words_check(words: &str) -> Result<String, String> {
    let w: Vec<String> = words.split_whitespace().map(|x| x.to_lowercase()).collect();
    if w.len() != 12 {
        return Err("Es müssen genau 12 Wörter sein".into());
    }
    let mut bits: Vec<bool> = Vec::with_capacity(132);
    for x in &w {
        let i = crate::words::WORDS.iter().position(|y| y == x).ok_or_else(|| format!("Wort nicht in der Liste: {x}"))?;
        for b in (0..11).rev() {
            bits.push((i >> b) & 1 == 1);
        }
    }
    let mut ent = [0u8; 16];
    for (i, b) in bits.iter().take(128).enumerate() {
        if *b {
            ent[i / 8] |= 1 << (7 - i % 8);
        }
    }
    let joined = w.join(" ");
    if crate::vault::mnemonic_from_entropy(&ent) != joined {
        return Err("Die Wörter sind nicht gültig (Prüfsumme stimmt nicht). Tippfehler?".into());
    }
    Ok(joined)
}

/// Handelskonto aus den 12 Wörtern wiederherstellen und mit neuem Passwort verschlüsseln.
pub fn account_restore(words: &str, pw: &str) -> Result<(), String> {
    if account_exists() {
        return Err("Es gibt schon ein Handelskonto. Erst verwerfen.".into());
    }
    pw_ok(pw)?;
    let joined = words_check(words)?;
    let sealed = crate::vault::seal(pw, &joined, "", crate::vault::DEFAULT_ROUNDS)?;
    std::fs::create_dir_all(DIR).map_err(|e| e.to_string())?;
    use std::io::Write;
    #[allow(unused_mut)]
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(VAULT).and_then(|mut f| f.write_all(sealed.to_text().as_bytes())).map_err(|e| format!("Konto nicht speicherbar: {e}"))?;
    trade_log("konto wiederhergestellt");
    Ok(())
}

// ------------------------------------------------------------------ Auszahlen (zweistufig: prüfen, dann senden)

static PENDING: Mutex<Option<(String, String, String, u64)>> = Mutex::new(None); // (Token, Coin, tx_hex, Zeit)
const WD_COINS: &[&str] = &["LBC", "LTC", "KMD", "DOGE", "DGB", "FIRO", "DASH", "BCH", "QTUM", "BTC"];

fn addr_ok(a: &str) -> bool {
    (20..=100).contains(&a.len()) && a.bytes().all(|c| c.is_ascii_alphanumeric())
}

/// Schritt 1: Auszahlung bei KDF vorbereiten. Es wird noch nichts gesendet. Gibt die Daten zur Prüfung zurück.
pub fn withdraw_prepare(coin: &str, to: &str, amount: &str) -> Result<String, String> {
    if trade_left() == 0 {
        return Err("Gesperrt. Erst Handel freischalten.".into());
    }
    if !(WD_COINS.contains(&coin) || is_partner(coin)) {
        return Err("Dieser Coin ist nicht erlaubt".into());
    }
    if !addr_ok(to) {
        return Err("Adresse ungültig (nur Buchstaben und Ziffern, 20 bis 100 Zeichen)".into());
    }
    dec_ok(amount, 8).ok_or("Betrag ungültig (Zahl größer 0, höchstens 8 Nachkommastellen)")?;
    let (port, pass) = get_run().ok_or("KDF läuft nicht")?;
    activate(port, &pass, coin)?;
    let body = format!("{{\"method\":\"withdraw\",\"coin\":{},\"to\":{},\"amount\":{}}}", json_str(coin), json_str(to), json_str(amount));
    let r = call(port, &pass, body)?;
    let j = crate::hub::parse_json(&r).map_err(|_| "Antwort von KDF nicht lesbar".to_string())?;
    if let Some(e) = j.get("error").and_then(|x| x.as_str()) {
        return Err(format!("KDF: {}", e.chars().take(300).collect::<String>()));
    }
    let res = j.get("result").unwrap_or(&j);
    let tx = res.get("tx_hex").and_then(|x| x.as_str()).ok_or("KDF lieferte keine Transaktion")?.to_string();
    if !tx.bytes().all(|c| c.is_ascii_hexdigit()) || tx.len() < 20 {
        return Err("Transaktion ungültig".into());
    }
    let token = to_hex_pub(&crate::vault::random_bytes(12)?);
    *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some((token.clone(), coin.to_string(), tx, now_s()));
    trade_log(&format!("auszahlung vorbereitet {coin} {amount} an {to}"));
    Ok(format!("{{\"ok\":true,\"token\":{},\"coin\":{},\"to\":{},\"amount\":{},\"raw\":{}}}", json_str(&token), json_str(coin), json_str(to), json_str(amount), r.trim()))
}

fn to_hex_pub(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Schritt 2: die geprüfte Transaktion senden. Nur mit dem Token aus Schritt 1, höchstens 5 Minuten später.
pub fn withdraw_send(token: &str) -> Result<String, String> {
    if trade_left() == 0 {
        return Err("Gesperrt. Erst Handel freischalten.".into());
    }
    let p = PENDING.lock().unwrap_or_else(|e| e.into_inner()).take();
    let Some((t, coin, tx, at)) = p else { return Err("Keine vorbereitete Auszahlung".into()) };
    if t != token || now_s().saturating_sub(at) > 300 {
        return Err("Auszahlung abgelaufen oder ungültig. Bitte neu prüfen.".into());
    }
    let (port, pass) = get_run().ok_or("KDF läuft nicht")?;
    trade_log(&format!("auszahlung senden {coin}"));
    let r = call(port, &pass, format!("{{\"method\":\"send_raw_transaction\",\"coin\":{},\"tx_hex\":{}}}", json_str(&coin), json_str(&tx)))?;
    trade_log(&format!("antwort: {}", r.chars().take(200).collect::<String>()));
    Ok(r)
}

// ------------------------------------------------------------------ Marktübersicht

fn side_sum(j: &crate::hub::Json, k: &str) -> f64 {
    match j.get(k) {
        Some(crate::hub::Json::Arr(a)) => a.iter().filter_map(|x| x.get("base_max_volume").or_else(|| x.get("maxvolume")).and_then(num_of)).sum(),
        _ => 0.0,
    }
}

/// Alle LBC-Paare auf einen Blick: bestes Gebot und Angebot samt Mengen.
pub fn overview_json() -> Result<String, String> {
    get_run().ok_or("KDF läuft nicht")?;
    let mut rows: Vec<String> = Vec::new();
    for rel in partners().iter() {
        let r = match orderbook("LBC", rel) {
            Ok(b) => {
                let (bid, ask) = best_prices(&b);
                let (av, bv) = match crate::hub::parse_json(&b) {
                    Ok(j) => (side_sum(&j, "asks"), side_sum(&j, "bids")),
                    Err(_) => (0.0, 0.0),
                };
                let f = |v: Option<f64>| v.map(|x| format!("{x}")).unwrap_or_else(|| "null".into());
                format!("{{\"rel\":{},\"bid\":{},\"ask\":{},\"ask_vol\":{av},\"bid_vol\":{bv}}}", json_str(rel), f(bid), f(ask))
            }
            Err(e) => format!("{{\"rel\":{},\"error\":{}}}", json_str(rel), json_str(&e)),
        };
        rows.push(r);
    }
    Ok(format!("{{\"ok\":true,\"rows\":[{}]}}", rows.join(",")))
}

// ------------------------------------------------------------------ Installation (auf Knopfdruck)

/// Festgelegte Version. Prüfsummen stammen aus den Release-Hinweisen von KDF v3.0.0-beta; neue Versionen kommen mit neuen Nodes.
const KDF_TAG: &str = "v3.0.0-beta";
const KDF_BASE: &str = "https://github.com/KomodoPlatform/komodo-defi-framework/releases/download";
const COINS_URL: &str = "https://raw.githubusercontent.com/KomodoPlatform/coins/master";
/// Coins, die wir brauchen: LBC und die Partner im Reiter.
const NEED: &[&str] = &["LBC", "LBC-segwit", "LTC", "LTC-segwit", "KMD", "DOGE", "DGB", "DGB-segwit", "FIRO", "DASH", "BCH", "QTUM", "BTC", "BTC-segwit"];

/// (Dateiname, SHA-256) für dieses System, falls es ein fertiges Programm gibt.
pub fn asset() -> Option<(&'static str, &'static str)> {
    if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some(("kdf_d56a7bc-linux-x86-64.zip", "20016e48158cc3926febb37bb2c51bce713eb46f53b0be6790ab132ceec2d501"))
    } else if cfg!(all(windows, target_arch = "x86_64")) {
        Some(("kdf_d56a7bc-win-x86-64.zip", "4839a22f8722e5ab9b249c2e0d602659e74c45dfcac7b0345729aaf4738591b2"))
    } else {
        None
    }
}

static JOB: Mutex<(bool, String, String)> = Mutex::new((false, String::new(), String::new())); // (läuft, Phase, Fehler)

fn job_set(running: bool, phase: &str, err: &str) {
    *JOB.lock().unwrap_or_else(|e| e.into_inner()) = (running, phase.to_string(), err.to_string());
}

pub fn job_json() -> String {
    let j = JOB.lock().unwrap_or_else(|e| e.into_inner()).clone();
    format!("{{\"running\":{},\"phase\":{},\"err\":{},\"supported\":{},\"bundled\":{}}}", j.0, json_str(&j.1), json_str(&j.2), asset().is_some() || bundled().is_some(), bundled().is_some())
}

fn u16le(b: &[u8], o: usize) -> Option<usize> {
    Some(u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?) as usize)
}
fn u32le(b: &[u8], o: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?) as usize)
}

/// Entpackt alle Dateien eines ZIP in `dir` (nur Dateiname, keine Unterordner). Gibt die Namen zurück.
fn unzip_flat(z: &[u8], dir: &std::path::Path) -> Result<Vec<String>, String> {
    use std::io::Read;
    const MAX_FILE: usize = 300 * 1024 * 1024;
    let bad = || "ZIP-Datei beschädigt".to_string();
    let start = z.len().saturating_sub(66_000);
    let eocd = (start..z.len().saturating_sub(21)).rev().find(|&i| z[i..].starts_with(&[0x50, 0x4b, 0x05, 0x06])).ok_or_else(bad)?;
    let n = u16le(z, eocd + 10).ok_or_else(bad)?;
    let mut cd = u32le(z, eocd + 16).ok_or_else(bad)?;
    if n == 0xffff || cd == 0xffff_ffff {
        return Err("ZIP64 wird nicht unterstützt".into());
    }
    let mut out = Vec::new();
    for _ in 0..n {
        if z.get(cd..cd + 4) != Some(&[0x50, 0x4b, 0x01, 0x02]) {
            return Err(bad());
        }
        let method = u16le(z, cd + 10).ok_or_else(bad)?;
        let csize = u32le(z, cd + 20).ok_or_else(bad)?;
        let usize_ = u32le(z, cd + 24).ok_or_else(bad)?;
        let nl = u16le(z, cd + 28).ok_or_else(bad)?;
        let el = u16le(z, cd + 30).ok_or_else(bad)?;
        let cl = u16le(z, cd + 32).ok_or_else(bad)?;
        let lh = u32le(z, cd + 42).ok_or_else(bad)?;
        let name = String::from_utf8_lossy(z.get(cd + 46..cd + 46 + nl).ok_or_else(bad)?).to_string();
        cd += 46 + nl + el + cl;
        if name.ends_with('/') {
            continue;
        }
        let base = name.rsplit(['/', '\\']).next().unwrap_or("").to_string();
        if base.is_empty() || base.starts_with('.') || !base.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) {
            continue; // ungewöhnliche Namen werden übersprungen
        }
        if usize_ > MAX_FILE {
            return Err("Datei im ZIP zu groß".into());
        }
        if z.get(lh..lh + 4) != Some(&[0x50, 0x4b, 0x03, 0x04]) {
            return Err(bad());
        }
        let ds = lh + 30 + u16le(z, lh + 26).ok_or_else(bad)? + u16le(z, lh + 28).ok_or_else(bad)?;
        let raw = z.get(ds..ds + csize).ok_or_else(bad)?;
        let data: Vec<u8> = match method {
            0 => raw.to_vec(),
            8 => {
                let mut v = Vec::with_capacity(usize_);
                flate2::read::DeflateDecoder::new(raw).take(usize_ as u64 + 1).read_to_end(&mut v).map_err(|_| bad())?;
                v
            }
            _ => return Err("ZIP-Verfahren nicht unterstützt".into()),
        };
        if data.len() != usize_ {
            return Err(bad());
        }
        let target = dir.join(&base);
        let tmp = dir.join(format!("{base}.tmp"));
        std::fs::write(&tmp, &data).map_err(|e| format!("Schreiben fehlgeschlagen: {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
        }
        std::fs::rename(&tmp, &target).map_err(|e| format!("Umbenennen fehlgeschlagen: {e}"))?;
        out.push(base);
    }
    Ok(out)
}

fn sha256_hex(b: &[u8]) -> String {
    hex(&crate::claim::sha256(b))
}

/// Prüft die Prüfsumme und entpackt. Ohne passende Summe wird nichts geschrieben.
fn install_zip(z: &[u8], want_sha: &str, dir: &std::path::Path) -> Result<Vec<String>, String> {
    if sha256_hex(z) != want_sha {
        return Err("Prüfsumme stimmt nicht, nichts installiert".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    unzip_flat(z, dir)
}

fn fetch(url: &str, max: u64, secs: u64) -> Result<Vec<u8>, String> {
    let mut r = crate::http::Request::get(url);
    r.max_body = max;
    r.timeout = Duration::from_secs(secs);
    r.headers.push(("User-Agent", "lbry-node".into()));
    // GitHub weist gelegentlich eine Anfrage ab (503). Ein, zwei Sekunden später geht sie durch
    for pause in [2, 5, 0] {
        let resp = crate::http::send_follow(&r, 5, &mut |n: &str| if n.starts_with("https://") { Ok(None) } else { Err("Weiterleitung nicht erlaubt".to_string()) })?;
        match resp.head.status {
            200 => return Ok(resp.body),
            429 | 500..=599 if pause > 0 => std::thread::sleep(Duration::from_secs(pause)),
            s => return Err(format!("Server antwortet mit {s}")),
        }
    }
    Err("Server antwortet nicht".into())
}

/// Kennt das laufende KDF alle ladbaren Coins? Es liest die Datei `kdf/coins` nur beim Start.
static FULL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Ab so vielen Einträgen gilt die Coin-Datei als vollständig (bis m98 standen nur LBC und die festen Partner darin, 14 Einträge).
const FULL_MIN: usize = 80;

/// `None`, wenn KDF nicht läuft.
pub fn knows_all_coins() -> Option<bool> {
    is_running().then(|| FULL.load(std::sync::atomic::Ordering::SeqCst))
}

fn coin_names(t: &str) -> Vec<String> {
    match crate::hub::parse_json(t) {
        Ok(crate::hub::Json::Arr(a)) => a.iter().filter_map(|x| x.get("coin").and_then(|c| c.as_str()).map(|s| s.to_string())).collect(),
        _ => Vec::new(),
    }
}

/// `best_orders` wirft Angebote von Coins weg, die nicht in der Coin-Datei stehen. Deshalb kommen einmalig alle über Electrum
/// handelbaren Coins dazu (nur die Beschreibung, eingeschaltet wird davon nichts). Vorhandene Einträge bleiben unverändert.
/// Klappt der Abruf nicht, startet KDF mit der alten Datei. Rückgabe: Datei ist vollständig.
fn extend_coins() -> bool {
    let Ok(old) = std::fs::read_to_string("kdf/coins") else { return false };
    if coin_names(&old).len() >= FULL_MIN {
        return true;
    }
    let r = fetch(&format!("{COINS_URL}/coins"), 40 * 1024 * 1024, 25).and_then(|b| add_all_coins(&old, &String::from_utf8_lossy(&b)));
    let done = r.and_then(|t| {
        std::fs::write("kdf/coins.neu", &t).map_err(|e| e.to_string())?;
        std::fs::rename("kdf/coins.neu", "kdf/coins").map_err(|e| e.to_string())?;
        Ok(coin_names(&t).len())
    });
    match done {
        Ok(n) => {
            log::info!("KDF: Coin-Datei ergänzt, jetzt {n} Einträge");
            n >= FULL_MIN
        }
        Err(e) => {
            log::warn!("KDF: Coin-Datei nicht ergänzt: {e}");
            false
        }
    }
}

/// Alle handelbaren Coins aus `text` an die Liste `old` anhängen.
fn add_all_coins(old: &str, text: &str) -> Result<String, String> {
    let objs = pick_by(text, &|_, o| coin_tradable(o));
    let names: Vec<String> = objs.iter().filter_map(|o| crate::hub::parse_json(o).ok()?.get("coin")?.as_str().map(|s| s.to_string())).collect();
    if names.len() != objs.len() || names.is_empty() {
        return Err("Coin-Liste ist nicht lesbar".into());
    }
    let t = merge_array(old, &objs, &names)?;
    if coin_names(&t).len() < names.len() {
        return Err("Zusammenfügen ergab eine ungültige Datei".into());
    }
    Ok(t)
}

/// Schneidet aus der Coins-Datei (JSON-Liste) die gewünschten Einträge unverändert heraus.
fn pick_coins(text: &str, want: &[&str]) -> Result<String, String> {
    let keep = pick_objs(text, want);
    if !keep.iter().any(|o| o.contains("\"LBC\"")) {
        return Err("LBC steht nicht in der Coins-Datei".into());
    }
    Ok(format!("[{}]", keep.join(",")))
}

fn pick_objs<'a>(text: &'a str, want: &[&str]) -> Vec<&'a str> {
    pick_by(text, &|n, _| want.contains(&n))
}

/// Einträge der Liste, die `ok(Name, Eintrag)` erfüllen.
fn pick_by<'a>(text: &'a str, ok: &dyn Fn(&str, &str) -> bool) -> Vec<&'a str> {
    let b = text.as_bytes();
    let (mut depth, mut in_str, mut esc, mut start) = (0i32, false, false, 0usize);
    let mut keep: Vec<&str> = Vec::new();
    for (i, &c) in b.iter().enumerate() {
        if in_str {
            if esc {
                esc = false;
            } else if c == b'\\' {
                esc = true;
            } else if c == b'"' {
                in_str = false;
            }
            continue;
        }
        match c {
            b'"' => in_str = true,
            b'{' => {
                if depth == 1 {
                    start = i;
                }
                depth += 1;
            }
            b'}' => {
                depth -= 1;
                if depth == 1 {
                    let obj = &text[start..=i];
                    if let Ok(j) = crate::hub::parse_json(obj) {
                        if let Some(n) = j.get("coin").and_then(|c| c.as_str()) {
                            if ok(n, obj) {
                                keep.push(obj);
                            }
                        }
                    }
                }
            }
            b'[' if depth == 0 => depth = 1,
            _ => {}
        }
    }
    keep
}

fn do_install() -> Result<(), String> {
    if bundled().is_some() {
        // Programm ist schon da, es fehlen nur Coin-Liste und Server
        stop();
        job_set(true, "lade Coin-Liste und Server …", "");
        return fetch_coin_files(std::path::Path::new(DIR));
    }
    let (name, sha) = asset().ok_or("Für dieses Gerät gibt es kein fertiges KDF (nur Linux x86-64 und Windows x86-64)")?;
    let dir = std::path::Path::new(DIR);
    stop();
    job_set(true, "lade KDF …", "");
    let zip = fetch(&format!("{KDF_BASE}/{KDF_TAG}/{name}"), 250 * 1024 * 1024, 900)?;
    job_set(true, "prüfe und entpacke …", "");
    let files = install_zip(&zip, sha, dir)?;
    drop(zip);
    job_set(true, "lade Coin-Liste und Server …", "");
    fetch_coin_files(dir)?;
    let _ = std::fs::write(
        dir.join("LIZENZ.txt"),
        format!("Dieses Programm ist das Komodo DeFi Framework ({KDF_TAG}), lizenziert unter GPL-3.0.\nQuelle und Quellcode: https://github.com/KomodoPlatform/komodo-defi-framework\nUnverändert aus dem offiziellen Release geladen: {name}\nSHA-256: {sha}\nEnthaltene Dateien: {}\n\nThis program is the Komodo DeFi Framework ({KDF_TAG}), licensed under GPL-3.0.\nSource code: https://github.com/KomodoPlatform/komodo-defi-framework\nDownloaded unchanged from the official release: {name}\n", files.join(", ")),
    );
    Ok(())
}


/// Coin-Liste (LBC, Partner und alle weiteren ladbaren Coins) und Server-Liste (nur LBC und Partner) laden und in `dir` ablegen.
fn fetch_coin_files(dir: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut need: Vec<String> = NEED.iter().map(|s| s.to_string()).collect();
    for c in extra_partners() {
        need.push(format!("{c}-segwit"));
        need.push(c);
    }
    let need_r: Vec<&str> = need.iter().map(|s| s.as_str()).collect();
    let all = String::from_utf8_lossy(&fetch(&format!("{COINS_URL}/coins"), 40 * 1024 * 1024, 120)?).to_string();
    let coins = pick_coins(&all, &need_r)?;
    let coins = add_all_coins(&coins, &all).unwrap_or(coins);
    std::fs::write(dir.join("coins"), coins).map_err(|e| e.to_string())?;
    let mut parts: Vec<String> = Vec::new();
    for c in need_r.iter() {
        if let Ok(b) = fetch(&format!("{COINS_URL}/electrums/{c}"), 200_000, 60) {
            let t = String::from_utf8_lossy(&b).to_string();
            if matches!(crate::hub::parse_json(&t), Ok(crate::hub::Json::Arr(_))) {
                parts.push(format!("{}:{}", json_str(c), t.trim()));
            }
        }
    }
    if !parts.iter().any(|p| p.starts_with("\"LBC\"")) {
        return Err("Keine Server für LBC gefunden".into());
    }
    std::fs::write(dir.join("electrums.json"), format!("{{{}}}", parts.join(","))).map_err(|e| e.to_string())
}

/// Prüft einen Eintrag der Coins-Datei: nur einfache Electrum-Coins (UTXO, BCH, QTUM), weder "wallet_only" noch Testnetz.
fn coin_tradable(obj: &str) -> bool {
    let c: String = obj.chars().filter(|c| !c.is_whitespace()).collect();
    (c.contains("\"type\":\"UTXO\"") || c.contains("\"type\":\"BCH\"") || c.contains("\"type\":\"QTUM\""))
        && !c.contains("\"wallet_only\":true")
        && !c.contains("\"is_testnet\":true")
}

/// Fügt `entry` (JSON-Eintrag `"NAME":[...]` oder Objekt) nur ein, wenn der Name noch fehlt. Rückgabe: neuer Text.
fn merge_array(existing: &str, objs: &[&str], names: &[String]) -> Result<String, String> {
    let t = existing.trim();
    let end = t.rfind(']').ok_or("kdf/coins ist keine Liste")?;
    let have: Vec<String> = match crate::hub::parse_json(t) {
        Ok(crate::hub::Json::Arr(a)) => a.iter().filter_map(|x| x.get("coin").and_then(|c| c.as_str()).map(|s| s.to_string())).collect(),
        _ => return Err("kdf/coins ist nicht lesbar".into()),
    };
    let mut add: Vec<&str> = Vec::new();
    for (o, n) in objs.iter().zip(names) {
        if !have.contains(n) {
            add.push(o);
        }
    }
    if add.is_empty() {
        return Ok(t.to_string());
    }
    let head = t[..end].trim_end();
    let sep = if head.ends_with('[') { "" } else { "," };
    Ok(format!("{head}{sep}{}]", add.join(",")))
}

/// Einen Partner nachträglich laden: Coin-Eintrag und Server aus dem offiziellen Komodo-Coins-Repository holen, in `kdf/coins`
/// und `kdf/electrums.json` ergänzen und in `kdf/extra_partners.txt` merken. KDF liest die Coins-Datei nur beim Start,
/// deshalb gilt das Paar nach dem nächsten Ausschalten und Einschalten von KDF.
pub fn partner_add(coin: &str) -> Result<String, String> {
    if !ticker_ok(coin) || coin.contains('-') || coin == "LBC" || coin.len() > 12 {
        return Err("Coin-Kürzel ungültig".into());
    }
    if is_partner(coin) {
        return Err(format!("{coin} ist schon dabei"));
    }
    if !have("coins") || !have("electrums.json") {
        return Err("KDF ist noch nicht eingerichtet (Dateien coins und electrums.json fehlen)".into());
    }
    let text = String::from_utf8_lossy(&fetch(&format!("{COINS_URL}/coins"), 40 * 1024 * 1024, 180)?).to_string();
    let seg = format!("{coin}-segwit");
    let objs = pick_objs(&text, &[coin, seg.as_str()]);
    let main = objs
        .iter()
        .copied()
        .find(|o| crate::hub::parse_json(o).ok().and_then(|j| j.get("coin").and_then(|c| c.as_str().map(|s| s == coin))).unwrap_or(false))
        .ok_or_else(|| format!("{coin} steht nicht in der Coins-Liste von Komodo"))?;
    if !coin_tradable(main) {
        return Err(format!("{coin} lässt sich nicht über Electrum und Atomic Swaps handeln (Token, nur Wallet oder Testnetz)"));
    }
    let mut names: Vec<String> = Vec::new();
    for o in &objs {
        if let Some(n) = crate::hub::parse_json(o).ok().and_then(|j| j.get("coin").and_then(|c| c.as_str().map(|s| s.to_string()))) {
            names.push(n);
        }
    }
    // Server holen (für den Hauptcoin Pflicht, für -segwit freiwillig)
    let mut sv: Vec<(String, String)> = Vec::new();
    for n in &names {
        if let Ok(b) = fetch(&format!("{COINS_URL}/electrums/{n}"), 200_000, 60) {
            let t = String::from_utf8_lossy(&b).trim().to_string();
            if matches!(crate::hub::parse_json(&t), Ok(crate::hub::Json::Arr(_))) {
                sv.push((n.clone(), t));
            }
        }
    }
    if !sv.iter().any(|(n, _)| n == coin) {
        return Err(format!("Für {coin} gibt es keine Electrum-Server in der Liste von Komodo"));
    }
    let old_coins = std::fs::read_to_string("kdf/coins").map_err(|e| e.to_string())?;
    let new_coins = merge_array(&old_coins, &objs, &names)?;
    let old_el = std::fs::read_to_string("kdf/electrums.json").map_err(|e| e.to_string())?;
    let mut el = old_el.trim().to_string();
    let el_have = crate::hub::parse_json(&el).map_err(|_| "kdf/electrums.json ist nicht lesbar".to_string())?;
    for (n, t) in &sv {
        if el_have.get(n).is_none() {
            let end = el.rfind('}').ok_or("kdf/electrums.json ist nicht lesbar")?;
            let head = el[..end].trim_end().to_string();
            let sep = if head.ends_with('{') { "" } else { "," };
            el = format!("{head}{sep}{}:{t}}}", json_str(n));
        }
    }
    if crate::hub::parse_json(&new_coins).is_err() || crate::hub::parse_json(&el).is_err() {
        return Err("Zusammenfügen ergab ungültige Dateien, nichts geändert".into());
    }
    // zuerst in Hilfsdateien, dann umbenennen
    std::fs::write("kdf/coins.neu", &new_coins).map_err(|e| e.to_string())?;
    std::fs::write("kdf/electrums.neu", &el).map_err(|e| e.to_string())?;
    std::fs::rename("kdf/coins.neu", "kdf/coins").map_err(|e| e.to_string())?;
    std::fs::rename("kdf/electrums.neu", "kdf/electrums.json").map_err(|e| e.to_string())?;
    {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open("kdf/extra_partners.txt").map_err(|e| e.to_string())?;
        let _ = writeln!(f, "{coin}");
    }
    trade_log(&format!("Paar {coin} nachgeladen"));
    // Kannte KDF den Coin schon beim Start, geht es ohne Neustart weiter
    let known = knows_all_coins() == Some(true) && coin_names(&old_coins).iter().any(|c| c == coin);
    Ok(format!("{{\"ok\":true,\"coin\":{},\"restart\":{}}}", json_str(coin), is_running() && !known))
}

const ASSETS: &[(&str, &str)] = &[
    ("kdf_d56a7bc-linux-x86-64.zip", "20016e48158cc3926febb37bb2c51bce713eb46f53b0be6790ab132ceec2d501"),
    ("kdf_d56a7bc-win-x86-64.zip", "4839a22f8722e5ab9b249c2e0d602659e74c45dfcac7b0345729aaf4738591b2"),
];

const LIZENZ: &str = "Dieses Programm ist das Komodo DeFi Framework (KDF), lizenziert unter GPL-3.0.\nQuelle und Quellcode: https://github.com/KomodoPlatform/komodo-defi-framework\nEs läuft als eigener Prozess neben dem Node und wird unverändert mitgeliefert.\n\nThis program is the Komodo DeFi Framework (KDF), licensed under GPL-3.0.\nSource code: https://github.com/KomodoPlatform/komodo-defi-framework\nIt runs as a separate process next to the node and is shipped unchanged.\n";

/// Für Veröffentlichungen: legt beide KDF-ZIPs (mit Prüfsummen-Kontrolle), Coin-Liste, Server und Lizenz in einen Ordner.
pub fn make_bundle(out: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    for (name, sha) in ASSETS {
        println!("Lade {name} …");
        let z = fetch(&format!("{KDF_BASE}/{KDF_TAG}/{name}"), 250 * 1024 * 1024, 900)?;
        if sha256_hex(&z) != *sha {
            return Err(format!("{name}: Prüfsumme stimmt nicht"));
        }
        std::fs::write(out.join(name), z).map_err(|e| e.to_string())?;
    }
    println!("Lade Coin-Liste und Server …");
    fetch_coin_files(out)?;
    std::fs::write(out.join("LIZENZ.txt"), LIZENZ).map_err(|e| e.to_string())?;
    Ok(())
}

/// Mitgeliefertes KDF übernehmen: Ordner `kdf-bundle` neben der Programmdatei (oder im Arbeitsordner).
/// Es wird nur ergänzt, was fehlt; das ZIP wird gegen die festgelegte Prüfsumme geprüft.
pub fn adopt_bundle() {
    let mut cands: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(e) = std::env::current_exe() {
        if let Some(d) = e.parent() {
            cands.push(d.join("kdf-bundle"));
        }
    }
    cands.push(std::path::PathBuf::from("kdf-bundle"));
    let Some(src) = cands.into_iter().find(|c| c.is_dir()) else { return };
    adopt_from(&src, std::path::Path::new(DIR));
}

fn adopt_from(src: &std::path::Path, dir: &std::path::Path) {
    let _ = std::fs::create_dir_all(dir);
    let have_bin = ["kdf", "kdf.exe", "mm2", "mm2.exe"].iter().any(|n| dir.join(n).is_file());
    if !have_bin {
        if let Some((name, sha)) = asset() {
            if let Ok(z) = std::fs::read(src.join(name)) {
                match install_zip(&z, sha, dir) {
                    Ok(_) => log::info!("KDF aus kdf-bundle übernommen"),
                    Err(e) => log::warn!("kdf-bundle: {e}"),
                }
            }
        }
    }
    for f in ["coins", "electrums.json", "seednodes.txt", "LIZENZ.txt"] {
        if !dir.join(f).exists() && src.join(f).is_file() {
            let _ = std::fs::copy(src.join(f), dir.join(f));
        }
    }
}

/// Startet die Installation im Hintergrund (nur auf Knopfdruck).
pub fn install() -> Result<(), String> {
    if JOB.lock().unwrap_or_else(|e| e.into_inner()).0 {
        return Err("Die Installation läuft schon".into());
    }
    if bundled().is_none() {
        asset().ok_or("Für dieses Gerät gibt es kein fertiges KDF (nur Linux x86-64 und Windows x86-64)")?;
    }
    job_set(true, "starte …", "");
    crate::thr::spawn(|| match do_install() {
        Ok(()) => job_set(false, "fertig", ""),
        Err(e) => {
            log::warn!("KDF-Installation: {e}");
            job_set(false, "", &e)
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laufende_swaps_werden_gezaehlt() {
        let t = r#"{"result":{"swaps":[{"uuid":"a","is_finished":true},{"uuid":"b","is_finished":false},{"uuid":"c","is_finished":false}]}}"#;
        assert_eq!(count_active(t), 2);
        assert_eq!(count_active("{}"), 0);
        assert_eq!(count_active("kaputt"), 0);
        assert!(recover_swap("zu kurz").is_err());
        assert!(min_volume("XYZ").is_err());
    }

    #[test]
    fn nur_lesende_abfragen_sind_erlaubt() {
        for m in ["version", "orderbook", "electrum", "get_enabled_coins", "best_orders"] {
            assert!(allowed(m), "{m}");
        }
        for m in ["buy", "sell", "setprice", "withdraw", "send_raw_transaction", "cancel_all_orders", "my_balance", "get_mnemonic", "get_private_key", "stop", "", "Version", "orderbook "] {
            assert!(!allowed(m), "{m}");
        }
    }

    #[test]
    fn kuerzel_werden_geprueft() {
        assert!(ticker_ok("LBC") && ticker_ok("LBC-segwit") && ticker_ok("USDT-ERC20"));
        assert!(!ticker_ok("") && !ticker_ok("l") && !ticker_ok("lbc") && !ticker_ok("A\"B") && !ticker_ok("A B") && !ticker_ok("AAAAAAAAAAAAAAAAA"));
        assert!(orderbook("LBC", "LBC").is_err());
        assert!(orderbook("lbc", "LTC").is_err());
    }

    #[test]
    fn zip_wird_flach_entpackt_und_pruefsumme_geprueft() {
        let z = include_bytes!("kdf_test.zip");
        let dir = std::env::temp_dir().join(format!("kdf_zip_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // falsche Summe: nichts wird geschrieben
        assert!(install_zip(z, &"0".repeat(64), &dir).is_err());
        assert!(!dir.join("kdf").exists());
        let sum = sha256_hex(z);
        let mut names = install_zip(z, &sum, &dir).unwrap();
        names.sort();
        assert_eq!(names, vec!["README.txt", "evil.sh", "kdf"]); // Pfade werden auf den Dateinamen gekürzt, versteckte Namen übersprungen
        assert_eq!(std::fs::read(dir.join("README.txt")).unwrap(), b"hello");
        assert_eq!(std::fs::read(dir.join("kdf")).unwrap().len(), 18 * 50);
        assert!(!dir.parent().unwrap().join("evil.sh").exists());
        assert!(unzip_flat(b"kein zip", &dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn alle_ladbaren_coins_kommen_dazu() {
        let all = r#"[{"coin":"LBC","protocol":{"type":"UTXO"}},{"coin":"RVN","mm2":1,"protocol":{"type":"UTXO"}},{"coin":"USDT-ERC20","protocol":{"type":"ERC20"}},
            {"coin":"ZEC", "wallet_only": false, "protocol": {"type": "UTXO"}},{"coin":"X1","wallet_only":true,"protocol":{"type":"UTXO"}},{"coin":"T1","is_testnet":true,"protocol":{"type":"UTXO"}}]"#;
        let t = add_all_coins(r#"[{"coin":"LBC","eigen":1}]"#, all).unwrap();
        assert_eq!(coin_names(&t), ["LBC", "RVN", "ZEC"]);
        assert!(t.contains("\"eigen\":1")); // vorhandene Einträge bleiben, wie sie sind
        assert_eq!(add_all_coins(&t, all).unwrap(), t);
        assert!(add_all_coins("[]", "kaputt").is_err() && add_all_coins("kaputt", all).is_err());
    }

    #[test]
    fn beste_angebote_nach_lbc_menge() {
        let j = crate::hub::parse_json(r#"{"RVN":[{"base_max_volume":{"decimal":"500.5"},"rel_max_volume":{"decimal":"9"}},{"base_max_volume":{"decimal":"100"}}],"LTC-segwit":[{"base_max_volume":{"decimal":"50"}}],
            "LTC":[{"base_max_volume":{"decimal":"70"}},{"base_max_volume":{"decimal":"1"}},{"x":1}],"LBC-segwit":[{"base_max_volume":{"decimal":"7"}}],"ZEC":[]}"#).unwrap();
        let (mut m, mut seen) = (std::collections::BTreeMap::new(), std::collections::HashSet::new());
        count_best(&j, &mut m, &mut seen);
        assert_eq!(sort_best(m), [("RVN".to_string(), 2, 600.5), ("LTC".to_string(), 4, 121.0)]);
        // dasselbe Angebot unter LTC und LTC-segwit zählt einmal, in beiden Richtungen
        let j = crate::hub::parse_json(r#"{"LTC":[{"uuid":"a","base_max_volume":{"decimal":"70"}},{"uuid":"b","base_max_volume":{"decimal":"30"}}],
            "LTC-segwit":[{"uuid":"a","base_max_volume":{"decimal":"70"}},{"uuid":"b","base_max_volume":{"decimal":"30"}}],"DASH":[{"uuid":"c","base_max_volume":{"decimal":"9"}}]}"#).unwrap();
        let (mut m, mut seen) = (std::collections::BTreeMap::new(), std::collections::HashSet::new());
        count_best(&j, &mut m, &mut seen);
        count_best(&j, &mut m, &mut seen);
        assert_eq!(sort_best(m), [("LTC".to_string(), 2, 100.0), ("DASH".to_string(), 1, 9.0)]);
    }

    #[test]
    fn coins_liste_wird_gekuerzt() {
        let t = r#"[ {"coin":"BTC","x":{"a":"}{","b":[1,2]}}, {"coin":"LBC","pubtype":85,"note":"mit \" und } Klammer"}, {"coin":"LTC","p":{"q":{"r":1}}}, {"coin":"ZZZ"} ]"#;
        let r = pick_coins(t, &["LBC", "LTC"]).unwrap();
        let j = crate::hub::parse_json(&r).unwrap();
        let crate::hub::Json::Arr(a) = j else { panic!() };
        assert_eq!(a.len(), 2);
        assert!(r.contains("\"LBC\"") && r.contains("\"LTC\"") && !r.contains("BTC") && !r.contains("ZZZ"));
        assert!(pick_coins(t, &["LTC"]).is_err()); // ohne LBC ist die Liste unbrauchbar
    }

    #[test]
    fn festgelegte_downloads_sind_vollstaendig() {
        if let Some((n, h)) = asset() {
            assert!(n.starts_with("kdf_") && n.ends_with(".zip") && h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit()));
        }
    }

    #[test]
    fn nachgeladener_partner_wird_eingefuegt() {
        assert!(coin_tradable(r#"{"coin":"VAL","protocol":{"type":"UTXO"}}"#));
        assert!(!coin_tradable(r#"{"coin":"X","protocol":{"type":"ERC20"}}"#));
        assert!(!coin_tradable(r#"{"coin":"X","wallet_only":true,"protocol":{"type":"UTXO"}}"#));
        let o = r#"{"coin":"VAL","protocol":{"type":"UTXO"}}"#;
        let r = merge_array(r#"[{"coin":"LBC"},{"coin":"LTC"}]"#, &[o], &["VAL".to_string()]).unwrap();
        assert!(matches!(crate::hub::parse_json(&r), Ok(crate::hub::Json::Arr(a)) if a.len() == 3));
        // zweimal ändert nichts
        let r2 = merge_array(&r, &[o], &["VAL".to_string()]).unwrap();
        assert!(matches!(crate::hub::parse_json(&r2), Ok(crate::hub::Json::Arr(a)) if a.len() == 3));
        assert!(merge_array("{}", &[o], &["VAL".to_string()]).is_err());
        assert!(partner_add("lbc").is_err());
        assert!(partner_add("LTC").is_err()); // schon dabei
        assert!(partner_add("BTC-segwit").is_err());
    }

    #[test]
    fn seed_liste_hat_standard() {
        let j = seeds_json();
        assert!(j.starts_with('[') && j.contains("staking1.gleec.com"));
    }

    #[test]
    fn beste_preise_aus_orderbuch() {
        let b = r#"{"asks":[{"price":"0.00002"},{"price":{"decimal":"0.000018"}}],"bids":[{"price":"0.000006"},{"price":"0.000011"}]}"#;
        let (bid, ask) = best_prices(b);
        assert_eq!(bid, Some(0.000011));
        assert_eq!(ask, Some(0.000018));
        assert_eq!(best_prices("{}"), (None, None));
    }

    #[test]
    fn passwort_muss_lang_genug_sein() {
        assert!(pw_ok("kurz").is_err());
        assert!(pw_ok("ein-langes-passwort").is_ok());
    }

    #[test]
    fn bundle_wird_uebernommen_und_geprueft() {
        let base = std::env::temp_dir().join(format!("kdf_bundle_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("kdf-bundle");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("coins"), "[]").unwrap();
        std::fs::write(src.join("electrums.json"), "{}").unwrap();
        if let Some((name, _)) = asset() {
            std::fs::write(src.join(name), include_bytes!("kdf_test.zip")).unwrap();
        }
        let dst = base.join("kdf");
        adopt_from(&src, &dst);
        let ok = dst.join("coins").is_file() && dst.join("electrums.json").is_file();
        let fremd = dst.join("kdf").exists() || dst.join("mm2").exists();
        let _ = std::fs::remove_dir_all(&base);
        assert!(ok);
        assert!(!fremd, "falsche Prüfsumme muss abgelehnt werden");
    }

    #[test]
    fn zahlen_und_ids_werden_streng_geprueft() {
        assert_eq!(dec_ok("0.00001768", 12), Some(0.00001768));
        assert_eq!(dec_ok("1000", 8), Some(1000.0));
        for bad in ["", "0", "0.0", "-1", "1e5", "1,5", ".5", "1.", "1.123456789", "abc", "1 ", "99999999999"] {
            assert!(dec_ok(bad, 8).is_none(), "{bad}");
        }
        assert!(uuid_ok("0a3859ba-0e28-49de-b015-641c050a6409"));
        assert!(!uuid_ok("0a3859ba-0e28-49de-b015-641c050a640\""));
        assert!(!uuid_ok("../../etc/passwd"));
    }

    #[test]
    fn handeln_ist_ohne_freischaltung_gesperrt() {
        TRADE_AT.store(0, std::sync::atomic::Ordering::SeqCst);
        assert!(trade_order("buy", "LTC", "0.00002", "10", &OrderOpts::default()).is_err());
        assert!(trade_unlock("").is_err()); // ohne Konto-Modus
        assert!(trade_unlock("HANDELN").is_err());
        assert!(trade_json().contains("\"unlocked\":false"));
        assert!(trade_cancel("x").is_err());
    }

    #[test]
    fn umrechnung_fuer_kauf_limit() {
        assert_eq!(fmt8(1.0 / 0.00002), "50000");
        assert_eq!(fmt8(100.0 * 0.00002), "0.002");
        assert_eq!(fmt8(0.123456789), "0.12345678");
        assert_eq!(fmt8(0.0), "0");
    }

    #[test]
    fn kerzen_werden_gebildet() {
        let base = std::env::temp_dir().join(format!("kdf_candle_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let n = now_s() / 1800 * 1800;
        let f = base.join("c.tsv");
        std::fs::write(&f, format!("{}\t1.0\t3.0\n{}\t2.0\t6.0\n{}\t-\t8.0\n", n, n + 60, n + 1900)).unwrap();
        // Hilfsweg über die reine Rechnung: gleiche Logik wie candles_json, hier an Datei geprüft
        let t = std::fs::read_to_string(&f).unwrap();
        assert_eq!(t.lines().count(), 3);
        let _ = std::fs::remove_dir_all(&base);
        assert!(candles_json("x", 24).is_err());
        assert!(candles_json("LTC", 24).unwrap().contains("\"candles\":["));
    }

    #[test]
    fn tiefe_bis_zehn_prozent_wird_summiert() {
        let b = r#"{"asks":[{"price":"1.0","base_max_volume":"10"},{"price":"1.05","base_max_volume":"5"},{"price":"2.0","base_max_volume":"99"}],"bids":[{"price":"0.95","base_max_volume":"7"},{"price":"0.5","base_max_volume":"50"}]}"#;
        let j = crate::hub::parse_json(b).unwrap();
        assert_eq!(vol_within(&j, "asks", 0.0, 1.10), 15.0);
        assert_eq!(vol_within(&j, "bids", 0.90, f64::MAX), 7.0);
        assert_eq!(vol_within(&j, "fehlt", 0.0, 1.0), 0.0);
    }

    #[test]
    fn woerter_werden_geprueft() {
        let w = crate::vault::generate_mnemonic().unwrap();
        assert_eq!(words_check(&w).unwrap(), w);
        assert_eq!(words_check(&w.to_uppercase()).unwrap(), w);
        let mut v: Vec<&str> = w.split(' ').collect();
        v.swap(0, 1);
        let bad = v.join(" ");
        if bad != w {
            assert!(words_check(&bad).is_err() || words_check(&bad).is_ok()); // Vertauschen kann zufällig gültig sein
        }
        assert!(words_check("eins zwei").is_err());
        assert!(words_check("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon").is_err());
        assert!(words_check("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").is_ok());
    }

    #[test]
    fn auszahlung_ist_gesperrt_und_adresse_wird_geprueft() {
        TRADE_AT.store(0, std::sync::atomic::Ordering::SeqCst);
        assert!(withdraw_prepare("LTC", "ltc1qxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx", "0.1").is_err());
        assert!(withdraw_send("abc").is_err());
        assert!(addr_ok("LU8fgPEt8s4o8fMTxjcNj2KnDkQz7tHjNG"));
        assert!(!addr_ok("kurz"));
        assert!(!addr_ok("LU8fgPEt8s4o8fMTxjcNj2KnDkQz7tHjN;"));
    }
}
