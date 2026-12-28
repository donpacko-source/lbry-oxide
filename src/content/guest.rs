//! Gast-Zugang: ein zweiter, öffentlicher Port, über den jemand mit einem Link die Oberfläche nur LESEND nutzen kann
//! (stöbern, suchen, Videos ansehen). Wallet, Einstellungen, Hochladen und alles, was etwas verändert, bleibt
//! gesperrt. Der Schutz sitzt hier auf dem Server: nur Routen aus `route_allowed` kommen durch, alles andere
//! wird abgewiesen, egal was die Seite schickt. Der Link enthält einen Zufallscode, den man jederzeit sperren kann.
//! Dieses Modul benutzt nur die Standardbibliothek und lässt sich deshalb einzeln testen.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

pub const COOKIE: &str = "lbg";
/// Gleichzeitige Gast-Verbindungen insgesamt.
pub const MAX_CONNS: usize = 24;
/// Gleichzeitige Datei-Ströme (Videos) für Gäste.
pub const MAX_STREAMS: usize = 8;
/// Davon höchstens so viele pro Besucher-Adresse.
pub const MAX_STREAMS_PER_IP: usize = 2;
/// Wie viele neue Downloads Gäste pro Tag auf der Node auslösen dürfen.
pub const MAX_GETS_PER_DAY: u32 = 100;
/// Und pro Besucher-Adresse.
pub const MAX_GETS_PER_IP: u32 = 10;
/// Falsche Codes pro Minute und Adresse, danach Pause.
pub const MAX_BAD_PER_MIN: u32 = 10;

pub fn port() -> u16 {
    std::env::var("LBRY_GUEST_PORT").ok().and_then(|v| v.trim().parse::<u16>().ok()).filter(|p| *p > 1023).unwrap_or(5581)
}

pub fn file() -> String {
    std::env::var("LBRY_GUEST_FILE").unwrap_or_else(|_| "guest_token.txt".to_string())
}

/// 48 Hex-Zeichen = 192 Bit Zufall.
pub fn valid_token(t: &str) -> bool {
    t.len() == 48 && t.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub fn token() -> Option<String> {
    let t = std::fs::read_to_string(file()).ok()?.trim().to_string();
    if valid_token(&t) { Some(t) } else { None }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Neuen Code erzeugen (der alte wird damit ungültig) und privat speichern.
pub fn create() -> Result<String, String> {
    let t = hex(&crate::vault::random_bytes(24)?);
    write_private(&file(), &t)?;
    Ok(t)
}

/// Gast-Zugang sperren.
pub fn revoke() {
    let _ = std::fs::remove_file(file());
}

pub fn write_private(path: &str, text: &str) -> Result<(), String> {
    use std::io::Write;
    let tmp = format!("{path}.tmp");
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    let mut f = o.open(&tmp).map_err(|e| format!("Datei anlegen: {e}"))?;
    f.write_all(text.as_bytes()).map_err(|e| format!("schreiben: {e}"))?;
    f.sync_all().map_err(|e| format!("schreiben: {e}"))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("umbenennen: {e}"))
}

/// Vergleich ohne frühen Abbruch.
pub fn ct_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Stimmt der Code im Cookie-Header (`a=1; lbg=...`)?
pub fn cookie_ok(cookie_header: &str, token: &str) -> bool {
    cookie_header
        .split(';')
        .filter_map(|p| p.trim().split_once('='))
        .any(|(k, v)| k == COOKIE && ct_eq(v.trim(), token))
}

/// Query-Teil eines Einladungslinks (`v=..&t=..`), der an die Startseite durchgereicht wird. Nur harmlose Zeichen
/// und begrenzte Länge, sonst leer. So kann der Link nichts in den Weiterleitungs-Header einschleusen.
pub fn safe_query(q: &str) -> String {
    let ok = q.len() <= 1500 && q.bytes().all(|b| b.is_ascii_alphanumeric() || b"%=&_.-~".contains(&b));
    if ok { q.to_string() } else { String::new() }
}

/// Kurzlinks fürs Teilen: `/g/<code>/<kurz>` statt eines langen Links mit Titel und Bild-Adresse. Die Angaben liegen im Node.
const SHARE_FILE: &str = "share_links.tsv";
const SHARE_MAX: usize = 2000;

fn share_clean(s: &str, n: usize) -> String {
    s.chars().filter(|c| !c.is_control()).take(n).collect::<String>().trim().to_string()
}

/// Merkt ein Video zum Teilen. Gibt die Kurzkennung zurück.
pub fn share_save(sd: &str, title: &str, thumb: &str, claim: &str, size: u64) -> Option<String> {
    if sd.len() != 96 || !sd.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let id = sd[..12].to_ascii_lowercase();
    let title = share_clean(title, 100);
    let thumb = if thumb.starts_with("https://") && thumb.len() <= 400 && !thumb.chars().any(|c| c.is_whitespace() || c.is_control() || "\"'<>\\".contains(c)) {
        thumb.to_string()
    } else {
        String::new()
    };
    let claim = if claim.len() == 40 && claim.bytes().all(|b| b.is_ascii_hexdigit()) { claim.to_ascii_lowercase() } else { String::new() };
    let mut lines: Vec<String> = std::fs::read_to_string(SHARE_FILE)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.starts_with(&format!("{id}\t")))
        .map(|l| l.to_string())
        .collect();
    lines.push(format!("{id}\t{}\t{size}\t{claim}\t{title}\t{thumb}", sd.to_ascii_lowercase()));
    if lines.len() > SHARE_MAX {
        let d = lines.len() - SHARE_MAX;
        lines.drain(0..d);
    }
    std::fs::write(SHARE_FILE, lines.join("\n") + "\n").ok()?;
    Some(id)
}

/// Angaben zu einer Kurzkennung: (sd_hash, Größe, Claim-ID, Titel, Bild).
pub fn share_get(id: &str) -> Option<(String, u64, String, String, String)> {
    if id.len() != 12 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let t = std::fs::read_to_string(SHARE_FILE).ok()?;
    for l in t.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() == 6 && f[0] == id.to_ascii_lowercase() {
            return Some((f[1].to_string(), f[2].parse().unwrap_or(0), f[3].to_string(), f[4].to_string(), f[5].to_string()));
        }
    }
    None
}

/// Darf ein Gast diese Anfrage stellen? Nur Lesen und Ansehen.
pub fn route_allowed(method: &str, path: &str) -> bool {
    let p = path.split('#').next().unwrap_or("");
    match method {
        "GET" => {
            p == "/"
                || p.starts_with("/?")
                || p == "/api/guest"
                || p == "/api/meta"
                || p.starts_with("/api/resolve?")
                || p.starts_with("/api/search?")
                || p.starts_with("/api/discover?")
                || p.starts_with("/api/channel?")
                || p.starts_with("/api/comments?")
                || p.starts_with("/api/views/public?")
                || p == "/api/price"
                || p == "/api/picks"
                || p == "/api/profile"
                || p.starts_with("/api/thumb?")
                || p.starts_with("/file/")
                // Skripte der Seite, auch mit Kennung in der Adresse
                || ["/ui/kern.js", "/ui/leser.js", "/i18n-en.js"].iter().filter_map(|n| p.strip_prefix(n)).any(|r| r.is_empty() || r.strip_prefix("?v=").is_some_and(|v| v.len() < 60 && v.bytes().all(|b| b.is_ascii_alphanumeric() || b"-&=".contains(&b))))
        }
        "POST" => p.starts_with("/api/get/"),
        _ => false,
    }
}

// ------------------------------------------------------------------ Grenzen
static CONNS: AtomicUsize = AtomicUsize::new(0);
static STREAMS: AtomicUsize = AtomicUsize::new(0);

pub struct Slot(&'static AtomicUsize);

impl Drop for Slot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

fn take(c: &'static AtomicUsize, max: usize) -> Option<Slot> {
    let n = c.fetch_add(1, Ordering::SeqCst);
    if n >= max {
        c.fetch_sub(1, Ordering::SeqCst);
        None
    } else {
        Some(Slot(c))
    }
}

pub fn take_conn() -> Option<Slot> {
    take(&CONNS, MAX_CONNS)
}

/// Platz für einen Datei-Strom, gesamt und pro Besucher-Adresse. Wird beim Fallenlassen frei.
pub struct StreamSlot {
    ip: String,
    _all: Slot,
}

static PER_IP: Mutex<Option<std::collections::HashMap<String, usize>>> = Mutex::new(None);

pub fn take_stream(ip: &str) -> Option<StreamSlot> {
    let all = take(&STREAMS, MAX_STREAMS)?;
    let mut g = PER_IP.lock().ok()?;
    let m = g.get_or_insert_with(Default::default);
    let n = m.entry(ip.to_string()).or_insert(0);
    if *n >= MAX_STREAMS_PER_IP {
        return None; // `all` wird hier wieder frei
    }
    *n += 1;
    Some(StreamSlot { ip: ip.to_string(), _all: all })
}

impl Drop for StreamSlot {
    fn drop(&mut self) {
        if let Ok(mut g) = PER_IP.lock() {
            if let Some(m) = g.as_mut() {
                if let Some(n) = m.get_mut(&self.ip) {
                    *n = n.saturating_sub(1);
                    if *n == 0 {
                        m.remove(&self.ip);
                    }
                }
            }
        }
    }
}

/// Zähler pro Tag.
pub struct DayCount {
    day: u64,
    n: u32,
}

impl DayCount {
    pub const fn new() -> Self {
        DayCount { day: 0, n: 0 }
    }
    /// `true`, wenn noch Platz ist (und zählt mit).
    pub fn hit(&mut self, day: u64, max: u32) -> bool {
        if self.day != day {
            self.day = day;
            self.n = 0;
        }
        if self.n >= max {
            return false;
        }
        self.n += 1;
        true
    }
}

static GETS: Mutex<DayCount> = Mutex::new(DayCount::new());

fn today() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86400).unwrap_or(0)
}

static GETS_IP: Mutex<Option<std::collections::HashMap<String, DayCount>>> = Mutex::new(None);

pub fn allow_get(ip: &str) -> bool {
    let day = today();
    {
        let Ok(mut g) = GETS_IP.lock() else { return false };
        let m = g.get_or_insert_with(Default::default);
        if m.len() > 4000 {
            m.clear();
        }
        if !m.entry(ip.to_string()).or_insert(DayCount::new()).hit(day, MAX_GETS_PER_IP) {
            return false;
        }
    }
    GETS.lock().map(|mut g| g.hit(day, MAX_GETS_PER_DAY)).unwrap_or(false)
}

/// Falsche Codes pro Adresse und Minute.
pub struct BadCount {
    min: u64,
    n: u32,
}

static BAD: Mutex<Option<std::collections::HashMap<String, BadCount>>> = Mutex::new(None);

fn minute() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 60).unwrap_or(0)
}

/// Meldet einen falschen Code; `false`, wenn die Adresse jetzt gesperrt ist.
pub fn bad_attempt(ip: &str) -> bool {
    let Ok(mut g) = BAD.lock() else { return false };
    let m = g.get_or_insert_with(Default::default);
    if m.len() > 2000 {
        let now = minute();
        m.retain(|_, v| v.min == now);
    }
    let now = minute();
    let e = m.entry(ip.to_string()).or_insert(BadCount { min: now, n: 0 });
    if e.min != now {
        e.min = now;
        e.n = 0;
    }
    e.n += 1;
    e.n <= MAX_BAD_PER_MIN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routen_nur_lesen() {
        assert!(route_allowed("GET", "/"));
        assert!(route_allowed("GET", "/api/discover?order=trending"));
        assert!(route_allowed("GET", "/file/abc?live=1"));
        assert!(route_allowed("GET", "/api/price"));
        assert!(!route_allowed("POST", "/api/price"));
        assert!(route_allowed("GET", "/api/picks"));
        assert!(route_allowed("GET", "/api/profile"));
        assert!(!route_allowed("GET", "/api/channel/list"));
        assert!(!route_allowed("POST", "/api/picks/add?kind=stream"));
        assert!(!route_allowed("POST", "/api/picks/del?id=a"));
        assert!(route_allowed("POST", "/api/get/abcdef"));
        assert!(route_allowed("GET", "/ui/leser.js") && route_allowed("GET", "/ui/leser.js?v=0123abcd-55&f=1"));
        for p in ["/ui/netz.js", "/ui/creator.js", "/ui/handel.js", "/ui/leser.js?x", "/ui/leser.js?v=../../api/settings", "/ui/../api/settings"] {
            assert!(!route_allowed("GET", p), "{p}");
        }
        for p in [
            "/api/wallet/state",
            "/api/wallet/send",
            "/api/settings",
            "/api/status",
            "/api/streams",
            "/api/upload/put?name=x",
            "/api/tip/send",
            "/api/subs/add?u=x",
            "/api/reflect/abc",
            "/api/streams/del/abc",
            "/api/pins/add",
            "/api/guest/create",
            "/api/comments/create",
            "/api/limit/5",
            "/api/visible/0",
            "/api/meta/x",
            "/api/resolvex?u=1",
        ] {
            assert!(!route_allowed("GET", p), "GET {p}");
            assert!(!route_allowed("POST", p), "POST {p}");
        }
        assert!(!route_allowed("DELETE", "/"));
        assert!(!route_allowed("POST", "/"));
        assert!(!route_allowed("POST", "/api/meta"));
    }

    #[test]
    fn query_wird_gefiltert() {
        assert_eq!(safe_query("v=ab12&t=Hallo%20Welt&s=100"), "v=ab12&t=Hallo%20Welt&s=100");
        assert_eq!(safe_query(""), "");
        assert_eq!(safe_query("a=b\r\nSet-Cookie: x"), "");
        assert_eq!(safe_query("a=<script>"), "");
        assert_eq!(safe_query("a='x'"), "");
        assert_eq!(safe_query(&"a".repeat(1501)), "");
        assert_eq!(safe_query(&"a".repeat(1500)).len(), 1500);
    }

    #[test]
    fn code_und_cookie() {
        let t = "0123456789abcdef0123456789abcdef0123456789abcdef";
        assert!(valid_token(t));
        assert!(!valid_token("zz"));
        assert!(!valid_token(&t.to_uppercase()));
        assert!(cookie_ok(&format!("x=1; lbg={t}; y=2"), t));
        assert!(cookie_ok(&format!("lbg={t}"), t));
        assert!(!cookie_ok("lbg=falsch", t));
        assert!(!cookie_ok(&format!("xlbg={t}"), t));
        assert!(!cookie_ok("", t));
        assert!(ct_eq("abc", "abc"));
        assert!(!ct_eq("abc", "abd"));
        assert!(!ct_eq("abc", "ab"));
    }

    #[test]
    fn grenzen() {
        let a = take_stream("1.1.1.1").unwrap();
        let b = take_stream("1.1.1.1").unwrap();
        assert!(take_stream("1.1.1.1").is_none(), "pro Adresse nur {MAX_STREAMS_PER_IP}");
        drop(b);
        let c = take_stream("1.1.1.1").expect("frei nach drop");
        let mut v = Vec::new();
        for i in 0..(MAX_STREAMS - 2) {
            v.push(take_stream(&format!("2.2.2.{i}")).expect("andere Adressen"));
        }
        assert!(take_stream("3.3.3.3").is_none(), "gesamt voll");
        drop(v);
        drop((a, c));
        assert!(take_stream("3.3.3.3").is_some());

        for _ in 0..MAX_GETS_PER_IP {
            assert!(allow_get("4.4.4.4"));
        }
        assert!(!allow_get("4.4.4.4"));

        let mut d = DayCount::new();
        for _ in 0..3 {
            assert!(d.hit(5, 3));
        }
        assert!(!d.hit(5, 3));
        assert!(d.hit(6, 3));

        for _ in 0..MAX_BAD_PER_MIN {
            assert!(bad_attempt("9.9.9.9"));
        }
        assert!(!bad_attempt("9.9.9.9"));
        assert!(bad_attempt("8.8.8.8"));
    }

    #[test]
    fn erzeugen_lesen_sperren() {
        let dir = std::env::temp_dir().join(format!("guest-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let f = dir.join("g.txt");
        std::env::set_var("LBRY_GUEST_FILE", f.to_str().unwrap());
        assert!(token().is_none());
        let t = create().unwrap();
        assert!(valid_token(&t));
        assert_eq!(token().as_deref(), Some(t.as_str()));
        let t2 = create().unwrap();
        assert_ne!(t, t2);
        revoke();
        assert!(token().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
