//! Client für LBRY-Wallet-Server ("Hub", Electrum-Protokoll 1.2): Claims auflösen und suchen.
//!
//! Zeilenweises JSON-RPC über TCP. Jede Antwort wird gegen die gelieferte Transaktion
//! geprüft (siehe `claim::verify_and_build`). Mehrere Server werden der Reihe nach
//! versucht; eigene Liste über LBRY_HUBS (kommagetrennt, `host:port`). Antwortet keiner davon,
//! springen selbst gefundene ein (`hubfind.rs`).
//!
//! Hinweis zur Vertrauensstellung: Der Hub weiß, welche URL gefragt wird. Er kann
//! außerdem einen veralteten oder nicht-aktiven Claim liefern, denn der Claimtrie-
//! Zustand ist aus der Antwort allein nicht beweisbar. Merkle-Beweis und Header
//! kommen im nächsten Schritt.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use crate::claim::{self, Resolved};

const DEFAULT_HUBS: &str = "a-hub1.odysee.com:50001,hub.lbry.grin.io:50001";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(6);
const CALL_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_LINE: usize = 8 * 1024 * 1024;
/// So viele Treffer bestellen wir höchstens auf einmal. Der Hub kennt dafür nur `limit`: Alles andere (`page_size` heißt es in der alten
/// API) überliest er und schickt dann 10.
pub const MAX_SEARCH: usize = 20;

// ------------------------------------------------------------------ minimales JSON
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(v) => v.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }
}

struct P<'a> {
    b: &'a [u8],
    i: usize,
    depth: u32,
}

impl<'a> P<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\r' | b'\n') {
            self.i += 1;
        }
    }
    fn value(&mut self) -> Result<Json, String> {
        self.depth += 1;
        if self.depth > 32 {
            return Err("JSON zu tief verschachtelt".to_string());
        }
        self.ws();
        let c = *self.b.get(self.i).ok_or("JSON: Ende")?;
        let r = match c {
            b'{' => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    self.ws();
                    if self.b.get(self.i) == Some(&b'}') {
                        self.i += 1;
                        break;
                    }
                    let k = match self.value()? {
                        Json::Str(s) => s,
                        _ => return Err("JSON: Schlüssel kein Text".to_string()),
                    };
                    self.ws();
                    if self.b.get(self.i) != Some(&b':') {
                        return Err("JSON: ':' erwartet".to_string());
                    }
                    self.i += 1;
                    v.push((k, self.value()?));
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {}
                        _ => return Err("JSON: ',' oder '}' erwartet".to_string()),
                    }
                }
                Json::Obj(v)
            }
            b'[' => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    self.ws();
                    if self.b.get(self.i) == Some(&b']') {
                        self.i += 1;
                        break;
                    }
                    v.push(self.value()?);
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {}
                        _ => return Err("JSON: ',' oder ']' erwartet".to_string()),
                    }
                }
                Json::Arr(v)
            }
            b'"' => Json::Str(self.string()?),
            b't' | b'f' | b'n' => {
                let rest = &self.b[self.i..];
                if rest.starts_with(b"true") {
                    self.i += 4;
                    Json::Bool(true)
                } else if rest.starts_with(b"false") {
                    self.i += 5;
                    Json::Bool(false)
                } else if rest.starts_with(b"null") {
                    self.i += 4;
                    Json::Null
                } else {
                    return Err("JSON: unbekanntes Wort".to_string());
                }
            }
            _ => {
                let st = self.i;
                while self.i < self.b.len()
                    && matches!(
                        self.b[self.i],
                        b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
                    )
                {
                    self.i += 1;
                }
                let t = std::str::from_utf8(&self.b[st..self.i]).map_err(|_| "JSON: Zahl")?;
                Json::Num(
                    t.parse::<f64>()
                        .map_err(|_| format!("JSON: Zahl {:?}", t))?,
                )
            }
        };
        self.depth -= 1;
        Ok(r)
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let c = *self.b.get(self.i).ok_or("JSON: Text nicht beendet")?;
            self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let e = *self.b.get(self.i).ok_or("JSON: Ende")?;
                    self.i += 1;
                    match e {
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'/' | b'\\' | b'"' => out.push(e),
                        b'u' => {
                            let h = self.b.get(self.i..self.i + 4).ok_or("JSON: \\u")?;
                            let mut cp = u32::from_str_radix(
                                std::str::from_utf8(h).map_err(|_| "JSON: \\u")?,
                                16,
                            )
                            .map_err(|_| "JSON: \\u")?;
                            self.i += 4;
                            if (0xd800..0xdc00).contains(&cp)
                                && self.b.get(self.i..self.i + 2) == Some(b"\\u")
                            {
                                if let Some(h2) = self.b.get(self.i + 2..self.i + 6) {
                                    if let Ok(lo) = u32::from_str_radix(
                                        std::str::from_utf8(h2).unwrap_or("x"),
                                        16,
                                    ) {
                                        if (0xdc00..0xe000).contains(&lo) {
                                            cp = 0x10000 + ((cp - 0xd800) << 10) + (lo - 0xdc00);
                                            self.i += 6;
                                        }
                                    }
                                }
                            }
                            let ch = char::from_u32(cp).unwrap_or('\u{fffd}');
                            let mut tmp = [0u8; 4];
                            out.extend_from_slice(ch.encode_utf8(&mut tmp).as_bytes());
                        }
                        _ => return Err("JSON: ungültiges Escape".to_string()),
                    }
                }
                _ => out.push(c),
            }
        }
        String::from_utf8(out).map_err(|_| "JSON: kein UTF-8".to_string())
    }
}

pub fn parse_json(s: &str) -> Result<Json, String> {
    let mut p = P {
        b: s.as_bytes(),
        i: 0,
        depth: 0,
    };
    let v = p.value()?;
    p.ws();
    if p.i != p.b.len() {
        return Err("JSON: Rest nach dem Wert".to_string());
    }
    Ok(v)
}

/// Text als JSON-String mit Anführungszeichen.
pub fn jstr(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

// ------------------------------------------------------------------ Verbindung
struct Conn {
    s: TcpStream,
    buf: Vec<u8>,
    id: u64,
    /// Stand von einer früheren Frage noch offen und hat auf diese noch nicht geantwortet. Sie kann inzwischen getrennt sein.
    old: bool,
    /// Fragen aus `send`, deren Antwort noch niemand abgeholt hat, und die Antwort, falls sie schon da ist.
    open: Vec<(u64, Option<Json>)>,
}

impl Conn {
    /// `found`: Die Adresse haben andere genannt. Dann nur ins Internet verbinden, nie ins eigene Heimnetz.
    fn open(addr: &str, found: bool) -> Result<Conn, String> {
        let s = if crate::anon::on() {
            crate::anon::connect_str(addr, CONNECT_TIMEOUT)?
        } else {
            let sa = addr
                .to_socket_addrs()
                .map_err(|e| format!("{addr}: {e}"))?
                .find(|a| a.is_ipv4())
                .ok_or_else(|| format!("{addr}: keine IPv4-Adresse"))?;
            if found && !matches!(sa.ip(), std::net::IpAddr::V4(ip) if crate::hubfind::outside(ip)) {
                return Err(format!("{addr}: Adresse im eigenen Netz"));
            }
            TcpStream::connect_timeout(&sa, CONNECT_TIMEOUT).map_err(|e| format!("{addr}: {e}"))?
        };
        let _ = s.set_read_timeout(Some(CONNECT_TIMEOUT));
        let _ = s.set_write_timeout(Some(CALL_TIMEOUT));
        let _ = s.set_nodelay(true);
        let mut c = Conn {
            s,
            buf: Vec::new(),
            id: 0,
            old: false,
            open: Vec::new(),
        };
        let v = c.call("server.version", "[\"blobex/0.1\",\"1.2\"]")?;
        let _ = c.s.set_read_timeout(Some(CALL_TIMEOUT));
        match v {
            Json::Arr(a) if a.len() == 2 => Ok(c),
            _ => Err(format!("{addr}: unerwartete Antwort auf server.version")),
        }
    }

    /// Eine Anfrage; `params` ist fertiges JSON. Gibt den Inhalt von "result" zurück.
    fn call(&mut self, method: &str, params: &str) -> Result<Json, String> {
        let id = self.send(method, params)?;
        self.take(method, id)
    }

    /// Eine Frage hinausschicken. Die Antwort holt `take`, dazwischen dürfen andere Fragen über dieselbe Verbindung gehen.
    fn send(&mut self, method: &str, params: &str) -> Result<u64, String> {
        self.id += 1;
        let line = format!("{{\"id\":{},\"method\":{},\"params\":{}}}\n", self.id, jstr(method), params);
        self.s.write_all(line.as_bytes()).map_err(|e| format!("senden: {e}"))?;
        self.open.push((self.id, None));
        Ok(self.id)
    }

    fn take(&mut self, method: &str, id: u64) -> Result<Json, String> {
        loop {
            if let Some(i) = self.open.iter().position(|x| x.0 == id && x.1.is_some()) {
                return unpack(method, &self.open.swap_remove(i).1.unwrap_or(Json::Null));
            }
            let text = self.read_line()?;
            self.keep(parse_json(&text)?);
        }
    }

    /// Eine Antwort, auf die gerade niemand wartet: aufheben, wenn sie noch jemand abholt. Sonst ist es eine Benachrichtigung o. ä.
    fn keep(&mut self, v: Json) {
        let id = v.get("id").and_then(|x| x.as_f64());
        if let Some(x) = self.open.iter_mut().find(|x| Some(x.0 as f64) == id) {
            x.1 = Some(v);
        }
    }

    fn read_line(&mut self) -> Result<String, String> {
        loop {
            if let Some(p) = self.buf.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = self.buf.drain(..=p).collect();
                return String::from_utf8(line[..line.len() - 1].to_vec())
                    .map_err(|_| "Antwort kein UTF-8".to_string());
            }
            if self.buf.len() > MAX_LINE {
                return Err("Antwort zu groß".to_string());
            }
            let mut tmp = [0u8; 16384];
            let n = self.s.read(&mut tmp).map_err(|e| format!("lesen: {e}"))?;
            if n == 0 {
                return Err("Server hat die Verbindung geschlossen".to_string());
            }
            if self.old {
                self.aged(false);
            }
            self.buf.extend_from_slice(&tmp[..n]);
        }
    }

    /// Eine Verbindung, die schon länger offen stand, kann tot sein, ohne dass es jemand gemerkt hat (das Handy hat das Netz gewechselt).
    /// Deshalb geht der Frage ein Lebenszeichen voraus, das der Server sofort beantwortet. Bis dahin wird nur kurz gewartet, danach gilt
    /// wieder die übliche Zeit: An einer neuen Liste rechnet er selbst schon drei Sekunden.
    fn aged(&mut self, old: bool) {
        self.old = old;
        let _ = self.s.set_read_timeout(Some(if old { OLD_WAIT } else { CALL_TIMEOUT }));
        if old {
            self.id += 1;
            // Ging es nicht hinaus, merkt es die Frage danach auch
            let _ = self.s.write_all(format!("{{\"id\":{},\"method\":\"server.ping\",\"params\":[]}}\n", self.id).as_bytes());
        }
    }

    fn outputs(&mut self, method: &str, params: &str) -> Result<claim::Outputs, String> {
        read_outputs(method, &self.call(method, params)?)
    }

    /// Wie viele Einträge die Suche zu jeder dieser Fragen kennt, in einem Zug.
    fn totals(&mut self, params: &[String]) -> Result<Vec<u64>, String> {
        const M: &str = "blockchain.claimtrie.search";
        self.call_many(M, params)?.into_iter().map(|r| Ok(read_outputs(M, &r?)?.total)).collect()
    }

    /// Mehrere Anfragen derselben Methode in einem Zug senden und danach alle Antworten einsammeln
    /// (das Electrum-Protokoll ordnet sie über die Nummer zu). Aus n Wartezeiten wird eine.
    fn call_many(&mut self, method: &str, params: &[String]) -> Result<Vec<Result<Json, String>>, String> {
        let mut all = Vec::with_capacity(params.len());
        // Nicht mehr auf einmal: Sonst warten beide Seiten darauf, dass die andere liest
        for p in params.chunks(500) {
            all.extend(self.call_batch(method, p)?);
        }
        Ok(all)
    }

    fn call_batch(&mut self, method: &str, params: &[String]) -> Result<Vec<Result<Json, String>>, String> {
        let n = params.len();
        let mut ids = Vec::with_capacity(n);
        let mut out = String::new();
        for p in params {
            self.id += 1;
            ids.push(self.id);
            out.push_str(&format!("{{\"id\":{},\"method\":{},\"params\":{}}}\n", self.id, jstr(method), p));
        }
        self.s.write_all(out.as_bytes()).map_err(|e| format!("senden: {e}"))?;
        let mut res: Vec<Option<Result<Json, String>>> = (0..n).map(|_| None).collect();
        let mut left = n;
        while left > 0 {
            let text = self.read_line()?;
            let v = parse_json(&text)?;
            let Some(idn) = v.get("id").and_then(|x| x.as_f64()) else { continue };
            let Some(pos) = ids.iter().position(|i| *i as f64 == idn) else {
                self.keep(v);
                continue;
            };
            if res[pos].is_some() {
                continue;
            }
            res[pos] = Some(unpack(method, &v));
            left -= 1;
        }
        Ok(res.into_iter().map(|r| r.unwrap_or_else(|| Err("keine Antwort".to_string()))).collect())
    }

    fn tx_hex(&mut self, txid: &str) -> Result<Vec<u8>, String> {
        let r = self.call("blockchain.transaction.get", &format!("[{}]", jstr(txid)))?;
        claim::from_hex(r.as_str().ok_or("transaction.get: result ist kein Text")?)
    }
}

/// Inhalt einer Antwort oder die Fehlermeldung darin.
fn unpack(method: &str, v: &Json) -> Result<Json, String> {
    match v.get("error") {
        Some(e) if *e != Json::Null => Err(format!("{method}: {}", e.get("message").and_then(|m| m.as_str()).unwrap_or("Fehler"))),
        _ => v.get("result").cloned().ok_or_else(|| format!("{method}: Antwort ohne result")),
    }
}

fn read_outputs(method: &str, r: &Json) -> Result<claim::Outputs, String> {
    let b64 = r.as_str().ok_or_else(|| format!("{method}: result ist kein Text"))?;
    claim::parse_outputs(&claim::base64_decode(b64)?)
}

// ------------------------------------------------------------------ offene Verbindungen
/// Verbinden und Begrüßen kosten zwei Wege hin und zurück. Deshalb bleiben Verbindungen kurz für die nächste Frage offen.
struct Idle {
    addr: String,
    c: Conn,
    since: std::time::Instant,
}

static IDLE: std::sync::Mutex<Vec<Idle>> = std::sync::Mutex::new(Vec::new());
/// So viele Fragen stellt die Oberfläche höchstens zugleich.
const IDLE_MAX: usize = if cfg!(test) { 30 } else { 3 };
const IDLE_FOR: Duration = Duration::from_secs(60);
/// So lange wartet eine Frage auf einer schon länger offenen Verbindung, bevor sie eine neue nimmt.
const OLD_WAIT: Duration = Duration::from_millis(3000);

fn idle() -> std::sync::MutexGuard<'static, Vec<Idle>> {
    let mut g = IDLE.lock().unwrap_or_else(|e| e.into_inner());
    g.retain(|x| x.since.elapsed() < IDLE_FOR);
    g
}

fn idle_take(addr: &str) -> Option<Conn> {
    if crate::anon::on() {
        return None;
    }
    let mut g = idle();
    let i = g.iter().rposition(|x| x.addr == addr)?;
    let mut c = g.remove(i).c;
    drop(g);
    c.aged(true);
    Some(c)
}

fn idle_put(addr: &str, c: Conn) {
    if crate::anon::on() || c.old {
        return;
    }
    let mut g = idle();
    if g.len() >= IDLE_MAX {
        g.remove(0);
    }
    g.push(Idle { addr: addr.to_string(), c, since: std::time::Instant::now() });
    drop(g);
    static SWEEP: crate::thr::Sweeper = crate::thr::Sweeper::new(Duration::from_secs(15), || idle().is_empty());
    SWEEP.wake();
}

/// Schon einmal verbinden, weil gleich jemand fragt (die Oberfläche wird gerade geöffnet).
pub fn warm() {
    crate::hublists::wake();
    if crate::anon::on() || !idle().is_empty() {
        return;
    }
    crate::thr::spawn(|| {
        let own = hubs();
        let spare = crate::hubfind::spare(&own);
        let first = hub_state().groups(own, spare).into_iter().find_map(|(l, found)| Some((l.first()?.clone(), found)));
        if let Some((a, found)) = first {
            let r = Conn::open(&a, found);
            hub_state().note(&a, r.is_ok());
            if let Ok(c) = r {
                idle_put(&a, c);
            }
        }
    });
}

// ------------------------------------------------------------------ öffentliche Funktionen
/// Gilt die mitgelieferte Liste, hat also niemand eigene Server eingetragen?
pub fn hubs_are_default() -> bool {
    hubs().join(",") == DEFAULT_HUBS
}

pub fn hubs() -> Vec<String> {
    crate::settings::get("hubs")
        .or_else(|| std::env::var("LBRY_HUBS").ok())
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_HUBS.to_string())
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// `https://odysee.com/@kanal:a/video:b` als `@kanal#a/video#b`. Nach dem Doppelpunkt steht dort der Anfang der Claim-ID.
fn odysee_path(t: &str) -> Option<String> {
    let r = t.strip_prefix("https://").or_else(|| t.strip_prefix("http://"))?;
    let p = r.strip_prefix("www.").unwrap_or(r).strip_prefix("odysee.com/")?;
    let p = p.split(['?', '#']).next()?.trim_end_matches('/');
    let p = crate::ui::percent_decode(p)?;
    if p.is_empty() || p.starts_with('$') {
        return None;
    }
    let part = |s: &str| match s.rsplit_once(':') {
        Some((n, id)) if !n.is_empty() && !id.is_empty() && id.len() <= 40 && id.bytes().all(|b| b.is_ascii_hexdigit()) => format!("{n}#{id}"),
        _ => s.to_string(),
    };
    Some(p.split('/').map(part).collect::<Vec<_>>().join("/"))
}

/// Macht aus Eingaben wie `name`, `@kanal/name`, `lbry://…` oder einem Link von Odysee eine gültige URL.
pub fn clean_url(input: &str) -> Result<String, String> {
    let link = odysee_path(input.trim());
    let t = link.as_deref().unwrap_or(input.trim());
    let t = t.strip_prefix("lbry://").unwrap_or(t);
    if t.is_empty() || t.len() > 300 {
        return Err("URL leer oder zu lang".to_string());
    }
    if t.chars()
        .any(|c| c.is_whitespace() || c.is_control() || "\"\\<>{}|^`".contains(c))
    {
        return Err("URL enthält ungültige Zeichen".to_string());
    }
    Ok(format!("lbry://{t}"))
}

pub struct Answer {
    pub server: String,
    pub items: Vec<Resolved>,
    /// Treffer, die die Prüfung nicht bestanden haben oder nicht lesbar waren.
    pub rejected: usize,
    /// Meldungen des Servers pro nicht gefundener URL.
    pub notes: Vec<String>,
    /// Gesamtzahl der Treffer laut Server (für Seitenzähler), 0 wenn unbekannt.
    pub total: u64,
    pub offset: u64,
}

/// Merkt sich, welcher Hub zuletzt geantwortet hat und welche ausgefallen sind, damit keine Abfrage auf einen toten wartet.
struct HubState {
    last_good: Option<String>,
    down: Vec<Down>,
    /// wann zuletzt nachgesehen wurde, ob der benutzte Hub auf dem Stand der Kette ist
    tip: Option<(String, std::time::Instant)>,
}

struct Down {
    addr: String,
    at: std::time::Instant,
    times: u32,
    /// antwortet, hinkt der Kette aber hinterher
    stuck: bool,
}

static HUBST: std::sync::Mutex<HubState> = std::sync::Mutex::new(HubState { last_good: None, down: Vec::new(), tip: None });
/// So lange nach dem ersten Ausfall wird nebenher wieder probiert, danach immer seltener, spätestens alle 10 Minuten.
const RETRY: Duration = Duration::from_secs(60);
/// Meldet sich ein Hub so lange nicht, versucht es der nächste nebenher.
const HEAD_START: Duration = Duration::from_millis(1500);
/// Neue Blöcke kommen alle 2,5 Minuten. Ein Hub, dessen letzter so alt ist, steht still.
const STUCK: u64 = 6 * 3600;

fn hub_state() -> std::sync::MutexGuard<'static, HubState> {
    HUBST.lock().unwrap_or_else(|e| e.into_inner())
}

impl HubState {
    /// Hat der Hub geantwortet? Wer hinterherhinkt, bleibt zurückgestellt, bis `fresh` anderes meldet.
    fn note(&mut self, addr: &str, up: bool) {
        if up {
            self.down.retain(|d| d.addr != addr || d.stuck);
        } else if let Some(d) = self.down.iter_mut().find(|d| d.addr == addr) {
            (d.at, d.times) = (std::time::Instant::now(), d.times + 1);
        } else {
            self.down.push(Down { addr: addr.to_string(), at: std::time::Instant::now(), times: 1, stuck: false });
        }
    }

    /// Ist der Hub auf dem Stand der Kette?
    fn fresh(&mut self, addr: &str, yes: bool) {
        self.down.retain(|d| d.addr != addr);
        if !yes {
            self.down.push(Down { addr: addr.to_string(), at: std::time::Instant::now(), times: 1, stuck: true });
        }
    }

    /// Wer gefragt wird, in vier Gruppen: eingetragene und selbst gefundene, die antworten (der zuletzt benutzte zuerst), dann die
    /// eingetragenen und gefundenen, die es gerade nicht tun. Dazu, ob die Gruppe aus selbst gefundenen besteht.
    fn groups(&self, own: Vec<String>, spare: Vec<String>) -> [(Vec<String>, bool); 4] {
        let split = |l: Vec<String>| {
            let (down, mut up): (Vec<String>, Vec<String>) = l.into_iter().partition(|a| self.down.iter().any(|d| d.addr == *a));
            up.sort_by_key(|a| self.last_good.as_ref() != Some(a));
            (up, down)
        };
        let ((own, own_down), (spare, spare_down)) = (split(own), split(spare));
        [(own, false), (spare, true), (own_down, false), (spare_down, true)]
    }
}

/// Nach einer gelungenen Abfrage: Ausgefallene nebenher wieder probieren und einmal je Stunde nachsehen, ob dieser Hub noch mit
/// der Kette mitkommt.
fn hub_used(addr: &str) {
    let mut ask: Vec<String> = Vec::new();
    {
        let mut g = hub_state();
        g.last_good = Some(addr.to_string());
        for d in g.down.iter_mut().filter(|d| d.at.elapsed() >= (RETRY * (1 << (d.times - 1).min(4))).min(RETRY * 10)) {
            d.at = std::time::Instant::now();
            ask.push(d.addr.clone());
        }
        if !g.tip.as_ref().is_some_and(|(a, t)| a == addr && t.elapsed() < Duration::from_secs(3600)) {
            g.tip = Some((addr.to_string(), std::time::Instant::now()));
            ask.push(addr.to_string());
        }
    }
    if ask.is_empty() || cfg!(test) {
        return;
    }
    crate::thr::spawn(move || {
        let own = hubs();
        for a in ask {
            match Conn::open(&a, !own.contains(&a)) {
                Err(_) => hub_state().note(&a, false),
                Ok(mut c) => match c.tip() {
                    Ok((_, age)) => hub_state().fresh(&a, age < STUCK),
                    Err(_) => hub_state().note(&a, true),
                },
            }
        }
    });
}

/// Der zuletzt benutzte Hub, leer vor der ersten Abfrage.
pub fn last_used() -> String {
    hub_state().last_good.clone().unwrap_or_default()
}

/// Verbindet sich mit den Hubs der Reihe nach, wartet aber auf keinen, der schweigt: Dann versucht es der nächste nebenher.
struct Dial {
    rest: std::collections::VecDeque<String>,
    found: bool,
    /// eine noch offene Verbindung nehmen, wenn es eine gibt
    reuse: bool,
    open: usize,
    tx: std::sync::mpsc::Sender<(String, Result<Conn, String>)>,
    rx: std::sync::mpsc::Receiver<(String, Result<Conn, String>)>,
}

impl Dial {
    fn new(list: Vec<String>, found: bool, reuse: bool) -> Dial {
        let (tx, rx) = std::sync::mpsc::channel();
        Dial { rest: list.into(), found, reuse, open: 0, tx, rx }
    }

    /// Die offene Verbindung zu diesem Hub war getrennt: noch einmal, mit einer neuen.
    fn again(&mut self, addr: String) {
        self.reuse = false;
        self.rest.push_front(addr);
    }

    fn start(&mut self) -> bool {
        let Some(a) = self.rest.pop_front() else { return false };
        let (tx, found) = (self.tx.clone(), self.found);
        self.open += 1;
        if let Some(c) = self.reuse.then(|| idle_take(&a)).flatten() {
            let _ = tx.send((a, Ok(c)));
            return true;
        }
        crate::thr::spawn(move || {
            let r = Conn::open(&a, found);
            hub_state().note(&a, r.is_ok());
            let _ = tx.send((a, r));
        });
        true
    }
}

impl Iterator for Dial {
    type Item = (String, Result<Conn, String>);

    fn next(&mut self) -> Option<Self::Item> {
        while self.open > 0 || self.start() {
            let wait = if self.rest.is_empty() { Duration::from_secs(60) } else { HEAD_START };
            match self.rx.recv_timeout(wait) {
                Ok(x) => {
                    self.open -= 1;
                    return Some(x);
                }
                Err(_) if self.rest.is_empty() => return None,
                Err(_) => {
                    self.start();
                }
            }
        }
        None
    }
}

/// Verbindung weg oder keine Antwort (und nicht: Antwort des Hubs mit einer Fehlermeldung)?
fn lost(e: &str) -> bool {
    e.starts_with("senden: ") || e.starts_with("lesen: ") || e.starts_with("Server hat die Verbindung geschlossen")
}

/// `reuse`: Die Frage darf über eine Verbindung laufen, die von einer früheren noch offen ist. War die inzwischen getrennt, geht dieselbe
/// Frage noch einmal über eine neue. Für alles, was nur liest.
fn with_hub_mut<T>(reuse: bool, f: impl FnMut(&mut Conn, &str) -> Result<T, String>) -> Result<T, String> {
    let own = hubs();
    let spare = crate::hubfind::spare(&own);
    let groups = hub_state().groups(own, spare);
    ask(groups, reuse, f)
}

fn ask<T>(groups: [(Vec<String>, bool); 4], reuse: bool, mut f: impl FnMut(&mut Conn, &str) -> Result<T, String>) -> Result<T, String> {
    let (mut errs, mut answered) = (Vec::new(), false);
    for (list, found) in groups {
        let mut dial = Dial::new(list, found, reuse);
        while let Some((addr, c)) = dial.next() {
            let mut c = match c {
                Ok(c) => c,
                Err(e) => {
                    errs.push(e);
                    continue;
                }
            };
            match f(&mut c, &addr) {
                Ok(v) => {
                    hub_used(&addr);
                    crate::hubfind::tick(false);
                    idle_put(&addr, c);
                    return Ok(v);
                }
                Err(e) if c.old && lost(&e) => dial.again(addr),
                Err(e) => {
                    if lost(&e) {
                        hub_state().note(&addr, false);
                    } else {
                        answered = true;
                    }
                    errs.push(e);
                }
            }
        }
        if answered {
            break; // Es war einer da, nur nicht mit dem Gewünschten. Weitere wüssten es auch nicht besser.
        }
    }
    if !answered {
        crate::hubfind::tick(true);
    }
    Err(format!("kein Wallet-Server erreichbar: {}", errs.join("; ")))
}

const GENESIS: &str = "9c89283ba0f3227f6c03b70216b9f665f0118d5e0fa729cedf4fb34d6a34f463";

/// Was `look` über einen Hub herausfindet.
pub struct Look {
    /// ein Hin und Rück in ms
    pub ms: u32,
    pub height: u64,
    /// Adresse, mit der die Verbindung wirklich stand (nicht im anonymen Modus)
    pub at: Option<std::net::SocketAddr>,
}

/// Sieht sich einen Hub genau an: richtige Kette, aktueller Stand, und die Suche liefert Claims, die der Prüfung standhalten.
/// Dazu die Hubs, die er selbst nennt, auch wenn er durchfällt.
pub fn look(addr: &str, found: bool) -> (Vec<String>, Result<Look, String>) {
    let t = std::time::Instant::now();
    let mut c = match Conn::open(addr, found) {
        Ok(c) => c,
        Err(e) => return (Vec::new(), Err(e)),
    };
    let ms = (t.elapsed().as_millis() as u32 / 2).max(1); // Verbinden und Begrüßen
    let peers = c.call("server.peers.subscribe", "[]").map(|j| hub_names(&j)).unwrap_or_default();
    let r = c.sound().map(|height| Look { ms, height, at: c.s.peer_addr().ok().filter(|_| !crate::anon::on()) });
    (peers, r)
}

/// Liest beide Formen der Antwort: `"host:port"` (LBRY) und `[ip, host, ["v1.2", "t50001"]]` (Electrum).
fn hub_names(j: &Json) -> Vec<String> {
    let Json::Arr(a) = j else { return Vec::new() };
    let name = |x: &Json| match x {
        Json::Str(s) if s.contains(':') => Some(s.trim().to_string()),
        Json::Str(s) => Some(format!("{}:50001", s.trim())),
        Json::Arr(v) => {
            let port = match v.get(2) {
                Some(Json::Arr(f)) => f.iter().filter_map(|x| x.as_str()?.strip_prefix('t')?.parse::<u16>().ok()).next(),
                _ => None,
            };
            Some(format!("{}:{}", v.get(1).or(v.first())?.as_str()?.trim(), port.unwrap_or(50001)))
        }
        _ => None,
    };
    a.iter().filter_map(name).filter(|h| crate::settings::valid_hostport(h)).take(32).collect()
}

impl Conn {
    /// Höhe des neuesten Blocks und sein Alter in Sekunden.
    fn tip(&mut self) -> Result<(u64, u64), String> {
        let r = self.call("blockchain.headers.subscribe", "[true]")?;
        let r = match &r {
            Json::Arr(a) if !a.is_empty() => &a[0],
            _ => &r,
        };
        let height = r.get("height").and_then(|x| x.as_f64()).ok_or("keine Blockhöhe")? as u64;
        let time = r.get("hex").and_then(|x| x.as_str()).and_then(header_time).ok_or("kein Header")?;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        Ok((height, now.saturating_sub(time)))
    }

    /// Prüft den Hub, zurück kommt seine Blockhöhe.
    fn sound(&mut self) -> Result<u64, String> {
        if self.call("server.features", "[]")?.get("genesis_hash").and_then(|x| x.as_str()) != Some(GENESIS) {
            return Err("andere Kette".into());
        }
        let (height, age) = self.tip()?;
        if age >= STUCK {
            return Err(format!("steht seit {} Stunden still", age / 3600));
        }
        let o = self.outputs("blockchain.claimtrie.search", "{\"claim_type\":\"stream\",\"has_source\":true,\"order_by\":[\"effective_amount\"],\"limit\":2}")?;
        let txos: Vec<claim::Txo> = o.txos.iter().take(2).cloned().collect();
        if build(self, &txos, &o.extra)?.0.is_empty() {
            return Err("Suche ohne prüfbaren Treffer".into());
        }
        Ok(height)
    }
}

fn with_hub<T>(f: impl Fn(&mut Conn, &str) -> Result<T, String>) -> Result<T, String> {
    with_hub_mut(true, f)
}

/// Transaktionen zu dem, was zuletzt gezeigt wurde (sie ändern sich nie). Die Prüfung gegen den Hub-Treffer läuft trotzdem bei jedem
/// Zugriff. Was 20 Minuten niemand brauchte, fällt heraus: Ein Node im Leerlauf muss keine Megabytes davon festhalten.
#[derive(Default)]
struct TxCache {
    map: std::collections::HashMap<[u8; 32], (std::time::Instant, Box<[u8]>)>,
    bytes: usize,
}
static TXC: std::sync::Mutex<Option<TxCache>> = std::sync::Mutex::new(None);
const TXC_MAX_BYTES: usize = 8 << 20;
const TXC_MAX_N: usize = 6000;
const TXC_IDLE: Duration = Duration::from_secs(1200);

impl TxCache {
    /// Behält, was nach diesem Zeitpunkt noch gebraucht wurde.
    fn keep_after(&mut self, t: std::time::Instant) {
        self.map.retain(|_, x| x.0 > t);
        self.map.shrink_to(self.map.len() * 2);
        self.bytes = self.map.values().map(|x| x.1.len()).sum();
    }

    fn put(&mut self, id: [u8; 32], raw: &[u8]) {
        let old = self.map.insert(id, (std::time::Instant::now(), raw.into()));
        self.bytes = self.bytes + raw.len() - old.map_or(0, |x| x.1.len());
        if self.bytes > TXC_MAX_BYTES || self.map.len() > TXC_MAX_N {
            // Das am längsten unbenutzte Viertel auf einmal
            let mut t: Vec<_> = self.map.values().map(|x| x.0).collect();
            let n = t.len() / 4;
            let cut = *t.select_nth_unstable(n).1;
            self.keep_after(cut);
        }
    }
}

fn txid_bytes(txid: &str) -> Option<[u8; 32]> {
    claim::from_hex(txid).ok()?.try_into().ok()
}

/// Für die Diagnose: gemerkte Transaktionen und ihr Arbeitsspeicher.
pub fn held() -> (usize, usize) {
    TXC.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map_or((0, 0), |c| (c.map.len(), c.bytes + c.map.len() * 110))
}

thread_local!(static PASSING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Für Durchgänge über Tausende Einträge (Kanal zählen, sichern, ganz laden): Deren Transaktionen sieht sich niemand ein zweites Mal
/// an, sie kommen nicht in den Zwischenspeicher.
pub fn passing<T>(f: impl FnOnce() -> T) -> T {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            PASSING.set(self.0);
        }
    }
    let _back = Back(PASSING.replace(true));
    f()
}

fn txc_get(txid: &str) -> Option<Vec<u8>> {
    let id = txid_bytes(txid)?;
    let mut g = TXC.lock().unwrap_or_else(|e| e.into_inner());
    let x = g.as_mut()?.map.get_mut(&id)?;
    x.0 = std::time::Instant::now();
    Some(x.1.to_vec())
}

#[cfg(test)]
pub fn clear_txc_for_tests() {
    *TXC.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

fn txc_put(txid: &str, raw: &[u8]) {
    if raw.len() > (1 << 20) || PASSING.get() {
        return;
    }
    let Some(id) = txid_bytes(txid) else { return };
    TXC.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).put(id, raw);
}

// --- Prüfung der Kanal-Signatur ---------------------------------------------------------------
// Zählt, wie viele Signaturen gestimmt haben, nicht gestimmt haben oder nicht prüfbar waren (Kanal-Schlüssel nicht erreichbar).
// Standard: nur zählen und ins Log schreiben. Mit LBRY_SIG_ENFORCE=1 werden Claims mit ungültiger Signatur abgewiesen.
static SIG_OK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static SIG_BAD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static SIG_UNKNOWN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// (gültig, ungültig, nicht prüfbar) seit dem Start.
pub fn sig_stats() -> (u64, u64, u64) {
    use std::sync::atomic::Ordering::Relaxed;
    (SIG_OK.load(Relaxed), SIG_BAD.load(Relaxed), SIG_UNKNOWN.load(Relaxed))
}

fn sig_enforce() -> bool {
    std::env::var("LBRY_SIG_ENFORCE").map(|v| v.trim() == "1").unwrap_or(false)
}

/// Was der Node über einen Kanal weiß. Alles stammt aus dessen selbst geprüfter Transaktion.
#[derive(Clone, Default)]
struct Chan {
    /// zum Nachrechnen der Unterschriften, None: Kanal nicht gefunden oder ohne lesbaren Schlüssel
    key: Option<[u8; 33]>,
    /// Adresse seines Bildes
    thumb: String,
}

static CHANS: std::sync::Mutex<Option<std::collections::HashMap<String, (std::time::Instant, Chan)>>> = std::sync::Mutex::new(None);
const CHAN_TTL: Duration = Duration::from_secs(3600);

fn chan(id: &str) -> Option<Chan> {
    let g = CHANS.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref()?.get(id).filter(|(t, _)| t.elapsed() < CHAN_TTL).map(|(_, c)| c.clone())
}

fn chan_put(id: &str, c: Chan) {
    let mut g = CHANS.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(Default::default);
    if m.len() > 2000 {
        m.clear();
    }
    m.insert(id.to_string(), (std::time::Instant::now(), c));
}

fn chan_learn(r: &Resolved) {
    if r.info.kind == "channel" {
        let key = r.info.public_key.as_deref().and_then(claim::channel_key_compressed);
        chan_put(&r.claim_id, Chan { key, thumb: r.info.thumbnail_url.clone() });
        let mut g = SEEN.lock().unwrap_or_else(|e| e.into_inner());
        g.retain(|(t, c)| c.claim_id != r.claim_id && t.elapsed() < CLAIMS_TTL);
        if g.len() >= 40 {
            g.pop_front();
        }
        g.push_back((std::time::Instant::now(), r.clone()));
    }
}

/// Die Kanäle der zuletzt gezeigten Listen, vollständig. Öffnet jemand einen davon, stehen Banner und Beschreibung ohne neue Frage da.
static SEEN: std::sync::Mutex<std::collections::VecDeque<(std::time::Instant, Resolved)>> = std::sync::Mutex::new(std::collections::VecDeque::new());

/// Ein eben erst gesehener Kanal zu `lbry://@name#<ganze Claim-ID>`.
fn chan_seen(url: &str) -> Option<Resolved> {
    let id = url.strip_prefix("lbry://@")?.split_once('#')?.1;
    let g = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    g.iter().find(|(t, c)| c.claim_id == id && t.elapsed() < CLAIMS_TTL).map(|x| x.1.clone())
}

// Ergebnis je Claim wird gemerkt: Jeder Claim wird nur einmal geprüft und nur einmal gezählt (die Oberfläche fragt dieselben Claims
// immer wieder ab). Wert: 0 = nicht prüfbar (Schlüssel fehlt, nicht gemerkt), 1 = gültig, 2 = ungültig.
static SIG_FORMS: [std::sync::atomic::AtomicU64; 6] = [
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];
static SIG_LOGGED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static SIG_DONE: std::sync::Mutex<Option<std::collections::HashMap<[u64; 2], bool>>> = std::sync::Mutex::new(None);

/// Merkmal eines Eintrags in genau dieser Fassung: der Anfang seiner Claim-ID und seiner Transaktion.
fn sig_key(r: &Resolved) -> Option<[u64; 2]> {
    let head = |s: &str| u64::from_str_radix(s.get(..16)?, 16).ok();
    Some([head(&r.claim_id)?, head(&r.txid)?])
}

/// Was die Prüfung ergab, soweit es noch bekannt ist.
fn sig_done(r: &Resolved) -> Option<bool> {
    SIG_DONE.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.get(&sig_key(r)?).copied()
}

/// Welche Form der Prüfsumme wie oft gepasst hat (Formen 1 bis 6, siehe `claim::signature_form`).
pub fn sig_forms() -> [u64; 6] {
    use std::sync::atomic::Ordering::Relaxed;
    [SIG_FORMS[0].load(Relaxed), SIG_FORMS[1].load(Relaxed), SIG_FORMS[2].load(Relaxed), SIG_FORMS[3].load(Relaxed), SIG_FORMS[4].load(Relaxed), SIG_FORMS[5].load(Relaxed)]
}

/// Hat der Kanal diesen Eintrag nachweislich unterschrieben? Gilt nur, was der Node beim Lesen selbst nachgerechnet hat.
pub fn signed(r: &Resolved) -> bool {
    sig_done(r) == Some(true)
}

/// Ergebnis: Some(true) gültig, Some(false) ungültig, None nicht prüfbar (unsigniert oder Schlüssel fehlt).
fn check_sig(r: &Resolved) -> Option<bool> {
    let sd = r.sig.as_ref()?;
    let cid = r.info.channel_id.as_deref()?;
    if let Some(v) = sig_done(r) {
        return Some(v);
    }
    let Some(pk) = chan(cid).and_then(|c| c.key) else {
        SIG_UNKNOWN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        return None;
    };
    let form = claim::signature_form(sd, &pk, &r.pay_script);
    // Nur Form 5 gilt als gültig: So prüft das Netz (Hub und alter Daemon, am 21.12.2026 an 600 fremden Claims belegt).
    // Andere Formen werden nur mitgezählt (die alte Wallet-Form 1 hält das Netz für ungültig).
    let ok = form == Some(5);
    if let Some(f) = form {
        SIG_FORMS[(f - 1) as usize].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    if ok {
        SIG_OK.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    } else {
        SIG_BAD.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // nur die ersten Fälle ins Log, sonst läuft es voll
        let n = SIG_LOGGED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if n < 10 {
            match form {
                Some(f) => log::warn!("Signatur nur nach Form {} (das Netz wertet sie als ungültig): Claim {} (Kanal {})", f, r.claim_id, cid),
                None => log::warn!("Signatur stimmt nach keiner bekannten Form: Claim {} (Kanal {})", r.claim_id, cid),
            }
        }
        // Die ersten drei Fälle mit allen öffentlichen Rohdaten, damit sich offline nachrechnen lässt, welche Prüfsumme das Netz benutzt
        if n < 3 {
            log::warn!(
                "SIGDATA claim={} txid={} nout={} kanal={} pubkey={} chan_hash={} sig={} first_input={} first_vout={} pay={} message={}",
                r.claim_id,
                r.txid,
                r.nout,
                cid,
                claim::to_hex(&pk),
                claim::to_hex(&sd.chan_hash),
                claim::to_hex(&sd.signature),
                claim::to_hex(&sd.first_input),
                sd.first_vout,
                claim::to_hex(&r.pay_script),
                claim::to_hex(&sd.message)
            );
        }
    }
    if let Some(k) = sig_key(r) {
        let mut g = SIG_DONE.lock().unwrap_or_else(|e| e.into_inner());
        let m = g.get_or_insert_with(Default::default);
        if m.len() > 20000 {
            m.clear();
        }
        m.insert(k, ok);
    }
    Some(ok)
}

/// Transaktionen zu diesen Treffern in einem Zug holen, soweit sie noch fehlen. Zurück kommen sie in derselben Reihenfolge.
fn raw_txs(c: &mut Conn, txos: &[&claim::Txo]) -> Result<Vec<Option<Vec<u8>>>, String> {
    let ids: Vec<String> = txos.iter().map(|t| t.txid()).collect();
    let mut raw: std::collections::HashMap<&str, Vec<u8>> = std::collections::HashMap::new();
    let mut need: Vec<&str> = Vec::new();
    for id in &ids {
        match txc_get(id) {
            Some(r) => {
                raw.insert(id, r);
            }
            None if !need.contains(&id.as_str()) => need.push(id),
            None => {}
        }
    }
    for part in need.chunks(48) {
        let params: Vec<String> = part.iter().map(|id| format!("[{}]", jstr(id))).collect();
        for (id, r) in part.iter().zip(c.call_many("blockchain.transaction.get", &params)?) {
            if let Some(b) = r.ok().and_then(|j| j.as_str().and_then(|h| claim::from_hex(h).ok())) {
                raw.insert(id, b);
            }
        }
    }
    Ok(ids.iter().map(|id| raw.get(id.as_str()).cloned()).collect())
}

/// Prüft einen Treffer gegen seine Transaktion. Erst danach darf sie in den Zwischenspeicher.
fn proven(t: &claim::Txo, raw: &[u8]) -> Option<Resolved> {
    let r = claim::verify_and_build(t, raw).ok()?;
    txc_put(&t.txid(), raw);
    Some(r)
}

/// Treffer prüfen und lesbar machen. `extra`: was der Suchserver von sich aus dazulegt, vor allem die Kanäle der Treffer. So kommt alles
/// in einem Zug: Vorher fragte der Node für jeden Kanal zweimal nach, einen nach dem anderen.
fn build(c: &mut Conn, txos: &[claim::Txo], extra: &[claim::Txo]) -> Result<(Vec<Resolved>, usize), String> {
    let with: Vec<&claim::Txo> = txos.iter().chain(extra.iter().filter(|t| t.meta.short_url.trim_start_matches("lbry://").starts_with('@'))).collect();
    let mut found: Vec<Option<Resolved>> = with.iter().zip(raw_txs(c, &with)?).map(|(t, raw)| proven(t, &raw?)).collect();
    found.iter().flatten().for_each(chan_learn);
    found.truncate(txos.len());
    let rejected = found.iter().filter(|r| r.is_none()).count();
    let mut items: Vec<Resolved> = found.into_iter().flatten().collect();
    // Kanäle, die nicht dabei waren, in einem Zug nachfragen
    let mut miss: Vec<String> = Vec::new();
    for id in items.iter().filter_map(|r| r.info.channel_id.as_ref()) {
        if !miss.contains(id) && chan(id).is_none() {
            miss.push(id.clone());
        }
    }
    for part in miss.chunks(MAX_SEARCH) {
        let ids: Vec<String> = part.iter().map(|i| jstr(i)).collect();
        let Ok(o) = c.outputs("blockchain.claimtrie.search", &format!("{{\"claim_ids\":[{}],\"limit\":{}}}", ids.join(","), ids.len())) else { break };
        let l: Vec<&claim::Txo> = o.txos.iter().collect();
        let Ok(raws) = raw_txs(c, &l) else { break };
        l.iter().zip(raws).filter_map(|(t, raw)| proven(t, &raw?)).for_each(|r| chan_learn(&r));
        for id in part.iter().filter(|id| chan(id).is_none()) {
            chan_put(id, Chan::default());
        }
    }
    let n = items.len();
    items.retain(|r| check_sig(r) != Some(false) || !sig_enforce());
    let bad = n - items.len();
    // Geprüft ist geprüft: Die Angaben zur Unterschrift sind so lang wie der ganze Eintrag und lägen sonst in jeder gemerkten Antwort
    items.iter_mut().for_each(|r| r.sig = None);
    items.shrink_to_fit();
    Ok((items, rejected + bad))
}

/// Geprüftes Ziel für Tip/Support: Name, Claim-ID und Zahlungsskript kommen aus der verifizierten Claim-Transaktion.
pub struct TipTarget {
    pub name: String,
    pub claim_id: String,
    pub pay_script: Vec<u8>,
    pub amount: u64,
    pub height: u32,
    pub title: String,
    pub kind: String,
    pub fee: Option<claim::Fee>,
}

pub fn tip_target(name: &str, claim_id: &str) -> Result<TipTarget, String> {
    let id = claim_id.trim().to_lowercase();
    if id.len() != 40 || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Claim-ID ungültig".into());
    }
    let name = name.trim();
    // Mit Name: direkt auflösen. Ohne Name (z. B. aus der Bibliothek): über die Claim-ID suchen.
    let items = if name.is_empty() {
        let params = format!("{{\"claim_id\":{},\"limit\":1}}", jstr(&id));
        with_hub(|c, _| {
            let o = c.outputs("blockchain.claimtrie.search", &params)?;
            let txos: Vec<claim::Txo> = o.txos.iter().take(1).cloned().collect();
            Ok(build(c, &txos, &o.extra)?.0)
        })?
    } else {
        resolve(&format!("{name}#{id}"))?.items
    };
    let it = items.into_iter().find(|i| i.claim_id == id && (name.is_empty() || i.name == name)).ok_or("Claim nicht gefunden oder Prüfung fehlgeschlagen")?;
    if crate::tx::p2pkh_hash(&it.pay_script).is_none() {
        return Err("Der Claim gehört zu einer Adresse, die dieses Wallet nicht unterstützt (kein einfaches P2PKH)".into());
    }
    Ok(TipTarget { name: it.name, claim_id: it.claim_id, pay_script: it.pay_script, amount: it.amount, height: it.height, title: it.info.title, kind: it.info.kind, fee: it.info.fee })
}

/// Reposts eines Kanals: liefert die geteilten Original-Beiträge, neueste Reposts zuerst.
pub fn channel_reposts(channel_id: &str, offset: u64) -> Result<Answer, String> {
    let id = channel_id.trim().to_ascii_lowercase();
    if id.len() != 40 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Kanal-ID muss 40 Hex-Zeichen haben".to_string());
    }
    let (ids, total) = with_hub(|c, _| {
        let params = format!("{{\"channel_ids\":[{}],\"claim_type\":\"repost\",\"order_by\":[\"creation_height\"],\"offset\":{},\"limit\":20}}", jstr(&id), offset.min(100_000));
        let o = c.outputs("blockchain.claimtrie.search", &params)?;
        let txos: Vec<claim::Txo> = o.txos.iter().take(20).cloned().collect();
        let mut ids: Vec<String> = Vec::new();
        for r in build(c, &txos, &o.extra)?.0 {
            if let Some(i) = r.info.reposted_claim_id {
                if !ids.contains(&i) {
                    ids.push(i);
                }
            }
        }
        Ok((ids, o.total))
    })?;
    if ids.is_empty() {
        return Ok(Answer { server: String::new(), items: Vec::new(), rejected: 0, notes: Vec::new(), total, offset });
    }
    let mut a = by_ids(&ids)?;
    a.items.sort_by_key(|r| ids.iter().position(|i| *i == r.claim_id));
    a.total = total;
    a.offset = offset;
    Ok(a)
}

/// Mehrere Claims über ihre Claim-IDs holen (für die Bibliothek: Einsatz und Datum nachtragen).
pub fn by_ids(ids: &[String]) -> Result<Answer, String> {
    let clean: Vec<String> = ids
        .iter()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| s.len() == 40 && s.chars().all(|c| c.is_ascii_hexdigit()))
        .take(30)
        .collect();
    if clean.is_empty() {
        return Err("Keine gültigen Claim-IDs".into());
    }
    let list: Vec<String> = clean.iter().map(|s| jstr(s)).collect();
    let params = format!("{{\"claim_ids\":[{}],\"limit\":{}}}", list.join(","), clean.len());
    with_hub(|c, addr| {
        let o = c.outputs("blockchain.claimtrie.search", &params)?;
        let (items, rejected) = build(c, &o.txos, &o.extra)?;
        Ok(Answer {
            server: addr.to_string(),
            items,
            rejected,
            notes: Vec::new(),
            total: o.total,
            offset: 0,
        })
    })
}

/// Einträge zu Dateien, von denen nur der SD-Hash bekannt ist. Ein Suchserver, der danach nicht suchen kann, überliest die Frage und
/// schickt irgendetwas: Es zählt nur, was wirklich zu einem der Hashes gehört.
pub fn by_sd(hashes: &[String]) -> Result<Answer, String> {
    let clean: Vec<String> = hashes.iter().map(|s| s.trim().to_lowercase()).filter(|s| crate::streams::is_hash(s)).take(10).collect();
    if clean.is_empty() {
        return Err("Keine gültigen Hashes".into());
    }
    let list: Vec<String> = clean.iter().map(|s| jstr(s)).collect();
    // Dieselbe Datei kann mehrmals veröffentlicht sein, deshalb etwas mehr Platz als Hashes
    let params = format!("{{\"sd_hash\":[{}],\"claim_type\":\"stream\",\"limit\":{MAX_SEARCH}}}", list.join(","));
    with_hub(|c, addr| {
        let o = c.outputs("blockchain.claimtrie.search", &params)?;
        let (mut items, rejected) = build(c, &o.txos, &o.extra)?;
        items.retain(|r| clean.contains(&r.info.sd_hash.to_lowercase()));
        Ok(Answer { server: addr.to_string(), total: items.len() as u64, items, rejected, notes: Vec::new(), offset: 0 })
    })
}

/// Titel und Vorschaubilder ändern sich selten: Antworten für die Oberfläche drei Minuten merken statt jedes Mal den Hub zu fragen.
static CLAIMS: std::sync::Mutex<Vec<(String, std::time::Instant, std::sync::Arc<Answer>)>> = std::sync::Mutex::new(Vec::new());
const CLAIMS_TTL: Duration = Duration::from_secs(180);

/// Wie `by_ids`, mit Zwischenspeicher. `f` baut die Ausgabe (die Angabe „schon geladen“ bleibt so immer frisch).
pub fn by_ids_cached(ids: &[String], f: impl Fn(&Answer) -> String) -> Result<String, String> {
    let key = ids.join(",").to_lowercase();
    let hit = CLAIMS.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|c| c.0 == key && c.1.elapsed() < CLAIMS_TTL).map(|c| c.2.clone());
    if let Some(a) = hit {
        return Ok(f(&a));
    }
    let a = std::sync::Arc::new(by_ids(ids)?);
    let mut g = CLAIMS.lock().unwrap_or_else(|e| e.into_inner());
    g.retain(|c| c.0 != key && c.1.elapsed() < CLAIMS_TTL);
    if g.len() >= 100 {
        g.remove(0);
    }
    g.push((key, std::time::Instant::now(), a.clone()));
    drop(g);
    Ok(f(&a))
}

/// Alle zwei Minuten: abgelaufene Antworten hergeben. Sonst lägen sie hier, bis wieder jemand etwas sucht (hundert Antworten sind
/// schnell zehn Megabyte).
pub fn tidy() {
    fn keep<T>(m: &std::sync::Mutex<Vec<T>>, at: fn(&T) -> std::time::Instant, ttl: Duration) {
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        g.retain(|x| at(x).elapsed() < ttl);
        g.shrink_to_fit();
    }
    keep(&CLAIMS, |c| c.1, CLAIMS_TTL);
    keep(&DOCS, |c| c.1, Duration::from_secs(600));
    keep(&PARTS, |c| c.1, Duration::from_secs(600));
    if let (Some(c), Some(t)) = (TXC.lock().unwrap_or_else(|e| e.into_inner()).as_mut(), std::time::Instant::now().checked_sub(TXC_IDLE)) {
        c.keep_after(t);
    }
    SEEN.lock().unwrap_or_else(|e| e.into_inner()).retain(|c| c.0.elapsed() < CLAIMS_TTL);
}

/// Nach eigenen Änderungen auf der Kette: nichts Altes zeigen.
pub fn claims_forget() {
    CLAIMS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    SEEN.lock().unwrap_or_else(|e| e.into_inner()).clear();
    crate::hublists::forget();
}

pub fn resolve(url: &str) -> Result<Answer, String> {
    let url = clean_url(url)?;
    if let Some(c) = chan_seen(&url) {
        return Ok(Answer { server: last_used(), items: vec![c], rejected: 0, notes: Vec::new(), total: 1, offset: 0 });
    }
    with_hub(|c, addr| {
        let o = c.outputs("blockchain.claimtrie.resolve", &format!("[{}]", jstr(&url)))?;
        let notes: Vec<String> = o.errors.iter().map(|(_, _, m)| m.clone()).collect();
        let (items, rejected) = build(c, &o.txos, &o.extra)?;
        Ok(Answer {
            server: addr.to_string(),
            items,
            rejected,
            notes,
            total: o.total,
            offset: 0,
        })
    })
}

/// Ergebnis der Namensprüfung für einen Kanalnamen.
#[derive(Debug, Clone, PartialEq)]
pub struct NameStatus {
    pub server: String,
    pub taken: bool,
    pub claim_id: String,
    pub amount: u64,
    pub height: u32,
}

/// Reine Auswertung einer Hub-Antwort: vergeben, frei, oder nicht beurteilbar.
fn name_status_from(server: &str, items: &[Resolved], rejected: usize) -> Result<NameStatus, String> {
    if let Some(r) = items.first() {
        return Ok(NameStatus { server: server.to_string(), taken: true, claim_id: r.claim_id.clone(), amount: r.amount, height: r.height });
    }
    if rejected > 0 {
        return Err("Antwort des Servers nicht prüfbar, bitte später noch einmal versuchen".to_string());
    }
    Ok(NameStatus { server: server.to_string(), taken: false, claim_id: String::new(), amount: 0, height: 0 })
}

/// Ist `@name` schon vergeben? (Unbestätigte Claims im Mempool sieht der Hub nicht.)
pub fn name_status(full_name: &str) -> Result<NameStatus, String> {
    let a = resolve(full_name)?;
    name_status_from(&a.server, &a.items, a.rejected)
}

/// `kind`: "" (alles), "stream" (nur Videos/Dateien) oder "channel" (nur Kanäle).
pub fn search(text: &str, n: usize, kind: &str, order: &str) -> Result<Answer, String> {
    let text = text.trim();
    if text.is_empty() || text.len() > 200 || text.chars().any(|c| c.is_control()) {
        return Err("Suchtext leer oder ungültig".to_string());
    }
    let n = n.clamp(1, MAX_SEARCH);
    with_hub(|c, addr| {
        let ct = match kind {
            "channel" | "stream" => format!(",\"claim_type\":\"{kind}\""),
            _ => String::new(),
        };
        let ob = match order {
            "effective_amount" | "support_amount" | "release_time" => format!(",\"order_by\":[\"{order}\"]"),
            _ => String::new(),
        };
        let params = format!("{{\"text\":{},\"limit\":{}{}{}}}", jstr(text), n, ct, ob);
        let o = c.outputs("blockchain.claimtrie.search", &params)?;
        let txos: Vec<claim::Txo> = o.txos.iter().take(n).cloned().collect();
        let (items, rejected) = build(c, &txos, &o.extra)?;
        Ok(Answer {
            server: addr.to_string(),
            items,
            rejected,
            notes: Vec::new(),
            total: o.total,
            offset: 0,
        })
    })
}

/// Rettungsliste: Streams mit der meisten Unterstützung (effective_amount, absteigend), veröffentlicht im Fenster
/// `from` bis `to` (Unix-Sekunden). Nur Streams mit Quelle und gültiger Kanal-Signatur. Der Hub liefert je Anfrage
/// höchstens `MAX_SEARCH` Treffer und nur die ersten rund 10.000 je Fenster, deshalb wird nach Zeitfenstern geschnitten.
pub fn top_by_amount(from: u64, to: u64, offset: u64, n: usize) -> Result<Answer, String> {
    let n = n.clamp(1, MAX_SEARCH);
    let offset = offset.min(10_000);
    with_hub(|c, addr| {
        let params = format!(
            "{{\"claim_type\":\"stream\",\"has_source\":true,\"has_channel_signature\":true,\"valid_channel_signature\":true,\"order_by\":[\"effective_amount\"],\"release_time\":[\">={}\",\"<{}\"],\"offset\":{},\"limit\":{}}}",
            from, to, offset, n
        );
        let o = c.outputs("blockchain.claimtrie.search", &params)?;
        let txos: Vec<claim::Txo> = o.txos.iter().take(n).cloned().collect();
        let (items, rejected) = build(c, &txos, &o.extra)?;
        Ok(Answer {
            server: addr.to_string(),
            items,
            rejected,
            notes: Vec::new(),
            total: o.total,
            offset,
        })
    })
}

/// Videos eines Kanals, neueste zuerst, seitenweise. `channel_id` ist die 40-stellige Claim-ID.
pub fn channel(channel_id: &str, offset: u64, n: usize) -> Result<Answer, String> {
    channel_by(channel_id, offset, n, "release_time")
}

/// Wie `channel`, mit wählbarer Sortierung (neueste zuerst): "release_time" (Veröffentlichungsdatum
/// laut Claim) oder "creation_height" (Zeitpunkt, an dem der Claim in die Kette kam).
pub fn channel_by(channel_id: &str, offset: u64, n: usize, order: &str) -> Result<Answer, String> {
    channel_page(channel_id, offset, n, order, 0)
}

/// Wie `channel_by`, mit Zeit-Cursor: `before` > 0 liefert nur Videos, die vor diesem Zeitpunkt
/// (Unix-Sekunden, nur bei Sortierung nach Datum) veröffentlicht wurden, höchstens sechs Minuten mehr. Damit lassen sich
/// Kanäle jenseits der Grenze des Hubs (`capped`) vollständig durchblättern: mit dem Zeitpunkt des letzten Eintrags + 1.
pub fn channel_page(channel_id: &str, offset: u64, n: usize, order: &str, before: u64) -> Result<Answer, String> {
    channel_page_t(channel_id, offset, n, order, before, "")
}

/// Arten, die der Hub kennt: video, audio, image, document, binary (alles Unbekannte, auch Programme) und model. Einen anderen Namen
/// wie „software“ macht er zu `null`, und die Suche kann daran scheitern.
fn type_filter(stype: &str) -> String {
    match stype {
        "document" | "video" | "audio" | "image" => format!(",\"stream_types\":[\"{stype}\"]"),
        "files" => ",\"stream_types\":[\"binary\",\"document\"]".to_string(),
        "media" => ",\"stream_types\":[\"video\",\"audio\",\"image\",\"binary\",\"model\"]".to_string(),
        _ => String::new(),
    }
}

/// Hat der Kanal Artikel oder andere Dokumente? Zehn Minuten gemerkt.
static DOCS: std::sync::Mutex<Vec<(String, std::time::Instant, bool)>> = std::sync::Mutex::new(Vec::new());

fn docs_known(id: &str) -> Option<bool> {
    DOCS.lock().ok()?.iter().find(|(k, t, _)| k == id && t.elapsed() < Duration::from_secs(600)).map(|x| x.2)
}

fn docs_put(id: &str, d: bool) {
    if let Ok(mut g) = DOCS.lock() {
        g.retain(|(k, t, _)| k != id && t.elapsed() < Duration::from_secs(600));
        g.push((id.to_string(), std::time::Instant::now(), d));
    }
}

/// Eine Frage nach den Einträgen eines Kanals. `more`: weitere Bedingungen als fertiges JSON.
fn chan_query(id: &str, more: &str, limit: usize) -> String {
    format!("{{\"channel_ids\":[{}],\"claim_type\":\"stream\"{more},\"limit\":{limit}}}", jstr(id))
}

fn has_docs(c: &mut Conn, id: &str) -> Result<bool, String> {
    if let Some(d) = docs_known(id) {
        return Ok(d);
    }
    let d = c.totals(&[chan_query(id, &type_filter("document"), 1)])?[0] > 0;
    docs_put(id, d);
    Ok(d)
}

/// Wie `channel_page`, mit Dateityp-Filter im Hub: "document", "video", "audio", "image", "files" oder "media" (alles außer Dokumenten), leer = alle.
/// Hat ein Kanal keine Dokumente, bleibt "media" ohne Filter: Livestreams ohne Datei haben für den Hub keine Art und fielen sonst heraus.
pub fn channel_page_t(channel_id: &str, offset: u64, n: usize, order: &str, before: u64, stype: &str) -> Result<Answer, String> {
    let id = channel_id.trim().to_ascii_lowercase();
    if id.len() != 40 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Kanal-ID muss 40 Hex-Zeichen haben".to_string());
    }
    // "release_time_asc" = älteste zuerst (Hub: Aufsteigend mit Präfix ^); der Zeit-Cursor `before` heißt dann „ab“ (">=")
    let asc = order == "release_time_asc";
    let order = match order {
        "creation_height" => "creation_height",
        "effective_amount" => "effective_amount",
        "support_amount" => "support_amount",
        _ => "release_time",
    };
    let n = n.clamp(1, MAX_SEARCH);
    let offset = offset.min(100_000);
    with_hub(|c, addr| {
        let cut = if before > 0 && order == "release_time" {
            format!(",\"release_time\":\"{}{}\"", if asc { ">=" } else { "<" }, hub_time(before, asc))
        } else if order == "release_time" {
            // Neueste zuerst: Claims mit weit in der Zukunft liegendem Datum kommen nicht nach oben
            format!(",\"release_time\":\"<{}\"", crate::stats::now() + FUTURE_SLACK)
        } else {
            String::new()
        };
        const M: &str = "blockchain.claimtrie.search";
        let list = |ty: &str| chan_query(&id, &format!("{ty},\"order_by\":[\"{}{order}\"],\"offset\":{offset}{cut}", if asc { "^" } else { "" }), n);
        let o = match (stype, docs_known(&id)) {
            // Ob der Kanal Dokumente hat, ist noch offen: beide Listen gleich mitfragen, statt erst die Antwort abzuwarten
            ("media", None) => {
                let mut r = c.call_many(M, &[chan_query(&id, &type_filter("document"), 1), list(&type_filter(stype)), list("")])?;
                let docs = read_outputs(M, r[0].as_ref().map_err(|e| e.clone())?)?.total > 0;
                docs_put(&id, docs);
                read_outputs(M, &r.swap_remove(if docs { 1 } else { 2 })?)?
            }
            ("media", Some(false)) => c.outputs(M, &list(""))?,
            _ => c.outputs(M, &list(&type_filter(stype)))?,
        };
        let txos: Vec<claim::Txo> = o.txos.iter().take(n).cloned().collect();
        let (items, rejected) = build(c, &txos, &o.extra)?;
        Ok(Answer {
            server: addr.to_string(),
            items,
            rejected,
            notes: Vec::new(),
            total: o.total,
            offset,
        })
    })
}

/// Ein Abschnitt einer langen Liste, siehe `channel_list`. Er beginnt mit dem Eintrag Nummer `at`. Gefragt wird mit `before`, und die ersten
/// `skip` Treffer davon gehören noch zum Abschnitt davor (mehrere Einträge können dieselbe Zeit haben, und der Suchserver rundet Zeiten).
#[derive(Clone, Copy)]
struct Part {
    at: u64,
    before: u64,
    skip: u64,
}

/// Abschnitte der zuletzt durchgeblätterten Listen, zehn Minuten gemerkt.
static PARTS: std::sync::Mutex<Vec<(String, std::time::Instant, Vec<Part>)>> = std::sync::Mutex::new(Vec::new());
/// Länge eines Abschnitts. Sie wird kurz, sobald ein Suchserver nur die ersten 1.000 Einträge hergibt.
static PART_LEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(9_600);
const PART_SHORT: u64 = 960;

/// Eine Seite eines Kanals, wie weit hinten auch immer. Ein Suchserver liefert nur den Anfang einer Liste (siehe `capped`). Wer weiter
/// blättert, bekommt sie deshalb in Abschnitten: Der nächste beginnt mit dem Zeitpunkt des letzten Eintrags. Das geht nur nach Datum, in
/// anderer Reihenfolge endet die Liste dort. `total` stimmt, solange es keine der Grenzen ist.
pub fn channel_list(id: &str, offset: u64, n: usize, order: &str, before: u64, stype: &str) -> Result<Answer, String> {
    use std::sync::atomic::Ordering::Relaxed;
    let ask = |off: u64, n: usize, before: u64| channel_page_t(id, off, n, order, before, stype);
    let (asc, n) = (order == "release_time_asc", n.clamp(1, MAX_SEARCH));
    if matches!(order, "creation_height" | "effective_amount" | "support_amount") {
        let at = offset.min(WINDOW - n as u64);
        let mut a = ask(at, n, before)?;
        a.items.drain(..a.items.len().min((offset - at) as usize));
        return Ok(Answer { offset, ..a });
    }
    let key = format!("{id} {asc} {before} {stype}");
    let known = PARTS.lock().ok().and_then(|g| g.iter().find(|(k, t, _)| *k == key && t.elapsed() < Duration::from_secs(600)).map(|x| x.2.clone()));
    let mut parts = known.clone().unwrap_or_else(|| vec![Part { at: 0, before, skip: 0 }]);
    let whole = |p: &Part, total: u64| if capped(total) { total } else { p.at + total.saturating_sub(p.skip) };
    let answer = loop {
        let p = *parts.iter().rev().find(|p| p.at <= offset).unwrap_or(&parts[0]);
        let (off, len) = (offset.saturating_sub(p.at), PART_LEN.load(Relaxed));
        if off < len {
            let a = ask(p.skip + off, n, p.before)?;
            let got = a.items.len() + a.rejected;
            if got < n && len > PART_SHORT && (capped(a.total) || p.skip + off + (got as u64) < a.total) {
                PART_LEN.store(PART_SHORT, Relaxed); // Die Liste endet, obwohl noch etwas kommen müsste
                continue;
            }
            break Answer { offset, total: whole(&p, a.total), ..a };
        }
        // Der nächste Abschnitt beginnt nach dem letzten Eintrag dieses Abschnitts, der eine Zeit nennt
        let from = p.skip + len - MAX_SEARCH as u64;
        let a = ask(from, MAX_SEARCH, p.before)?;
        let last = a.items.iter().rposition(|r| r.info.release_time > 0);
        let next = last.map(|i| (i, a.items[i].info.release_time + !asc as u64));
        let Some((i, time)) = next.filter(|(_, t)| p.before == 0 || if asc { *t > p.before } else { *t < p.before }) else {
            if a.items.is_empty() && len > PART_SHORT {
                PART_LEN.store(PART_SHORT, Relaxed);
                continue;
            }
            break Answer { offset, total: whole(&p, a.total), items: Vec::new(), rejected: 0, ..a };
        };
        let mut skip = 0;
        for k in 0..5 {
            let b = ask(k * MAX_SEARCH as u64, MAX_SEARCH, time)?;
            if let Some(j) = b.items.iter().position(|r| r.claim_id == a.items[i].claim_id) {
                skip = k * MAX_SEARCH as u64 + j as u64 + 1;
                break;
            }
        }
        parts.push(Part { at: p.at + from - p.skip + i as u64 + 1, before: time, skip });
    };
    if parts.len() > known.map_or(1, |v| v.len()) {
        if let Ok(mut g) = PARTS.lock() {
            g.retain(|(k, t, _)| *k != key && t.elapsed() < Duration::from_secs(600));
            if g.len() > 50 {
                g.clear();
            }
            g.push((key, std::time::Instant::now(), parts));
        }
    }
    Ok(answer)
}

/// Mehr meldet ein Suchserver nicht: ältere höchstens 10.000 Treffer, neuere höchstens 1.000. Steht eine dieser Zahlen da, können es
/// mehr sein, und weiter hinten liefert er auch keine Einträge mehr.
pub fn capped(total: u64) -> bool {
    total >= 10_000 || total == 1_000
}

/// So weit reicht eine Liste höchstens. Danach geht es mit einem früheren Zeitpunkt (`before`) weiter.
pub const WINDOW: u64 = 10_000;

/// Ist an dieser Stelle nur die Liste zu Ende, der Kanal aber nicht? `empty`: Hier kam nichts mehr. Manche Suchserver zählen weiter, als sie
/// liefern (die Fassung in Go: 1.000 Einträge).
pub fn cut_off(total: u64, off: u64, empty: bool) -> bool {
    capped(total) && off >= total.min(WINDOW) || empty && off > 0 && off < total
}

/// Suchserver runden jede Zeitangabe auf die nächsten vollen sechs Minuten auf. Eine Grenze auf volle sechs Minuten (etwa Neujahr) sitzt
/// genau, wenn sie die sechs Minuten davor bekommen. Andere Grenzen dürfen ein paar Einträge zu viel bringen, aber keinen zu wenig.
fn hub_time(t: u64, from: bool) -> u64 {
    if from || t % 360 == 0 {
        t.saturating_sub(360)
    } else {
        t
    }
}

/// Einträge je Art, wie sie im Kanalkopf stehen: gesamt, Video, Dokument, Audio, Bild, und wie viele die Liste ohne Dokumente hat (siehe
/// `channel_page_t`). `hub`: gesamt, die vier Arten, Übriges und Livestreams ohne Datei, wie der Suchserver sie zählt. `own`: Einträge laut
/// eigener Zählung (`chansize.rs`), die keine Grenze kennt. Reicht die Zählung des Suchservers nur bei einer Art nicht, ist sie der Rest.
/// Das zweite Ergebnis: Eine Zahl ist noch die Grenze, es sind so viele oder mehr.
fn type_counts(hub: [u64; 7], own: Option<u64>) -> ([u64; 6], bool) {
    let [all, mut part @ ..] = hub;
    let total = own.filter(|_| capped(all)).map_or(all, |n| n.max(all));
    let open: Vec<usize> = (0..part.len()).filter(|&i| capped(part[i])).collect();
    let known = own.is_some() || !capped(all);
    if let (true, [i]) = (known, &open[..]) {
        let rest: u64 = part.iter().enumerate().filter(|(k, _)| k != i).map(|(_, n)| n).sum();
        part[*i] = part[*i].max(total.saturating_sub(rest));
    }
    let list = if part[1] > 0 { total.saturating_sub(part[1] + part[5]) } else { total };
    ([total, part[0], part[1], part[2], part[3], list], !known || open.len() > 1)
}

/// Anzahl der Beiträge je Dateityp in einem Kanal (für den Kanalkopf), siehe `type_counts`.
/// Das Ergebnis wird 10 Minuten zwischengespeichert, damit das Öffnen eines Kanals den Hub nicht jedes Mal fünfmal fragt.
static CHTYPES: std::sync::Mutex<Vec<(String, std::time::Instant, [u64; 7])>> = std::sync::Mutex::new(Vec::new());

pub fn channel_types(channel_id: &str) -> Result<String, String> {
    let id = channel_id.trim().to_ascii_lowercase();
    if id.len() != 40 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Kanal-ID muss 40 Hex-Zeichen haben".to_string());
    }
    let known = CHTYPES.lock().ok().and_then(|g| g.iter().find(|(k, t, _)| *k == id && t.elapsed() < Duration::from_secs(600)).map(|x| x.2));
    let hub = match known {
        Some(n) => n,
        None => {
            let n = with_hub(|c, _| {
                let mut n = [0; 7];
                n[..5].copy_from_slice(&c.totals(&["", "video", "document", "audio", "image"].map(|t| chan_query(&id, &type_filter(t), 1)))?);
                if capped(n[0]) {
                    // Sonst zählten auch die als Videos
                    n[5..].copy_from_slice(&c.totals(&[",\"stream_types\":[\"binary\",\"model\"]", ",\"has_source\":false"].map(|t| chan_query(&id, t, 1)))?);
                }
                Ok(n)
            })?;
            if let Ok(mut g) = CHTYPES.lock() {
                g.retain(|(k, t, _)| *k != id && t.elapsed() < Duration::from_secs(3600));
                if g.len() > 200 {
                    g.clear();
                }
                g.push((id.clone(), std::time::Instant::now(), n));
            }
            n
        }
    };
    // Ist der Kanal noch nicht durchgezählt, reicht die Summe der Jahre. In dieser Liste fehlen Dokumente und Livestreams ohne Datei
    let years = || listed(&id).filter(|_| !capped(hub[2])).map(|n| (if hub[2] > 0 { n + hub[2] + hub[6] } else { n }, false));
    let own = if capped(hub[0]) { crate::chansize::count(&id).or_else(years) } else { None };
    let ([total, video, doc, audio, image, list], more) = type_counts(hub, own.map(|x| x.0));
    let approx = own.is_some_and(|x| x.1);
    Ok(format!("{{\"ok\":true,\"total\":{total},\"video\":{video},\"doc\":{doc},\"audio\":{audio},\"image\":{image},\"list\":{list},\"more\":{more},\"approx\":{approx}}}"))
}

/// Unix-Zeit (UTC) für den 1. Januar 0:00 eines Jahres (ab 1970).
pub fn jan1(year: i64) -> i64 {
    let y = year - 1;
    let days = 365 * (year - 1970) + (y / 4 - 1969 / 4) - (y / 100 - 1969 / 100) + (y / 400 - 1969 / 400);
    days * 86400
}

/// Jahr (UTC) zu einer Unix-Zeit.
pub fn year_of(ts: i64) -> i64 {
    let mut y = 1970 + ts.max(0) / 31_556_952;
    while jan1(y) > ts {
        y -= 1;
    }
    while jan1(y + 1) <= ts {
        y += 1;
    }
    y
}

/// Beiträge je Jahr (UTC) in einem Kanal, neueste Jahre zuerst: `{"ok":true,"total":N,"years":[[2026,12],[2025,40],…]}`.
/// Zwischengespeichert für 10 Minuten.
static CHYEARS: std::sync::Mutex<Vec<(String, std::time::Instant, String, u64)>> = std::sync::Mutex::new(Vec::new());

/// Einträge der Liste ohne Dokumente, wenn die Jahre eines Kanals vor Kurzem gezählt wurden.
fn listed(id: &str) -> Option<u64> {
    let key = format!("{id}media");
    CHYEARS.lock().ok()?.iter().find(|(k, t, ..)| *k == key && t.elapsed() < Duration::from_secs(3600)).map(|x| x.3)
}

/// Zählt die Einträge von `a` bis vor `b`. Kommt der Suchserver damit nicht zu Ende (`capped`), dann Hälfte für Hälfte.
fn count_between(count: &mut dyn FnMut(i64, i64) -> Result<u64, String>, a: i64, b: i64) -> Result<u64, String> {
    let n = count(a, b)?;
    count_more(count, a, b, n)
}

/// `n`: was der Suchserver für den ganzen Zeitraum nennt.
fn count_more(count: &mut dyn FnMut(i64, i64) -> Result<u64, String>, a: i64, b: i64, n: u64) -> Result<u64, String> {
    if !capped(n) || b - a < 7_200 {
        return Ok(n);
    }
    let mid = a + (b - a) / 720 * 360; // volle sechs Minuten, siehe `hub_time`
    Ok(n.max(count_between(count, a, mid)? + count_between(count, mid, b)?))
}

pub fn channel_years(channel_id: &str, stype: &str) -> Result<String, String> {
    let id = channel_id.trim().to_ascii_lowercase();
    if id.len() != 40 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Kanal-ID muss 40 Hex-Zeichen haben".to_string());
    }
    let key = format!("{id}{stype}");
    if let Ok(g) = CHYEARS.lock() {
        if let Some((_, t, j, _)) = g.iter().find(|(k, ..)| *k == key) {
            if t.elapsed() < Duration::from_secs(600) {
                return Ok(j.clone());
            }
        }
    }
    // Jedes Jahr zählt für sich, von heute zurück, bis alle Einträge beisammen sind. Übernommene YouTube-Videos tragen ihr altes Datum,
    // deshalb kann es bis 2005 gehen.
    let (json, total) = with_hub(|c, _| {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        let y1 = year_of(now);
        let ty = if stype == "media" && !has_docs(c, &id)? { String::new() } else { type_filter(stype) };
        let at = |t: i64| hub_time(t as u64, false);
        let ask = |time: String| chan_query(&id, &format!("{ty},\"release_time\":{time}"), 1);
        let span = |a: i64, b: i64| ask(format!("[\">={}\",\"<{}\"]", at(a), at(b)));
        let until = |t: i64| ask(format!("\"<{}\"", at(t)));
        // Mehrere Jahre in einem Zug: zuerst zwei samt der Gesamtzahl, damit sind junge Kanäle fertig, danach je sechs
        let years: Vec<i64> = (2005..=y1).rev().collect();
        let (first, rest) = years.split_at(2.min(years.len()));
        let (mut parts, mut total, mut all) = (Vec::new(), 0u64, 0);
        'done: for (i, part) in std::iter::once(first).chain(rest.chunks(6)).enumerate() {
            let mut q: Vec<String> = part.iter().map(|&y| span(jan1(y), jan1(y + 1))).collect();
            if i == 0 {
                q.push(until(jan1(y1 + 1)));
            }
            let got = c.totals(&q)?;
            if i == 0 {
                all = got[part.len()];
            }
            for (&y, &n) in part.iter().zip(&got) {
                let n = count_more(&mut |a, b| Ok(c.totals(&[span(a, b)])?[0]), jan1(y), jan1(y + 1), n)?;
                if n > 0 {
                    total += n;
                    parts.push(format!("[{y},{n}]"));
                }
                // Gezählt ist alles, wenn die Summe stimmt. Kennt der Suchserver sie nicht, fragt der Node nach einem leeren Jahr, ob davor noch etwas liegt
                if !capped(all) && total >= all {
                    break 'done;
                }
                if capped(all) && (n == 0 || y == 2005) {
                    let older = c.totals(&[until(jan1(y))])?[0];
                    if older == 0 || y == 2005 {
                        total += older;
                        break 'done;
                    }
                }
            }
        }
        let total = if capped(all) { total } else { all };
        Ok((format!("{{\"ok\":true,\"total\":{total},\"years\":[{}]}}", parts.join(",")), total))
    })?;
    if let Ok(mut g) = CHYEARS.lock() {
        g.retain(|(k, t, ..)| *k != key && t.elapsed() < Duration::from_secs(3600));
        if g.len() > 200 {
            g.clear();
        }
        g.push((key, std::time::Instant::now(), json.clone(), total));
    }
    Ok(json)
}

/// Themen-Schlagwörter säubern: klein, nur Buchstaben/Ziffern/Leerzeichen/Bindestrich, höchstens 5 je 30 Zeichen.
pub fn clean_tags(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in raw.split(',') {
        let t: String = t.trim().to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-').take(30).collect();
        let t = t.trim().to_string();
        if !t.is_empty() && !out.contains(&t) {
            out.push(t);
        }
        if out.len() == 5 {
            break;
        }
    }
    out
}

/// Parameter für den Entdecken-Feed (ohne Suchtext). `order`: "new", "trend" oder "top".
/// `days` nur für "top" (0 = ganze Zeit). `lang`: Sprachcode wie "de" oder leer. Reine Funktion, für Tests.
pub fn discover_params(order: &str, lang: &str, tags: &[String], days: u64, offset: u64, n: usize, now: u64) -> String {
    discover_params_k("video", order, lang, tags, days, offset, n, now)
}

/// Dateitypen und Standard-Tags je Bereich. Gibt es keinen Eintrag, wird "video" genommen.
/// Unsere Veröffentlichen-Funktion setzt für fast alles `binary`; Software und 3D werden deshalb über Tags gefunden.
pub fn kind_filter(kind: &str) -> (&'static str, &'static [&'static str]) {
    match kind {
        "software" => ("\"binary\"", &["software", "programm", "app", "apk", "installer", "tool", "foss", "opensource", "windows", "linux", "android"]),
        "3d" => ("\"model\",\"binary\"", &["3d-print", "3d-druck", "3dprint", "3dprinting", "3d", "stl", "3mf", "3d-model"]),
        "ai" => ("\"binary\",\"document\"", &["ai", "ki", "llm", "gguf", "safetensors", "lora", "checkpoint", "stable-diffusion", "onnx", "dataset", "machine-learning", "ollama", "llama", "whisper", "comfyui"]),
        "other" => ("\"binary\",\"document\"", &[]),
        "article" | "book" => ("\"document\"", &[]),
        "reflector" => ("\"document\",\"binary\"", &["lbrynode-reflector"]),
        "photo" => ("\"image\"", &[]),
        "audio" => ("\"audio\"", &[]),
        // Kurzvideos: nur Videos; die Länge wird in discover_params_k über "duration" begrenzt
        "short" => ("\"video\"", &[]),
        "comic" => ("\"document\",\"binary\"", &["comic", "comics", "manga", "cbz", "cbr", "comic-book"]),
        _ => ("\"video\"", &[]),
    }
}

/// Wie weit ein Veröffentlichungsdatum in der Zukunft liegen darf (Ankündigung): eine Woche.
pub const FUTURE_SLACK: u64 = 7 * 86400;

/// So alt darf ein Video in den Trends höchstens sein.
const TREND_DAYS: u64 = 365;

pub fn discover_params_k(kind: &str, order: &str, lang: &str, tags: &[String], days: u64, offset: u64, n: usize, now: u64) -> String {
    let (types, default_tags) = kind_filter(kind);
    let tags: Vec<String> = if tags.is_empty() { default_tags.iter().map(|t| t.to_string()).collect() } else { tags.to_vec() };
    let tags = &tags[..];
    // Trends unter allen Videos: Was gerade läuft, ist fast immer jünger als ein Jahr, und die kürzere Liste sortiert der Suchserver mehr als
    // doppelt so schnell. Bei seltenen Inhalten und Themen bliebe dagegen zu wenig übrig.
    let recent = order == "trend" && tags.is_empty() && types == "\"video\"";
    let mut p = format!("{{\"claim_type\":\"stream\",\"stream_types\":[{types}],\"has_source\":true,\"has_channel_signature\":true,\"valid_channel_signature\":true,\"limit_claims_per_channel\":2");
    match order {
        "trend" if recent => p.push_str(&format!(",\"order_by\":[\"trending_group\",\"trending_mixed\"],\"release_time\":[\">{}\",\"<{}\"]", now.saturating_sub(TREND_DAYS * 86400), now + FUTURE_SLACK)),
        "trend" => p.push_str(&format!(",\"order_by\":[\"trending_group\",\"trending_mixed\"],\"release_time\":\"<{}\"", now + FUTURE_SLACK)),
        "top" => {
            p.push_str(",\"order_by\":[\"effective_amount\"]");
            if days > 0 {
                p.push_str(&format!(",\"release_time\":[\">{}\",\"<{}\"]", now.saturating_sub(days.min(3650) * 86400), now + FUTURE_SLACK));
            } else {
                p.push_str(&format!(",\"release_time\":\"<{}\"", now + FUTURE_SLACK));
            }
        }
        // neueste zuerst; Claims mit Datum in der Zukunft (beliebter Spam-Trick) bleiben draußen
        _ => p.push_str(&format!(",\"order_by\":[\"release_time\"],\"release_time\":\"<{now}\"")),
    }
    if lang.len() == 2 && lang.bytes().all(|b| b.is_ascii_lowercase()) {
        p.push_str(&format!(",\"any_languages\":[\"{lang}\"]"));
    }
    if kind == "short" {
        p.push_str(",\"duration\":\"<=90\"");
    }
    if !tags.is_empty() {
        p.push_str(&format!(",\"any_tags\":[{}]", tags.iter().map(|t| jstr(t)).collect::<Vec<_>>().join(",")));
    }
    p.push_str(&format!(",\"offset\":{},\"limit\":{}}}", offset.min(100_000), n.clamp(1, MAX_SEARCH)));
    p
}

/// Einträge je Seite von `discover_pages`.
pub const DISCOVER_PAGE: usize = 12;

/// Feed ohne Abos: neueste, Trends oder beliebteste Videos, auf Wunsch nach Sprache und Thema gefiltert, oder ein Dateibereich ("software", "3d",
/// "other"). Für die Oberfläche geht das über `hublists`.
pub fn discover_kind(kind: &str, order: &str, lang: &str, tags: &str, days: u64, offset: u64) -> Result<Answer, String> {
    let mut r = None;
    discover_pages(kind, order, lang, tags, days, offset, 1, &mut |a| r = Some(a))?;
    r.ok_or_else(|| "keine Antwort".to_string())
}

/// Mehrere Seiten hintereinander, `out` bekommt jede, sobald sie fertig ist. Die erste Frage geht allein hinaus, damit nichts sie aufhält. Kaum ist
/// sie beantwortet, folgen die anderen zugleich: Meist weiß der Suchserver dann noch, was er gerechnet hat, und wenn nicht, wartet niemand darauf.
#[allow(clippy::too_many_arguments)]
pub fn discover_pages(kind: &str, order: &str, lang: &str, tags: &str, days: u64, offset: u64, pages: usize, out: &mut dyn FnMut(Answer)) -> Result<(), String> {
    const M: &str = "blockchain.claimtrie.search";
    let (n, offset) = (DISCOVER_PAGE, offset.min(100_000));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let tags = clean_tags(tags);
    let at = |i: usize| offset + (i * n) as u64;
    let params: Vec<String> = (0..pages).map(|i| discover_params_k(kind, order, lang, &tags, days, at(i), n, now)).collect();
    let mut done = 0;
    with_hub_mut(true, |c, addr| {
        let mut ids = vec![c.send(M, &params[done])?];
        while let Some(&id) = ids.first() {
            let r = c.take(M, id)?;
            ids.remove(0);
            if ids.is_empty() && done + 1 < pages {
                ids = params[done + 1..].iter().map(|p| c.send(M, p)).collect::<Result<_, _>>()?;
            }
            let o = read_outputs(M, &r)?;
            let txos: Vec<claim::Txo> = o.txos.iter().take(n).cloned().collect();
            let (items, rejected) = build(c, &txos, &o.extra)?;
            out(Answer { server: addr.to_string(), items, rejected, notes: Vec::new(), total: o.total, offset: at(done) });
            done += 1;
        }
        Ok(())
    })
}

// ------------------------------------------------------------------ Wallet (nur Ansicht, Beobachter-Schlüssel)
pub struct AddrBal {
    pub chain: u32,
    pub index: u32,
    pub address: String,
    /// Beträge in kleinsten Einheiten (1 LBC = 100 000 000).
    pub confirmed: i64,
    pub unconfirmed: i64,
}

pub struct WalletView {
    pub server: String,
    /// Nur benutzte Adressen (mit Verlauf).
    pub addrs: Vec<AddrBal>,
    pub next_receive: String,
    pub scanned: usize,
}

/// So weit sucht ein Konto höchstens nach benutzten Adressen. LBRY Desktop nimmt für jede Zahlung eine neue: Wer viel veröffentlicht oder
/// bekommt, hat Tausende. Was dahinter liegt, fehlt im Guthaben.
const MAX_SCAN: u32 = if cfg!(test) { 300 } else { 20_000 };

/// Sucht eine Adresse nach der anderen. Nur noch der Maßstab für `look_account`.
#[cfg(test)]
fn scan_account(
    c: &mut Conn,
    acct: &crate::lbrykeys::Account,
) -> Result<(Vec<AddrBal>, String, usize), String> {
    let mut used = Vec::new();
    let mut next_receive = String::new();
    let mut scanned = 0usize;
    for (chain, gap) in [
        (crate::lbrykeys::CHAIN_RECEIVE, 20u32),
        (crate::lbrykeys::CHAIN_CHANGE, 6u32),
    ] {
        let mut empty = 0u32;
        let mut index = 0u32;
        while index < MAX_SCAN && empty < gap {
            let key = acct.key(chain, index)?;
            let address = crate::lbrykeys::address_from_public(&key.public);
            let sh = crate::lbrykeys::electrum_scripthash(&crate::lbrykeys::script_for_public(
                &key.public,
            ));
            let hist = c.call(
                "blockchain.scripthash.get_history",
                &format!("[{}]", jstr(&sh)),
            )?;
            scanned += 1;
            let n = match &hist {
                Json::Arr(a) => a.len(),
                _ => 0,
            };
            if n > 0 {
                empty = 0;
                let b = c.call(
                    "blockchain.scripthash.get_balance",
                    &format!("[{}]", jstr(&sh)),
                )?;
                let num = |k: &str| b.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0) as i64;
                used.push(AddrBal {
                    chain,
                    index,
                    address,
                    confirmed: num("confirmed"),
                    unconfirmed: num("unconfirmed"),
                });
            } else {
                if chain == crate::lbrykeys::CHAIN_RECEIVE && next_receive.is_empty() {
                    next_receive = address;
                }
                empty += 1;
            }
            index += 1;
        }
    }
    Ok((used, next_receive, scanned))
}

/// Eine benutzte Adresse beim Ansehen der Wallet, mit ihren Transaktionen (ID, Höhe).
struct Seen {
    chain: u32,
    index: u32,
    address: String,
    script: Vec<u8>,
    /// Die Frage nach dieser Adresse, wie der Server sie erwartet
    ask: String,
    txs: Vec<(String, i64)>,
}

/// Alle benutzten Adressen eines Kontos: vorwärts, bis 20 (Wechselgeld: 6) hintereinander leer sind. Stellt viele Fragen zugleich, statt jede
/// Antwort einzeln abzuwarten. Dass dabei dieselben herauskommen wie bei einer nach der anderen, prüft ein Test.
fn look_account(c: &mut Conn, acct: &crate::lbrykeys::Account) -> Result<(Vec<Seen>, String, usize), String> {
    struct Row {
        chain: u32,
        gap: u32,
        next: u32,
        empty: u32,
        used: Vec<Seen>,
    }
    let mut rows = [(crate::lbrykeys::CHAIN_RECEIVE, 20u32), (crate::lbrykeys::CHAIN_CHANGE, 6u32)]
        .map(|(chain, gap)| Row { chain, gap, next: 0, empty: 0, used: Vec::new() });
    let (mut next_receive, mut scanned) = (String::new(), 0usize);
    loop {
        let mut asked = Vec::new();
        for (r, w) in rows.iter().enumerate().filter(|(_, w)| w.empty < w.gap) {
            // So viele, wie noch leer sein müssen, bis Schluss ist. Waren es schon viele benutzte, gleich mehr auf einmal
            let n = (w.gap - w.empty).max((w.next / 2).min(500));
            for index in w.next..(w.next + n).min(MAX_SCAN) {
                let public = acct.key(w.chain, index)?.public;
                let script = crate::lbrykeys::script_for_public(&public);
                let ask = format!("[{}]", jstr(&crate::lbrykeys::electrum_scripthash(&script)));
                asked.push((r, Seen { chain: w.chain, index, address: crate::lbrykeys::address_from_public(&public), script, ask, txs: Vec::new() }));
            }
        }
        if asked.is_empty() {
            break;
        }
        let params: Vec<String> = asked.iter().map(|(_, s)| s.ask.clone()).collect();
        for ((r, mut s), hist) in asked.into_iter().zip(c.call_many("blockchain.scripthash.get_history", &params)?) {
            let w = &mut rows[r];
            if w.empty >= w.gap {
                continue; // über das Ende hinaus gefragt
            }
            scanned += 1;
            w.next = s.index + 1;
            match hist? {
                Json::Arr(l) if !l.is_empty() => {
                    w.empty = 0;
                    s.txs = history_ids(l);
                    w.used.push(s);
                }
                _ => {
                    if s.chain == crate::lbrykeys::CHAIN_RECEIVE && next_receive.is_empty() {
                        next_receive = s.address;
                    }
                    w.empty += 1;
                }
            }
        }
    }
    let [a, b] = rows;
    Ok((a.used.into_iter().chain(b.used).collect(), next_receive, scanned))
}

/// Transaktionen einer Adresse (ID, Höhe; unbestätigt: höchstens 0) aus der Antwort auf `get_history`.
fn history_ids(l: Vec<Json>) -> Vec<(String, i64)> {
    l.iter().filter_map(|e| Some((e.get("tx_hash")?.as_str()?.to_lowercase(), e.get("height").and_then(|x| x.as_f64()).unwrap_or(0.0) as i64))).collect()
}

/// Guthaben und benutzte Adressen eines Kontos aus seinem xpub. Der Server sieht dabei alle Adressen.
pub fn wallet_view(xpub: &str) -> Result<WalletView, String> {
    let acct = crate::lbrykeys::Account::from_xpub(xpub)?;
    with_hub(|c, addr| {
        let (used, next_receive, scanned) = look_account(c, &acct)?;
        let params: Vec<String> = used.iter().map(|s| s.ask.clone()).collect();
        let mut addrs = Vec::with_capacity(used.len());
        for (s, b) in used.into_iter().zip(c.call_many("blockchain.scripthash.get_balance", &params)?) {
            let b = b?;
            let num = |k: &str| b.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0) as i64;
            addrs.push(AddrBal { chain: s.chain, index: s.index, address: s.address, confirmed: num("confirmed"), unconfirmed: num("unconfirmed") });
        }
        Ok(WalletView {
            server: addr.to_string(),
            addrs,
            next_receive,
            scanned,
        })
    })
}

pub fn wallet_json(v: &WalletView) -> String {
    let conf: i64 = v.addrs.iter().map(|a| a.confirmed).sum();
    let unconf: i64 = v.addrs.iter().map(|a| a.unconfirmed).sum();
    let items: Vec<String> = v
        .addrs
        .iter()
        .map(|a| {
            format!(
                "{{\"chain\":{},\"index\":{},\"address\":{},\"confirmed\":{},\"unconfirmed\":{}}}",
                a.chain,
                a.index,
                jstr(&a.address),
                a.confirmed,
                a.unconfirmed
            )
        })
        .collect();
    format!(
        "{{\"ok\":true,\"server\":{},\"confirmed\":{},\"unconfirmed\":{},\"next_receive\":{},\"scanned\":{},\"addresses\":[{}]}}",
        jstr(&v.server),
        conf,
        unconf,
        jstr(&v.next_receive),
        v.scanned,
        items.join(",")
    )
}

// ------------------------------------------------------------------ Wallet: Münzen holen und senden
pub struct SpendContext {
    pub server: String,
    pub coins: Vec<crate::tx::Coin>,
    pub change_address: String,
    pub change_script: Vec<u8>,
    /// Gebührensatz in Dewies pro Byte.
    pub rate: u64,
    pub fee_source: &'static str,
}

/// Eigener Support (gebundene Münze), den man zurückholen kann.
#[derive(Clone)]
pub struct SupportCoin {
    pub coin: crate::tx::Coin,
    pub name: String,
    pub claim_id: String,
    pub height: u32,
}

/// Ein eigener Claim-Ausgang (Stream, Kanal, Update), der an eine Adresse dieser Wallet geht.
#[derive(Clone, Debug)]
pub struct ClaimCoin {
    pub coin: crate::tx::Coin,
    pub name: String,
    pub claim_id: String,
    pub value: Vec<u8>,
    pub height: u32,
}

/// Gebührensatz aus estimatefee (LBC pro kB), begrenzt; sonst fester Ersatzwert.
fn fee_rate(c: &mut Conn) -> (u64, &'static str) {
    const FALLBACK: u64 = 50;
    match c
        .call("blockchain.estimatefee", "[2]")
        .ok()
        .and_then(|r| r.as_f64())
    {
        Some(f) if f > 0.0 && f < 1.0 => {
            let per_byte = (f * 100_000_000.0 / 1000.0).ceil() as u64;
            (per_byte.clamp(5, 500), "Server")
        }
        _ => (FALLBACK, "Ersatzwert"),
    }
}

/// Aktueller Gebührensatz für die Anzeige (Dewies je Byte). Höchstens einmal pro Minute beim Server erfragt.
pub fn fee_json() -> String {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    static CACHE: Mutex<Option<(Instant, u64, &'static str)>> = Mutex::new(None);
    if let Ok(g) = CACHE.lock() {
        if let Some((t, rate, src)) = *g {
            if t.elapsed() < Duration::from_secs(60) {
                return format!("{{\"ok\":true,\"rate\":{rate},\"source\":\"{src}\"}}");
            }
        }
    }
    match with_hub(|c, _| Ok(fee_rate(c))) {
        Ok((rate, src)) => {
            if let Ok(mut g) = CACHE.lock() {
                *g = Some((Instant::now(), rate, src));
            }
            format!("{{\"ok\":true,\"rate\":{rate},\"source\":\"{src}\"}}")
        }
        Err(e) => error_json(&e),
    }
}

/// Eigene ausgebbare Münzen (nur bestätigte, einfache Adressen). Wert und Skript werden NICHT dem Hub geglaubt,
/// sondern aus der Vortransaktion gelesen, deren Hash zur ID passen muss.
pub fn spend_context(xpub: &str) -> Result<SpendContext, String> {
    spend_scan(xpub).map(|(c, _)| c)
}

/// Wie `spend_context`, liefert zusätzlich die eigenen Supports (Support-Ausgänge, die an eigene Adressen gehen).
pub fn spend_scan(xpub: &str) -> Result<(SpendContext, Vec<SupportCoin>), String> {
    spend_scan_all(xpub).map(|(c, s, _)| (c, s))
}

/// Wie `spend_scan`, liefert zusätzlich die eigenen Claim-Ausgänge (zum Löschen oder Ändern).
pub fn spend_scan_all(xpub: &str) -> Result<(SpendContext, Vec<SupportCoin>, Vec<ClaimCoin>), String> {
    let acct = crate::lbrykeys::Account::from_xpub(xpub)?;
    with_hub(|c, addr| {
        let used = look_account(c, &acct)?.0;
        let params: Vec<String> = used.iter().map(|s| s.ask.clone()).collect();
        // Was auf den Adressen liegt: (Adresse, Transaktion, Ausgang, Höhe)
        let mut found: Vec<(&Seen, String, u32, u32)> = Vec::new();
        for (a, r) in used.iter().zip(c.call_many("blockchain.scripthash.listunspent", &params)?) {
            let Json::Arr(list) = r? else { continue };
            for u in list {
                let (Some(txid), Some(pos), Some(height)) = (
                    u.get("tx_hash").and_then(|x| x.as_str()),
                    u.get("tx_pos").and_then(|x| x.as_f64()),
                    u.get("height").and_then(|x| x.as_f64()),
                ) else {
                    continue;
                };
                // unbestätigt: nicht ausgeben
                if height > 0.0 {
                    found.push((a, txid.to_string(), pos as u32, height as u32));
                }
            }
        }
        let (mut coins, mut supports, mut claims) = (Vec::new(), Vec::new(), Vec::<ClaimCoin>::new());
        for part in found.chunks(200) {
            let mut ids: Vec<&str> = part.iter().map(|x| x.1.as_str()).collect();
            ids.sort_unstable();
            ids.dedup();
            let params: Vec<String> = ids.iter().map(|id| format!("[{}]", jstr(id))).collect();
            let mut raws = std::collections::HashMap::new();
            for (id, r) in ids.into_iter().zip(c.call_many("blockchain.transaction.get", &params)?) {
                raws.insert(id, claim::from_hex(r?.as_str().ok_or("transaction.get: result ist kein Text")?)?);
            }
            for (a, txid, pos, height) in part {
                let (pos, height) = (*pos, *height);
                let (value, sc) = crate::tx::coin_from_prev(&raws[txid.as_str()], txid, pos)?;
                let coin = crate::tx::Coin { txid: txid.clone(), vout: pos, value, script: sc, chain: a.chain, index: a.index };
                if coin.script == a.script {
                    coins.push(coin);
                    continue;
                }
                let Ok(cs) = claim::parse_claim_script(&coin.script) else { continue };
                if cs.pay != a.script {
                    continue;
                }
                let id = cs.claim_id.map(|mut id| {
                    id.reverse();
                    claim::to_hex(&id)
                });
                match (coin.script.first(), id) {
                    // Eigene Claims (Stream, Kanal, Update) merken; sie landen nie unter den freien Münzen
                    (Some(0xb5 | 0xb7), id) => {
                        let claim_id = match id {
                            Some(id) => id,
                            None => claim::claim_id_hex(&crate::tx::txid_bytes(txid)?, pos),
                        };
                        claims.push(ClaimCoin { coin, name: cs.name.clone(), claim_id, value: cs.value.clone(), height });
                    }
                    // Eigene Supports merken (zum Zurückholen)
                    (Some(0xb6), Some(claim_id)) if cs.kind == claim::ScriptKind::Support => supports.push(SupportCoin { coin, name: cs.name.clone(), claim_id, height }),
                    _ => {}
                }
            }
        }
        let next_change = used
            .iter()
            .filter(|a| a.chain == crate::lbrykeys::CHAIN_CHANGE)
            .map(|a| a.index + 1)
            .max()
            .unwrap_or(0);
        let ck = acct.key(crate::lbrykeys::CHAIN_CHANGE, next_change)?;
        let (rate, fee_source) = fee_rate(c);
        Ok((
            SpendContext {
                server: addr.to_string(),
                coins,
                change_address: crate::lbrykeys::address_from_public(&ck.public),
                change_script: crate::lbrykeys::script_for_public(&ck.public),
                rate,
                fee_source,
            },
            supports,
            claims,
        ))
    })
}

/// Sendet die fertige Transaktion; der Server muss dieselbe ID zurückmelden.
pub fn broadcast(raw: &[u8]) -> Result<String, String> {
    let want = crate::tx::txid_of(raw);
    let r = with_hub_mut(false, |c, _| {
        let r = c.call(
            "blockchain.transaction.broadcast",
            &format!("[{}]", jstr(&claim::to_hex(raw))),
        )?;
        let got = r
            .as_str()
            .ok_or("broadcast: unerwartete Antwort")?
            .to_lowercase();
        if got != want {
            return Err(format!("broadcast: Server meldet andere ID ({got})"));
        }
        Ok(want.clone())
    });
    if r.is_ok() {
        crate::mine::sent(raw); // nur für die Anzeige „Meine Inhalte“
    }
    r
}


// ------------------------------------------------------------------ SPV: Header und Merkle-Beweise vom Hub
struct ConnSource<'a> {
    c: &'a mut Conn,
}

impl crate::spv_run::HeaderSource for ConnSource<'_> {
    fn headers(&mut self, start: usize, count: usize) -> Result<Vec<u8>, String> {
        let r = self.c.call("blockchain.block.headers", &format!("[{start},{count},0,false]"))?;
        let hex = r.get("hex").and_then(|x| x.as_str()).ok_or("block.headers: Antwort ohne hex")?;
        claim::from_hex(hex)
    }

    fn tip_height(&mut self) -> Result<usize, String> {
        // wie das lbry-sdk: raw=true, dann kommt {"height":…, "hex":…}; ohne raw liefert der Hub zerlegte Felder
        let r = self.c.call("blockchain.headers.subscribe", "[true]")?;
        let r = match &r {
            Json::Arr(a) if !a.is_empty() => a[0].clone(),
            _ => r,
        };
        r.get("height")
            .or_else(|| r.get("block_height"))
            .and_then(|x| x.as_f64())
            .map(|h| h as usize)
            .ok_or_else(|| "headers.subscribe: keine Höhe".to_string())
    }
}

/// Header synchronisieren (Dauer: beim ersten Mal einige Minuten, danach Sekunden).
pub fn spv_sync(store: &crate::spv_run::Store, p: &crate::spv::Params, progress: &mut dyn FnMut(usize)) -> Result<crate::spv_run::SyncReport, String> {
    with_hub_mut(false, |c, _| crate::spv_run::sync(store, p, &mut ConnSource { c }, progress))
}

/// Merkle-Beweis aus der Antwort auf `get_merkle`: (Position, Zweig als Hex in Anzeige-Reihenfolge).
fn merkle(r: &Json) -> Result<(u64, Vec<String>), String> {
    let pos = r.get("pos").and_then(|x| x.as_f64()).ok_or("get_merkle: keine Position")? as u64;
    match r.get("merkle") {
        Some(Json::Arr(a)) => Ok((pos, a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())),
        _ => Err("get_merkle: kein Zweig".into()),
    }
}

// ------------------------------------------------------------------ Wallet: Verlauf
#[derive(Debug)]
pub struct HistItem {
    pub txid: String,
    pub height: i64,
    pub time: Option<u64>,
    pub net: i64,
    pub fee: Option<u64>,
    /// Trinkgeld, das noch am Eintrag gebunden ist (in `net` nicht enthalten)
    pub tip: u64,
    pub kind: &'static str,
    /// Eintrag, um den es geht: Name und Claim-ID, falls die Transaktion sie nennt
    pub name: String,
    pub claim: String,
    /// "ok" (Beweis geprüft), "fail" (Beweis passt nicht!), "nohdr" (Header noch nicht geladen), "none" (kein Beweis)
    pub proof: &'static str,
    pub confirmations: usize,
}

/// So viele Zahlungen holt der Verlauf auf einmal
pub const HISTORY_PAGE: usize = 100;

/// Zeitstempel aus einem LBRY-Header (112 Byte: Version, vorheriger Hash, Merkle, Claimtrie, Zeit, Bits, Nonce).
fn header_time(hex: &str) -> Option<u64> {
    let b = claim::from_hex(hex).ok()?;
    if b.len() < 104 {
        return None;
    }
    Some(u32::from_le_bytes(b[100..104].try_into().ok()?) as u64)
}

/// Skripte aller benutzten Adressen und alle Transaktionen des Kontos (ID, Höhe), die neueste zuerst, Unbestätigtes (Höhe höchstens 0) ganz oben.
fn account_txs(c: &mut Conn, acct: &crate::lbrykeys::Account) -> Result<(std::collections::HashSet<Vec<u8>>, Vec<(String, i64)>), String> {
    let mut own = std::collections::HashSet::new();
    let mut entries = std::collections::BTreeMap::new();
    for s in look_account(c, acct)?.0 {
        own.insert(s.script);
        entries.extend(s.txs);
    }
    Ok((own, newest_first(entries)))
}

fn newest_first(entries: std::collections::BTreeMap<String, i64>) -> Vec<(String, i64)> {
    let mut list: Vec<(String, i64)> = entries.into_iter().collect();
    list.sort_by_key(|(_, h)| std::cmp::Reverse(if *h <= 0 { i64::MAX } else { *h }));
    list
}

/// Verlauf des Kontos ab der `from`-ten Zahlung, höchstens `n`, dazu wie viele es insgesamt sind. Jede Transaktion wird geholt und ihr Hash
/// gegen die ID geprüft, die Beträge rechnen wir selbst.
pub fn wallet_history(xpub: &str, from: usize, n: usize) -> Result<(String, usize, Vec<HistItem>), String> {
    let acct = crate::lbrykeys::Account::from_xpub(xpub)?;
    with_hub(|c, addr| {
        let (own, all) = account_txs(c, &acct)?;
        let part = &all[from.min(all.len())..(from + n).min(all.len())];
        let items = history_items(c, &own, &all, part)?;
        Ok((addr.to_string(), all.len(), items))
    })
}

/// Für die Benachrichtigungen: alle Zahlungen des Kontos (ID, Höhe), und davon ausgewertet, was `new` als neu bezeichnet (höchstens `n`).
pub fn wallet_news(xpub: &str, n: usize, new: impl Fn(&str, i64) -> bool) -> Result<(Vec<(String, i64)>, Vec<HistItem>), String> {
    let acct = crate::lbrykeys::Account::from_xpub(xpub)?;
    with_hub(|c, _| {
        let (own, all) = account_txs(c, &acct)?;
        let part: Vec<(String, i64)> = all.iter().filter(|(id, h)| new(id, *h)).take(n).cloned().collect();
        let items = if part.is_empty() { Vec::new() } else { history_items(c, &own, &all, &part)? };
        Ok((all, items))
    })
}


/// Bereits geprüfte Beweise: (txid, Hash des Blocks).
static PROVEN: std::sync::Mutex<Vec<(String, [u8; 32])>> = std::sync::Mutex::new(Vec::new());

#[cfg(test)]
pub fn clear_proven_for_tests() {
    PROVEN.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Was ohne Nachfrage feststeht: Der Header des Blocks fehlt noch, oder der Beweis wurde schon einmal geprüft.
fn proof_known(store: &crate::spv_run::Store, txid: &str, height: i64) -> Option<(&'static str, usize)> {
    let h = height as usize;
    let Some(header) = store.get(h) else { return Some(("nohdr", 0)) };
    let bh = crate::spv::block_hash(&header);
    let known = PROVEN.lock().map(|v| v.iter().any(|(i, b)| i == txid && *b == bh)).unwrap_or(false);
    known.then(|| ("ok", store.len().saturating_sub(h)))
}

/// Prüft mit der Antwort auf `get_merkle`, ob die Transaktion im Block `height` unserer eigenen, geprüften Header-Kette steckt.
fn prove(store: &crate::spv_run::Store, txid: &str, height: i64, tx: &crate::tx::Tx, answer: Result<Json, String>) -> (&'static str, usize) {
    let h = height as usize;
    let raw_len = tx.serialize().len();
    match answer.and_then(|r| merkle(&r)).and_then(|(pos, branch)| crate::spv_run::check_proof(store, txid, raw_len, h, pos, &branch)) {
        Ok(crate::spv_run::Proof::Verified(n)) => {
            if let (Some(header), Ok(mut v)) = (store.get(h), PROVEN.lock()) {
                if v.len() > 2000 {
                    v.clear();
                }
                v.push((txid.to_string(), crate::spv::block_hash(&header)));
            }
            ("ok", n)
        }
        Ok(crate::spv_run::Proof::NoHeader) => ("nohdr", 0),
        Err(e) if e.contains("passt nicht") || e.contains("64 Byte") => ("fail", 0),
        Err(_) => ("none", 0),
    }
}

/// Transaktionen holen und jede gegen ihre ID prüfen.
fn fetch_txs(c: &mut Conn, ids: &[&str]) -> Result<Vec<crate::tx::Tx>, String> {
    let params: Vec<String> = ids.iter().map(|id| format!("[{}]", jstr(id))).collect();
    let mut out = Vec::with_capacity(ids.len());
    for (id, r) in ids.iter().zip(c.call_many("blockchain.transaction.get", &params)?) {
        let raw = claim::from_hex(r?.as_str().ok_or("transaction.get: result ist kein Text")?)?;
        if crate::tx::txid_of(&raw) != **id {
            return Err(format!("Transaktion {id}: Hash passt nicht zur ID"));
        }
        out.push(crate::tx::Tx::parse(&raw)?);
    }
    Ok(out)
}

/// Wertet die Zahlungen in `list` aus Sicht von `own` aus. `all` sind alle Zahlungen des Kontos: Gibt eine Zahlung Münzen aus einer aus, die
/// nicht in `list` steht, wird diese dazugeholt. Ohne sie sähe eine Ausgabe wie ein Eingang aus.
fn history_items(c: &mut Conn, own: &std::collections::HashSet<Vec<u8>>, all: &[(String, i64)], list: &[(String, i64)]) -> Result<Vec<HistItem>, String> {
    let ids: Vec<&str> = list.iter().map(|x| x.0.as_str()).collect();
    let mut known = crate::tx::Known::new();
    let mut txs: Vec<(String, i64, crate::tx::Tx)> = Vec::new();
    for ((id, h), t) in list.iter().zip(fetch_txs(c, &ids)?) {
        known.insert(crate::tx::txid_bytes(id)?, t.outputs.clone());
        txs.push((id.clone(), *h, t));
    }
    let mine: std::collections::HashSet<&str> = all.iter().map(|x| x.0.as_str()).collect();
    let mut older: Vec<String> = txs
        .iter()
        .flat_map(|x| x.2.inputs.iter())
        .filter(|i| !known.contains_key(&i.prev_txid))
        .map(|i| claim::to_hex(&i.prev_txid.iter().rev().copied().collect::<Vec<u8>>()))
        .filter(|id| mine.contains(id.as_str()))
        .collect();
    older.sort();
    older.dedup();
    for ids in older.chunks(HISTORY_PAGE) {
        let ids: Vec<&str> = ids.iter().map(|x| x.as_str()).collect();
        for (id, t) in ids.iter().zip(fetch_txs(c, &ids)?) {
            known.insert(crate::tx::txid_bytes(id)?, t.outputs);
        }
    }
    let store = crate::spv_run::store();
    // Die Zeit steht im Header des Blocks. Was in der eigenen Kette noch fehlt, sagt der Server
    let mut times: std::collections::HashMap<i64, u64> = std::collections::HashMap::new();
    let mut ask: Vec<i64> = Vec::new();
    for h in txs.iter().map(|x| x.1).filter(|h| *h > 0) {
        if let Some(x) = store.get(h as usize) {
            times.insert(h, crate::spv::time(&x) as u64);
        } else if !ask.contains(&h) {
            ask.push(h);
        }
    }
    let params: Vec<String> = ask.iter().map(|h| format!("[{h},1,0,false]")).collect();
    for (h, r) in ask.iter().zip(c.call_many("blockchain.block.headers", &params).unwrap_or_default()) {
        if let Some(t) = r.ok().and_then(|r| r.get("hex")?.as_str().and_then(header_time)) {
            times.insert(*h, t);
        }
    }
    let mut proofs: Vec<Option<(&'static str, usize)>> = txs.iter().map(|(id, h, _)| if *h > 0 { proof_known(&store, id, *h) } else { Some(("none", 0)) }).collect();
    let open: Vec<usize> = (0..txs.len()).filter(|&i| proofs[i].is_none()).collect();
    let params: Vec<String> = open.iter().map(|&i| format!("[{},{}]", jstr(&txs[i].0), txs[i].1)).collect();
    for (&i, r) in open.iter().zip(c.call_many("blockchain.transaction.get_merkle", &params).unwrap_or_default()) {
        let (id, h, t) = &txs[i];
        proofs[i] = Some(prove(&store, id, *h, t, r));
    }
    let mut items = Vec::new();
    for ((id, h, t), proof) in txs.iter().zip(proofs) {
        let s = crate::tx::summarize(t, own, &known);
        if s.kind == "Kauf" {
            if let Some(cid) = crate::tx::purchase_id(t) {
                crate::pay::note(&cid, id, (-s.net) as u64);
            }
        }
        let (proof, confirmations) = proof.unwrap_or(("none", 0));
        let (name, claim) = crate::tx::about(t);
        items.push(HistItem { txid: id.clone(), height: *h, time: times.get(h).copied(), net: s.net, fee: s.fee, tip: s.tip, kind: s.kind, name, claim, proof, confirmations });
    }
    Ok(items)
}

/// Einzelne Adresse ansehen (Guthaben und Verlauf), ohne Passwort und ohne Wallet.
pub struct AddressView {
    pub server: String,
    pub address: String,
    pub confirmed: i64,
    pub unconfirmed: i64,
    pub items: Vec<HistItem>,
}

pub fn address_view(input: &str) -> Result<AddressView, String> {
    let address = crate::tx::normalize_address(input)?;
    let script = crate::tx::script_for_address(&address)?;
    let sh = crate::lbrykeys::electrum_scripthash(&script);
    with_hub(|c, srv| {
        let b = c.call(
            "blockchain.scripthash.get_balance",
            &format!("[{}]", jstr(&sh)),
        )?;
        let num = |k: &str| b.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0) as i64;
        let entries = match c.call("blockchain.scripthash.get_history", &format!("[{}]", jstr(&sh)))? {
            Json::Arr(l) => history_ids(l).into_iter().collect(),
            _ => std::collections::BTreeMap::new(),
        };
        let own: std::collections::HashSet<Vec<u8>> = [script.clone()].into_iter().collect();
        let all = newest_first(entries);
        let items = history_items(c, &own, &all, &all[..all.len().min(HISTORY_PAGE)])?;
        Ok(AddressView {
            server: srv.to_string(),
            address: address.clone(),
            confirmed: num("confirmed"),
            unconfirmed: num("unconfirmed"),
            items,
        })
    })
}

pub fn address_json(v: &AddressView) -> String {
    let inner = history_json(&v.server, v.items.len(), &v.items);
    // history_json liefert {"ok":true,"server":..,"items":[..]}: Felder voranstellen
    format!(
        "{{\"ok\":true,\"address\":{},\"confirmed\":{},\"unconfirmed\":{},{}",
        jstr(&v.address),
        v.confirmed,
        v.unconfirmed,
        &inner[("{\"ok\":true,".len())..]
    )
}

pub fn history_json(server: &str, total: usize, items: &[HistItem]) -> String {
    let rows: Vec<String> = items
        .iter()
        .map(|i| {
            format!(
                "{{\"txid\":{},\"height\":{},\"time\":{},\"net\":{},\"fee\":{},\"tip\":{},\"kind\":{},\"name\":{},\"claim\":{},\"proof\":{},\"conf\":{}}}",
                jstr(&i.txid),
                i.height,
                i.time
                    .map(|t| t.to_string())
                    .unwrap_or_else(|| "null".into()),
                i.net,
                i.fee
                    .map(|f| f.to_string())
                    .unwrap_or_else(|| "null".into()),
                i.tip,
                jstr(i.kind),
                jstr(&i.name),
                jstr(&i.claim),
                jstr(i.proof),
                i.confirmations
            )
        })
        .collect();
    format!(
        "{{\"ok\":true,\"server\":{},\"total\":{total},\"items\":[{}]}}",
        jstr(server),
        rows.join(",")
    )
}

// ------------------------------------------------------------------ JSON für die Oberfläche
fn short(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let t: String = s.chars().take(n).collect();
        format!("{t}…")
    }
}

pub fn item_json(r: &Resolved, local: bool) -> String {
    // Einen Kanal ungekürzt: Aus diesen Angaben wird er auch bearbeitet
    let most = |n: usize| if r.info.kind == "channel" { usize::MAX } else { n };
    let tags: Vec<String> = r.info.tags.iter().take(most(8)).map(|t| jstr(t)).collect();
    format!(
        "{{\"claim_id\":{},\"name\":{},\"kind\":{},\"title\":{},\"description\":{},\"url\":{},\"short_url\":{},\
\"channel_id\":{}{},\"sd_hash\":{},\"file_name\":{},\"size\":{},\"media_type\":{},\"duration\":{},\
\"height\":{},\"videos\":{},\"controlling\":{},\"amount\":{},\"effective_amount\":{},\"thumbnail\":{},\"tags\":[{}],\"local\":{},\"release_time\":{},\"cover\":{},\"website\":{},\"email\":{},\"refs\":[{}],\"fee\":{},\"repost_of\":{},\"file_hash\":{},\"license\":{},\"sig\":{}}}",
        jstr(&r.claim_id),
        jstr(&r.name),
        jstr(&r.info.kind),
        jstr(&short(&r.info.title, most(200))),
        jstr(&short(&r.info.description, most(if r.info.media_type.starts_with("text/") { 4000 } else { 3000 }))),
        jstr(&r.meta.canonical_url),
        jstr(&r.meta.short_url),
        jstr(r.info.channel_id.as_deref().unwrap_or("")),
        // Kanalbild, wenn der Node den Kanal schon kennt (leer: Er hat keins). Dann braucht die Oberfläche nicht eigens zu fragen
        r.info.channel_id.as_deref().and_then(chan).map(|c| format!(",\"channel_thumb\":{}", jstr(&c.thumb))).unwrap_or_default(),
        jstr(&r.info.sd_hash),
        jstr(&r.info.file_name),
        r.info.size,
        jstr(&r.info.media_type),
        r.info.duration,
        r.height,
        r.meta.claims_in_channel,
        r.meta.is_controlling,
        r.amount,
        r.meta.effective_amount,
        jstr(&r.info.thumbnail_url),
        tags.join(","),
        local,
        r.info.release_time,
        jstr(&r.info.cover_url),
        jstr(&r.info.website_url),
        jstr(&r.info.email),
        r.info.collection_ids.iter().take(500).map(|i| jstr(i)).collect::<Vec<_>>().join(","),
        claim::Fee::json(r.info.fee.as_ref()),
        jstr(r.info.reposted_claim_id.as_deref().unwrap_or("")),
        jstr(&r.info.file_hash),
        jstr(&short(&r.info.license, 80)),
        // Kanal-Signatur, vom Node selbst nachgerechnet: 1 gültig, 0 ungültig, -1 nicht prüfbar
        match sig_done(r) {
            Some(true) => 1,
            Some(false) => 0,
            None => -1,
        }
    )
}

pub fn answer_json(a: &Answer, have: &dyn Fn(&str) -> bool) -> String {
    let items: Vec<String> = a
        .items
        .iter()
        .map(|r| item_json(r, r.info.sd_hash.len() == 96 && have(&r.info.sd_hash)))
        .collect();
    let notes: Vec<String> = a.notes.iter().map(|n| jstr(n)).collect();
    format!(
        "{{\"ok\":true,\"server\":{},\"total\":{},\"offset\":{},\"rejected\":{},\"notes\":[{}],\"items\":[{}]}}",
        jstr(&a.server),
        a.total,
        a.offset,
        a.rejected,
        notes.join(","),
        items.join(",")
    )
}

pub fn error_json(msg: &str) -> String {
    format!("{{\"ok\":false,\"error\":{}}}", jstr(msg))
}

#[cfg(test)]
#[path = "hub/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "hub/speed_tests.rs"]
mod speed_tests;
