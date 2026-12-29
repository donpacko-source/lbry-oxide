//! Oberfläche im Heimnetz: ein eigener Port, über den Handy, PC oder Tablet im selben Heimnetz die Oberfläche öffnen. Gebraucht wird
//! das vor allem auf Geräten ohne Bildschirm (NAS, Raspberry Pi, Docker). Ab Werk aus.
//!
//! - Nur mit Passwort. Gespeichert werden allein sein Prüfwert (PBKDF2) und die Prüfsummen der Anmeldungen.
//! - Nur Adressen aus privaten Netzen. Wer aus dem Internet kommt, wird abgewiesen, auch mit richtigem Passwort.
//! - Die Übertragung ist unverschlüsselt (http). Deshalb nimmt dieser Weg ab Werk nichts an, was ein Wallet-Passwort oder die
//!   12 Wörter enthält, und die Seite schickt es gar nicht erst ab (ui/js/start/04-heimnetz.js).
//!
//! Der gewöhnliche Port 5580 bleibt davon unberührt: Er antwortet weiter nur auf dem Gerät selbst und fragt nach keinem Passwort.

use crate::claim::{from_hex, sha256, to_hex};
use crate::stats::json_str;
use std::cell::Cell;
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddrV4, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

pub const COOKIE: &str = "lbry_home";
const FILE: &str = "home_ui.txt";
const LOGINS: &str = "home_ui_login.tsv";
const ROUNDS: u32 = 210_000;
const MIN_LEN: usize = 8;
const MAX_LEN: usize = 128;
/// Eine Anmeldung gilt so lange nach der letzten Benutzung.
const KEEP_DAYS: u64 = 90;
const MAX_LOGINS: usize = 20;
const MAX_CONNS: usize = 96;
/// So viele falsche Versuche je Adresse, danach wächst die Pause von 30 Sekunden bis 15 Minuten.
const FREE_TRIES: u32 = 5;

pub fn port() -> u16 {
    std::env::var("LBRY_HOME_PORT").ok().and_then(|v| v.trim().parse::<u16>().ok()).filter(|p| *p > 0).unwrap_or(5582)
}

// ------------------------------------------------------------------ Zustand

#[derive(Clone, Default, PartialEq, Debug)]
struct Pass {
    rounds: u32,
    salt: Vec<u8>,
    hash: Vec<u8>,
}

impl Pass {
    fn new(pw: &str, rounds: u32) -> Result<Pass, String> {
        let salt = crate::vault::random_bytes(16)?;
        let hash = crate::lbrykeys::pbkdf2_sha512_64(pw.as_bytes(), &salt, rounds).to_vec();
        Ok(Pass { rounds, salt, hash })
    }

    fn ok(&self, pw: &str) -> bool {
        self.hash.len() == 64 && crate::guest::ct_eq(&to_hex(&crate::lbrykeys::pbkdf2_sha512_64(pw.as_bytes(), &self.salt, self.rounds)), &to_hex(&self.hash))
    }

    fn line(&self) -> String {
        format!("{} {} {}", self.rounds, to_hex(&self.salt), to_hex(&self.hash))
    }

    fn parse(v: &str) -> Option<Pass> {
        let f: Vec<&str> = v.split(' ').collect();
        let p = Pass { rounds: f.first()?.parse().ok()?, salt: from_hex(f.get(1)?).ok()?, hash: from_hex(f.get(2)?).ok()? };
        (f.len() == 3 && (1..=5_000_000).contains(&p.rounds) && p.salt.len() == 16 && p.hash.len() == 64).then_some(p)
    }
}

#[derive(Clone, Default)]
struct State {
    on: bool,
    /// Wallet und Handel auch über das Heimnetz
    money: bool,
    pass: Option<Pass>,
    /// Das zuletzt übernommene Passwort aus LBRY_UI_PASSWORD. Nur wenn es sich ändert, ersetzt es das eingestellte.
    env: Option<Pass>,
}

fn state_parse(t: &str) -> State {
    let mut s = State::default();
    for l in t.lines() {
        match l.split_once(' ') {
            Some(("on", v)) => s.on = v.trim() == "1",
            Some(("money", v)) => s.money = v.trim() == "1",
            Some(("pass", v)) => s.pass = Pass::parse(v.trim()),
            Some(("env", v)) => s.env = Pass::parse(v.trim()),
            _ => {}
        }
    }
    s
}

fn state_text(s: &State) -> String {
    let mut t = format!("on {}\nmoney {}\n", s.on as u8, s.money as u8);
    for (k, p) in [("pass", &s.pass), ("env", &s.env)] {
        if let Some(p) = p {
            t.push_str(&format!("{k} {}\n", p.line()));
        }
    }
    t
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
static CHANGED: Condvar = Condvar::new();

fn state() -> State {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(|| state_parse(&std::fs::read_to_string(FILE).unwrap_or_default())).clone()
}

fn save(s: State) -> Result<(), String> {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    crate::guest::write_private(FILE, &state_text(&s))?;
    *g = Some(s);
    CHANGED.notify_all();
    Ok(())
}

/// Geht es auf diesem Gerät überhaupt? Auf dem Handy nicht (jede App im WLAN sähe den Port) und nicht im anonymen Betrieb.
fn possible() -> bool {
    !crate::limits::phone() && !crate::anon::on()
}

pub fn on() -> bool {
    let s = state();
    s.on && s.pass.is_some() && possible()
}

pub fn money() -> bool {
    state().money
}

fn good_password(pw: &str) -> Result<(), String> {
    let n = pw.chars().count();
    if n < MIN_LEN {
        return Err(format!("Das Passwort braucht mindestens {MIN_LEN} Zeichen"));
    }
    if pw.len() > MAX_LEN * 4 || n > MAX_LEN {
        return Err("Das Passwort ist zu lang".into());
    }
    Ok(())
}

// ------------------------------------------------------------------ Anmeldungen

#[derive(Clone, PartialEq, Debug)]
struct Login {
    /// SHA-256 des Schlüssels im Cookie
    hash: String,
    since: u64,
    /// Tag (seit 1970) der letzten Benutzung
    day: u64,
    name: String,
}

static ACTIVE: Mutex<Option<Vec<Login>>> = Mutex::new(None);

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn logins_parse(t: &str, today: u64) -> Vec<Login> {
    t.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let x = Login { hash: f.first()?.to_string(), since: f.get(1)?.parse().ok()?, day: f.get(2)?.parse().ok()?, name: f.get(3).unwrap_or(&"").to_string() };
            (x.hash.len() == 64 && x.day + KEEP_DAYS >= today).then_some(x)
        })
        .take(MAX_LOGINS)
        .collect()
}

fn with_logins<T>(f: impl FnOnce(&mut Vec<Login>) -> (T, bool)) -> T {
    let mut g = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
    let v = g.get_or_insert_with(|| logins_parse(&std::fs::read_to_string(LOGINS).unwrap_or_default(), now() / 86_400));
    let (r, dirty) = f(v);
    if dirty {
        let t: String = v.iter().map(|x| format!("{}\t{}\t{}\t{}\n", x.hash, x.since, x.day, x.name)).collect();
        if let Err(e) = crate::guest::write_private(LOGINS, &t) {
            eprintln!("heimnetz: Anmeldungen nicht gespeichert: {e}");
        }
    }
    r
}

/// „Chrome, Android“ aus der Kennung des Browsers, damit man die Geräte in der Liste auseinanderhält.
fn device(agent: &str) -> String {
    let has = |s: &str| agent.contains(s);
    let sys = if has("iPhone") {
        "iPhone"
    } else if has("iPad") {
        "iPad"
    } else if has("Android") {
        "Android"
    } else if has("Windows") {
        "Windows"
    } else if has("Mac OS X") {
        "Mac"
    } else if has("Linux") {
        "Linux"
    } else {
        ""
    };
    let br = if has("Firefox/") || has("FxiOS/") {
        "Firefox"
    } else if has("Edg/") || has("EdgA/") {
        "Edge"
    } else if has("OPR/") {
        "Opera"
    } else if has("SamsungBrowser/") {
        "Samsung Internet"
    } else if has("Chrome/") || has("CriOS/") {
        "Chrome"
    } else if has("Safari/") {
        "Safari"
    } else {
        "Browser"
    };
    if sys.is_empty() { br.to_string() } else { format!("{br}, {sys}") }
}

fn cookie_of(cookie: &str) -> Option<&str> {
    cookie.split(';').find_map(|p| p.trim().strip_prefix(COOKIE).and_then(|v| v.strip_prefix('='))).filter(|t| t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Gehört das Cookie zu einer gültigen Anmeldung?
pub fn session_ok(cookie: &str) -> bool {
    let Some(tok) = cookie_of(cookie) else { return false };
    let (h, today) = (to_hex(&sha256(tok.as_bytes())), now() / 86_400);
    with_logins(|v| {
        let n = v.len();
        v.retain(|x| x.day + KEEP_DAYS >= today);
        let mut dirty = n != v.len();
        let hit = match v.iter_mut().find(|x| crate::guest::ct_eq(&x.hash, &h)) {
            Some(x) => {
                dirty |= x.day != today;
                x.day = today;
                true
            }
            None => false,
        };
        (hit, dirty)
    })
}

/// Meldet ein Gerät ab: das mit diesem Cookie, das mit dieser Kennung oder alle.
pub fn logout(cookie: Option<&str>, id: Option<&str>) {
    let h = cookie.and_then(cookie_of).map(|t| to_hex(&sha256(t.as_bytes())));
    with_logins(|v| {
        let n = v.len();
        match (&h, id) {
            (Some(h), _) => v.retain(|x| x.hash != *h),
            (None, Some(i)) => v.retain(|x| !x.hash.starts_with(i)),
            _ if cookie.is_none() => v.clear(),
            _ => {}
        }
        ((), n != v.len())
    })
}

static TRIES: Mutex<Option<HashMap<IpAddr, (u32, Instant)>>> = Mutex::new(None);
/// Nur eine Prüfung zur Zeit: Sie kostet absichtlich Rechenzeit.
static CHECKING: Mutex<()> = Mutex::new(());

fn pause(fails: u32) -> u64 {
    if fails < FREE_TRIES {
        return 0;
    }
    (30u64 << (fails - FREE_TRIES).min(5)).min(900)
}

/// Wie lange diese Adresse noch warten muss (Sekunden).
fn wait_for(ip: IpAddr) -> u64 {
    let g = TRIES.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref().and_then(|m| m.get(&ip)).map(|(n, t)| pause(*n).saturating_sub(t.elapsed().as_secs())).unwrap_or(0)
}

fn failed(ip: IpAddr) {
    let mut g = TRIES.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    m.retain(|_, (_, t)| t.elapsed() < Duration::from_secs(3600));
    let e = m.entry(ip).or_insert((0, Instant::now()));
    *e = (e.0 + 1, Instant::now());
}

pub enum Enter {
    /// Schlüssel für das Cookie
    In(String),
    Wrong,
    /// Zu viele Versuche: noch so viele Sekunden warten
    Wait(u64),
}

/// Stimmt das Passwort? Sonst kommt zurück, was der Anfragende erfährt.
fn check(ip: IpAddr, pw: &str) -> Result<(), Enter> {
    let w = wait_for(ip);
    if w > 0 {
        return Err(Enter::Wait(w));
    }
    let _one = CHECKING.lock().unwrap_or_else(|e| e.into_inner());
    let Some(p) = state().pass else { return Err(Enter::Wrong) };
    if pw.len() > MAX_LEN * 4 || !p.ok(pw) {
        failed(ip);
        return Err(match wait_for(ip) {
            0 => Enter::Wrong,
            w => Enter::Wait(w),
        });
    }
    if let Some(m) = TRIES.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        m.remove(&ip);
    }
    Ok(())
}

/// Anmeldung ohne Cookie, wie git sie kann: „Basic <base64 von name:passwort>“. Der Name ist beliebig.
pub fn basic_ok(ip: IpAddr, auth: &str) -> bool {
    let Some(b) = auth.trim().split_once(' ').filter(|(k, _)| k.eq_ignore_ascii_case("basic")).and_then(|(_, v)| crate::claim::base64_decode(v.trim()).ok()) else { return false };
    let Ok(t) = String::from_utf8(b) else { return false };
    t.split_once(':').is_some_and(|(_, pw)| check(ip, pw).is_ok())
}

pub fn login(ip: IpAddr, pw: &str, agent: &str) -> Enter {
    if let Err(e) = check(ip, pw) {
        return e;
    }
    let Ok(raw) = crate::vault::random_bytes(32) else { return Enter::Wrong };
    let tok = to_hex(&raw);
    let t = now();
    with_logins(|v| {
        while v.len() >= MAX_LOGINS {
            // Das am längsten unbenutzte Gerät weicht
            let i = v.iter().enumerate().min_by_key(|(_, x)| (x.day, x.since)).map(|(i, _)| i).unwrap_or(0);
            v.remove(i);
        }
        v.push(Login { hash: to_hex(&sha256(tok.as_bytes())), since: t, day: t / 86_400, name: device(agent) });
        ((), true)
    });
    println!("heimnetz: angemeldet von {ip}");
    Enter::In(tok)
}

pub fn cookie_line(tok: &str) -> String {
    format!("Set-Cookie: {COOKIE}={tok}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}\r\n", KEEP_DAYS * 86_400)
}

// ------------------------------------------------------------------ Wer darf herein, und womit

/// Adresse aus einem privaten Netz: Heimnetz, dieses Gerät, Docker oder ein VPN wie Tailscale (100.64.0.0/10).
pub fn is_home(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => {
            let o = a.octets();
            a.is_private() || a.is_loopback() || a.is_link_local() || (o[0] == 100 && (64..128).contains(&o[1]))
        }
        IpAddr::V6(a) => a.to_ipv4_mapped().map(|m| is_home(IpAddr::V4(m))).unwrap_or(false),
    }
}

/// `Origin` einer Anfrage passt zur Adresse, unter der die Seite geöffnet ist. https kommt vor, wenn ein Proxy davor sitzt.
pub fn same_origin(origin: &str, host: &str) -> bool {
    let o = origin.trim().to_ascii_lowercase();
    o.strip_prefix("http://").or_else(|| o.strip_prefix("https://")).is_some_and(|o| !o.is_empty() && o == host.trim().to_ascii_lowercase())
}

/// Felder, in denen ein Passwort, die 12 Wörter oder eine Wallet-Datei steckt. Dieselbe Liste steht in `04-heimnetz.js`.
const SECRET_FIELDS: &[&str] = &["pw", "password", "oldpw", "old", "new", "words", "src", "kdf"];
/// Wege, die ein Geheimnis zurückgeben oder Rechte vergeben.
const SECRET_PATHS: &[&str] = &["/api/wallet/create", "/api/wallet/restore", "/api/wallet/reset", "/api/wallet/reveal", "/api/wallet/remove", "/api/wallet/password", "/api/kdf/account/", "/api/agent/"];

/// Wege, die Geld bewegen oder den Kanal ändern. Ist das Wallet entsperrt, gehen sie auch ohne Passwort.
const MONEY_PATHS: &[&str] = &[
    "/api/wallet/send", "/api/wallet/switch", "/api/wallet/name", "/api/wallet/channels/import", "/api/tip/send", "/api/unsupport/send", "/api/update/send", "/api/abandon/send", "/api/buy/send", "/api/repost/send", "/api/channel/create",
    "/api/channel/edit/send", "/api/publish/create", "/api/playlist/create", "/api/yt/start", "/api/kdf/start", "/api/kdf/stop", "/api/kdf/trade/order", "/api/kdf/trade/cancel", "/api/kdf/trade/unlock",
    "/api/kdf/trade/recover", "/api/kdf/trade/withdraw", "/api/market/announce",
];

/// Trägt diese Anfrage ein Geheimnis durchs Heimnetz, oder bewegt sie Geld?
pub fn secret(base: &str, body: &str) -> bool {
    if SECRET_PATHS.iter().chain(MONEY_PATHS).any(|p| base.starts_with(p)) {
        return true;
    }
    if !body.trim_start().starts_with('{') {
        return false;
    }
    let Ok(j) = crate::hub::parse_json(body) else { return false };
    SECRET_FIELDS.iter().any(|k| j.get(k).and_then(|x| x.as_str().map(|v| !v.is_empty())).unwrap_or(false))
}

pub const NO_MONEY: &str = "Im Heimnetz gesperrt: Zahlungen, Passwörter und die 12 Wörter gingen hier unverschlüsselt durchs WLAN. Öffne dafür die Oberfläche auf dem Gerät selbst oder erlaube es unter Einstellungen, Zugriff.";

thread_local! {
    static HERE: Cell<Option<IpAddr>> = const { Cell::new(None) };
}

/// Kam die Verbindung dieses Threads über den Port im Heimnetz? Dann ihre Adresse.
pub fn here() -> Option<IpAddr> {
    HERE.get()
}

// ------------------------------------------------------------------ Der Port

static LISTENING: AtomicBool = AtomicBool::new(false);
static CONNS: AtomicUsize = AtomicUsize::new(0);
static PROBLEM: Mutex<String> = Mutex::new(String::new());

/// Passwort aus der Umgebung übernehmen (Docker): Ist LBRY_UI_PASSWORD da, ist der Zugang nach jedem Start an, denn dort gibt es keinen
/// anderen. Ist die Variable leer und gibt es noch kein Passwort, denkt sich der Node eines aus und schreibt es ins Protokoll.
fn from_env() {
    let Ok(v) = std::env::var("LBRY_UI_PASSWORD") else { return };
    let pw = v.trim().to_string();
    let mut s = state();
    if s.pass.is_some() && !s.on {
        s.on = true;
        let _ = save(s.clone());
    }
    if pw.is_empty() {
        if s.pass.is_none() {
            let Ok(r) = crate::vault::random_bytes(10) else { return };
            // ohne Zeichen, die man leicht verwechselt
            const ABC: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
            let own: String = r.iter().map(|b| ABC[(*b % 32) as usize] as char).collect();
            let own = format!("{}-{}", &own[..5], &own[5..]);
            if set_password_in(&mut s, &own).is_ok() {
                s.on = true;
                if save(s).is_ok() {
                    println!("heimnetz: Passwort für die Oberfläche (password for the interface): {own}");
                    println!("heimnetz: Ändern unter Einstellungen, Zugriff (change it under Settings, Access)");
                }
            }
        }
        return;
    }
    if s.env.as_ref().is_some_and(|p| p.ok(&pw)) {
        return;
    }
    if let Err(e) = good_password(&pw) {
        eprintln!("heimnetz: LBRY_UI_PASSWORD nicht übernommen: {e}");
        return;
    }
    if set_password_in(&mut s, &pw).is_ok() {
        s.env = s.pass.clone();
        s.on = true;
        match save(s) {
            Ok(()) => println!("heimnetz: Passwort aus LBRY_UI_PASSWORD übernommen"),
            Err(e) => eprintln!("heimnetz: Passwort nicht gespeichert: {e}"),
        }
        logout(None, None);
    }
}

fn set_password_in(s: &mut State, pw: &str) -> Result<(), String> {
    s.pass = Some(Pass::new(pw, ROUNDS)?);
    Ok(())
}

/// Zählt eine offene Verbindung und gibt den Platz auch dann frei, wenn die Antwort abbricht.
struct Conn;
impl Drop for Conn {
    fn drop(&mut self) {
        CONNS.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Läuft, solange der Node läuft: öffnet den Port, sobald der Zugang an ist, und schließt ihn beim Ausschalten.
pub fn run(serve: fn(TcpStream)) {
    if !possible() {
        return;
    }
    from_env();
    state();
    loop {
        // Im selben Schloss prüfen und warten, sonst ginge ein Einschalten genau dazwischen verloren
        let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
        while !g.as_ref().is_some_and(|s| s.on && s.pass.is_some()) {
            g = CHANGED.wait(g).unwrap_or_else(|e| e.into_inner());
        }
        drop(g);
        let l = match TcpListener::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, port())) {
            Ok(l) => l,
            Err(e) => {
                let t = format!("Port {} ist belegt", port());
                eprintln!("heimnetz: {t}: {e}");
                *PROBLEM.lock().unwrap_or_else(|e| e.into_inner()) = t;
                let g = STATE.lock().unwrap_or_else(|e| e.into_inner());
                drop(CHANGED.wait_timeout(g, Duration::from_secs(20)));
                continue;
            }
        };
        PROBLEM.lock().unwrap_or_else(|e| e.into_inner()).clear();
        crate::deliver::fast_send(&l);
        LISTENING.store(true, Ordering::Relaxed);
        let own = crate::portmap::local_v4().filter(|a| is_home(IpAddr::V4(*a)) && !a.is_loopback());
        println!("heimnetz: Oberfläche (interface): http://{}:{}", own.map(|a| a.to_string()).unwrap_or_else(|| "127.0.0.1".into()), port());
        for s in l.incoming() {
            if !on() {
                break;
            }
            let Ok(s) = s else {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };
            let Ok(ip) = s.peer_addr().map(|a| a.ip()) else { continue };
            // Fremde Adressen bekommen keine Antwort: Von außen soll der Port aussehen, als sei er zu.
            if !is_home(ip) || CONNS.load(Ordering::Relaxed) >= MAX_CONNS {
                continue;
            }
            CONNS.fetch_add(1, Ordering::Relaxed);
            crate::thr::spawn(move || {
                let _one = Conn;
                HERE.set(Some(ip));
                serve(s);
            });
        }
        LISTENING.store(false, Ordering::Relaxed);
        println!("heimnetz: Port {} geschlossen", port());
    }
}

/// Weckt die Annahme auf, damit sie das Ausschalten bemerkt.
fn wake() {
    if LISTENING.load(Ordering::Relaxed) {
        let _ = TcpStream::connect_timeout(&SocketAddrV4::new(Ipv4Addr::LOCALHOST, port()).into(), Duration::from_secs(2));
    }
}

// ------------------------------------------------------------------ Für die Oberfläche

pub fn json() -> String {
    let s = state();
    let open = s.on && s.pass.is_some() && possible();
    let own = crate::portmap::local_v4().filter(|a| is_home(IpAddr::V4(*a)) && !a.is_loopback());
    let list = with_logins(|v| {
        (v.iter().rev().map(|x| format!("{{\"id\":\"{}\",\"name\":{},\"since\":{},\"day\":{}}}", &x.hash[..12], json_str(&x.name), x.since, x.day * 86_400)).collect::<Vec<_>>().join(","), false)
    });
    format!(
        "{{\"ok\":true,\"possible\":{},\"on\":{open},\"password\":{},\"money\":{},\"port\":{},\"listening\":{},\"url\":{},\"here\":{},\"problem\":{},\"logins\":[{list}]}}",
        possible(),
        s.pass.is_some(),
        s.money,
        port(),
        LISTENING.load(Ordering::Relaxed),
        own.map(|a| json_str(&format!("http://{a}:{}", port()))).unwrap_or_else(|| "null".into()),
        here().is_some(),
        json_str(&PROBLEM.lock().unwrap_or_else(|e| e.into_inner()))
    )
}

/// Änderung aus der Oberfläche. Vom Heimnetz aus verlangen ein neues Passwort und das Freigeben der Wallet das bisherige Passwort.
pub fn change(body: &str) -> Result<(), String> {
    if !possible() {
        return Err("Auf diesem Gerät geht das nicht".into());
    }
    let j = crate::hub::parse_json(body).map_err(|_| "Anfrage ungültig".to_string())?;
    let flag = |k: &str| j.get(k).map(|x| matches!(x, crate::hub::Json::Bool(true)));
    let text = |k: &str| j.get(k).and_then(|x| x.as_str().map(|v| v.to_string())).unwrap_or_default();
    let mut s = state();
    let fresh = text("key");
    if let (Some(ip), true) = (here(), !fresh.is_empty() || flag("money") == Some(true)) {
        let w = wait_for(ip);
        if w > 0 {
            return Err(format!("Zu viele Versuche. Warte noch {w} Sekunden."));
        }
        let _one = CHECKING.lock().unwrap_or_else(|e| e.into_inner());
        if !s.pass.as_ref().is_some_and(|p| p.ok(&text("now"))) {
            failed(ip);
            return Err("Das bisherige Passwort stimmt nicht".into());
        }
    }
    if !fresh.is_empty() {
        good_password(&fresh)?;
        set_password_in(&mut s, &fresh)?;
    }
    if let Some(m) = flag("money") {
        s.money = m;
    }
    if let Some(o) = flag("on") {
        if o && s.pass.is_none() {
            return Err("Lege zuerst ein Passwort fest".into());
        }
        s.on = o;
    }
    let off = !s.on;
    save(s)?;
    if !fresh.is_empty() {
        logout(None, None);
    }
    if off {
        wake();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v4(a: &str) -> IpAddr {
        a.parse().unwrap()
    }

    #[test]
    fn git_ohne_richtige_angaben() {
        let ip = v4("192.168.7.7");
        for a in ["", "Basic", "Basic !!", "Bearer bmFtZTpwdw==", "Basic bmFtZQ=="] {
            assert!(!basic_ok(ip, a), "{a}");
        }
    }

    #[test]
    fn nur_private_adressen() {
        for a in ["192.168.1.20", "10.0.0.5", "172.17.0.1", "172.31.255.1", "127.0.0.1", "169.254.3.4", "100.64.0.1", "100.127.9.9"] {
            assert!(is_home(v4(a)), "{a}");
        }
        for a in ["8.8.8.8", "172.32.0.1", "100.63.0.1", "100.128.0.1", "192.169.0.1", "11.0.0.1", "2001:db8::1", "fe80::1"] {
            assert!(!is_home(v4(a)), "{a}");
        }
        assert!(is_home(v4("::ffff:192.168.1.5")) && !is_home(v4("::ffff:1.1.1.1")));
    }

    #[test]
    fn passwort_und_datei() {
        let p = Pass::new("richtig lang", 1000).unwrap();
        assert!(p.ok("richtig lang") && !p.ok("richtig lan") && !p.ok(""));
        let s = State { on: true, money: false, pass: Some(p.clone()), env: None };
        let t = state_text(&s);
        assert!(!t.contains("richtig"));
        let r = state_parse(&t);
        assert!(r.on && !r.money && r.pass == Some(p) && r.env.is_none());
        // Kaputte Zeilen ergeben kein Passwort, der Zugang bleibt damit zu
        assert!(state_parse("on 1\npass 1000 zz yy\n").pass.is_none());
        assert!(state_parse("on 1\npass 0 00112233445566778899aabbccddeeff 00\n").pass.is_none());
        assert!(good_password("kurz").is_err() && good_password("gerade so").is_ok() && good_password(&"x".repeat(200)).is_err());
    }

    #[test]
    fn anmeldungen_verfallen_und_bleiben_lesbar() {
        let h = "ab".repeat(32);
        let t = format!("{h}\t100\t200\tChrome, Android\nkaputt\n{h}\t100\t90\talt\n");
        let v = logins_parse(&t, 200);
        assert_eq!(v, vec![Login { hash: h, since: 100, day: 200, name: "Chrome, Android".into() }]);
        assert_eq!(cookie_of("a=b; lbry_home=zz"), None);
        let c = format!("x=1; lbry_home={}", "0f".repeat(32));
        assert_eq!(cookie_of(&c), Some("0f".repeat(32).as_str()));
        assert_eq!(cookie_of(&format!("lbry_homes={}", "0f".repeat(32))), None);
    }

    #[test]
    fn pausen_wachsen() {
        assert_eq!([0, 4, 5, 6, 7, 9, 10, 40].map(pause), [0, 0, 30, 60, 120, 480, 900, 900]);
    }

    #[test]
    fn ursprung_muss_genau_passen() {
        assert!(same_origin("http://192.168.1.20:5582", "192.168.1.20:5582"));
        assert!(same_origin("http://NAS:5582", "nas:5582"));
        assert!(!same_origin("http://192.168.1.20", "192.168.1.20:5582"));
        assert!(same_origin("https://nas.example", "nas.example"));
        assert!(!same_origin("null", "null") && !same_origin("http://", ""));
        assert!(!same_origin("http://fremd.example", "192.168.1.20:5582"));
    }

    #[test]
    fn geheimnisse_erkennen() {
        for (p, b) in [
            ("/api/wallet/unlock", "{\"pw\":\"x\"}"),
            ("/api/publish/create", "{\"title\":\"a\",\"pw\":\"geheim\"}"),
            ("/api/kdf/start", "{\"password\":\"geheim\"}"),
            ("/api/kdf/account/restore", "{}"),
            ("/api/wallet/create", ""),
            ("/api/wallet/restore", ""),
            ("/api/agent/new", "{\"label\":\"a\",\"scope\":\"op\"}"),
            ("/api/wallet/channels/import", "{\"src\":\"viele wörter\"}"),
            // Geld und Kanal auch ohne Passwort im Körper: Das Wallet kann entsperrt sein
            ("/api/wallet/send", "{\"to\":\"b\",\"amount\":1}"),
            ("/api/tip/send", "{}"),
            ("/api/publish/create", "{\"title\":\"a\"}"),
            ("/api/kdf/trade/order", "{}"),
            ("/api/kdf/start", "{}"),
        ] {
            assert!(secret(p, b), "{p}");
        }
        for (p, b) in [
            ("/api/settings", "{\"peer_daily_gb\":\"4\"}"),
            ("/api/get/ab", ""),
            ("/api/publish/preview", "{\"title\":\"a\",\"pw\":\"\"}"),
            ("/api/tip/preview", "{}"),
            ("/api/wallet/lock", ""),
            ("/api/kdf/trade/lock", "{}"),
            ("/api/pins/add", "{\"sd\":\"ab\"}"),
            ("/api/feed/post", "{\"text\":\"new password\"}"),
        ] {
            assert!(!secret(p, b), "{p}");
        }
    }

    #[test]
    fn geraete_erkennen() {
        assert_eq!(device("Mozilla/5.0 (Linux; Android 14; SM-S911B) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Mobile Safari/537.36"), "Chrome, Android");
        assert_eq!(device("Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1 Version/18.0 Mobile/15E148 Safari/604.1"), "Safari, iPhone");
        assert_eq!(device("Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:132.0) Gecko/20100101 Firefox/132.0"), "Firefox, Windows");
        assert_eq!(device("curl/8"), "Browser");
    }
}
