//! Eigene Blockchain (lbcd) auf Knopfdruck einrichten, überwachen und wieder entfernen. Der Node lädt die offizielle Fassung
//! von GitHub (lbryio/lbcd), prüft die SHA-256 und startet sie als eigenes Programm. Wallet und Suche nutzen lbcd nicht.
//!
//! Ordner `lbcd/` im Datenordner des Nodes: Programm und `state.txt` (nur für den Besitzer lesbar). Die Chain liegt in
//! `<gewählter Ordner>/lbcd-blockchain` und trägt eine Marke; nur Ordner mit dieser Marke werden je gelöscht.
//! Läuft auf dem Gerät schon ein fremdes lbcd, wird es nur angezeigt (Blockhöhe über den normalen Handshake auf Port 9246).
use crate::ffsetup::Pack;
use crate::hub::Json;
use crate::stats::json_str;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use crate::prog::command;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const VERSION: &str = "0.22.119";
const BIN: &str = if cfg!(windows) { "lbcd.exe" } else { "lbcd" };
const HOME: &str = "lbcd";
const SUB: &str = "lbcd-blockchain";
const MARK: &str = ".lbry-node";
const P2P: u16 = 9246;
const GB: u64 = 1_000_000_000;
/// Größe der Chain, gemessen Ende November 2026: 247 GB.
const SIZE_GB: u64 = 250;
/// Empfohlener freier Platz und das Mindeste, mit dem es überhaupt fertig werden kann.
const WANT_GB: u64 = 350;
const MIN_GB: u64 = 265;
/// Unter dieser Grenze hält der Node lbcd an, damit die Platte nicht vollläuft.
const STOP_GB: u64 = 10;
/// Ein Gerät mit 16 GB meldet etwas weniger, deshalb 15. Unter 7,5 GB (Mindestangabe der Entwickler: 8) wird nicht eingerichtet.
const RAM_WANT: u64 = 15 * GB;
const RAM_MIN: u64 = 7_500_000_000;

const PACK_X64: Pack = Pack { url: "https://github.com/lbryio/lbcd/releases/download/v0.22.119/lbcd_0.22.119_linux_amd64.tar.gz", sha: "58a6e6d98f57c623985be6a99ea8bbfa1413a8233386b7edb429865015d7873b", size: 10_711_333, inside: "lbcd", out: "lbcd" };
const PACK_ARM: Pack = Pack { url: "https://github.com/lbryio/lbcd/releases/download/v0.22.119/lbcd_0.22.119_linux_arm64.tar.gz", sha: "66e72b8203f9b54900ccfcb567436219fa8e0bf3850710e0d6767f265dadee14", size: 9_953_414, inside: "lbcd", out: "lbcd" };
const PACK_WIN: Pack = Pack { url: "https://github.com/lbryio/lbcd/releases/download/v0.22.119/lbcd_0.22.119_windows_amd64.tar.gz", sha: "9a36ec2c6b54bc3f4966dd509c438ad7d1538b9269a8c9c0ebf6aaecc53a6911", size: 10_856_328, inside: "lbcd.exe", out: "lbcd.exe" };
const PACK_MAC_X64: Pack = Pack { url: "https://github.com/lbryio/lbcd/releases/download/v0.22.119/lbcd_0.22.119_darwin_amd64.tar.gz", sha: "4882aff9d40cab59fa1b33829e3a2ecf1c9f75c70b4312008db97d264b39141b", size: 11_036_301, inside: "lbcd", out: "lbcd" };
const PACK_MAC_ARM: Pack = Pack { url: "https://github.com/lbryio/lbcd/releases/download/v0.22.119/lbcd_0.22.119_darwin_arm64.tar.gz", sha: "ba199e32a2843fde06c385cb45591a257c78d375b399f524d6797e9e63c30c24", size: 10_668_837, inside: "lbcd", out: "lbcd" };

fn pack() -> Option<&'static Pack> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some(&PACK_X64),
        ("linux", "aarch64") => Some(&PACK_ARM),
        ("windows", "x86_64") => Some(&PACK_WIN),
        ("macos", "x86_64") => Some(&PACK_MAC_X64),
        ("macos", "aarch64") => Some(&PACK_MAC_ARM),
        _ => None,
    }
}

// ------------------------------------------------------------------ gespeicherter Zustand

#[derive(Clone, Default, Debug, PartialEq)]
struct Conf {
    on: bool,
    dir: String,
    port: u16,
    pass: String,
    pid: u32,
}

impl Conf {
    fn to_text(&self) -> String {
        format!("on={}\ndir={}\nport={}\npass={}\npid={}\n", self.on as u8, self.dir, self.port, self.pass, self.pid)
    }
    fn parse(t: &str) -> Option<Conf> {
        let g = |k: &str| t.lines().find_map(|l| l.strip_prefix(k).and_then(|x| x.strip_prefix('='))).unwrap_or("").to_string();
        let c = Conf { on: g("on") == "1", dir: g("dir"), port: g("port").parse().unwrap_or(0), pass: g("pass"), pid: g("pid").parse().unwrap_or(0) };
        (!c.dir.is_empty()).then_some(c)
    }
    fn load() -> Option<Conf> {
        Conf::parse(&std::fs::read_to_string(Path::new(HOME).join("state.txt")).ok()?)
    }
    fn save(&self) -> Result<(), String> {
        write_private(&Path::new(HOME).join("state.txt"), &self.to_text())
    }
    fn data(&self) -> PathBuf {
        Path::new(&self.dir).join(SUB)
    }
}

fn io(e: std::io::Error) -> String {
    format!("Schreiben fehlgeschlagen: {e}")
}

/// Erst in eine Nebendatei, dann umbenennen: Ein Absturz mittendrin lässt den alten Stand stehen.
fn write_private(p: &Path, t: &str) -> Result<(), String> {
    let tmp = p.with_extension("neu");
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(&tmp).and_then(|mut f| f.write_all(t.as_bytes())).map_err(io)?;
    std::fs::rename(&tmp, p).map_err(io)
}

/// Laufende Anzeige: Einrichtung, Messwerte und letzter Fehler.
#[derive(Default)]
struct Live {
    step: &'static str,
    done: u64,
    error: String,
    height: u64,
    target: u64,
    peers: u64,
    answers: bool,
    bytes: u64,
    free: u64,
    /// (Zeitpunkt, geschaffter Anteil) der letzten Stunden für die Restzeit
    seen: Vec<(Instant, f64)>,
}
static LIVE: Mutex<Option<Live>> = Mutex::new(None);
/// Änderungen (einrichten, starten, anhalten, entfernen) laufen nacheinander.
static BUSY: AtomicBool = AtomicBool::new(false);
static MONITOR: AtomicBool = AtomicBool::new(false);
/// Der von diesem Node gestartete Prozess lebt.
static CHILD: AtomicBool = AtomicBool::new(false);

fn live<R>(f: impl FnOnce(&mut Live) -> R) -> R {
    f(LIVE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Live::default))
}

struct BusyGuard;
impl BusyGuard {
    fn take() -> Result<BusyGuard, String> {
        BUSY.compare_exchange(false, true, SeqCst, SeqCst).map(|_| BusyGuard).map_err(|_| "Bitte warten, der letzte Schritt läuft noch.".to_string())
    }
}
impl Drop for BusyGuard {
    fn drop(&mut self) {
        live(|l| l.step = "");
        BUSY.store(false, SeqCst);
    }
}

// ------------------------------------------------------------------ Gerät

/// (gesamt, frei) der Platte, auf der `dir` liegt.
#[cfg(not(windows))]
fn disk(dir: &Path) -> Option<(u64, u64)> {
    let o = command("df").arg("-kP").arg(dir).output().ok()?;
    crate::resources::parse_df(&String::from_utf8_lossy(&o.stdout)).map(|(t, _, f)| (t, f))
}
#[cfg(windows)]
fn disk(dir: &Path) -> Option<(u64, u64)> {
    let t = powershell("$d=[System.IO.DriveInfo]::new($env:LBRY_P); \"$($d.TotalSize) $($d.AvailableFreeSpace)\"", dir)?;
    let mut i = t.split_whitespace().filter_map(|x| x.parse().ok());
    Some((i.next()?, i.next()?))
}
/// Der Pfad geht über eine Umgebungsvariable, nie in den Befehl.
#[cfg(windows)]
fn powershell(cmd: &str, p: &Path) -> Option<String> {
    let o = command("powershell").args(["-NoProfile", "-NonInteractive", "-Command", cmd]).env("LBRY_P", p).output().ok()?;
    Some(String::from_utf8_lossy(&o.stdout).to_string())
}

fn ram() -> u64 {
    static R: OnceLock<u64> = OnceLock::new();
    *R.get_or_init(|| {
        #[cfg(windows)]
        return powershell("(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory", Path::new(".")).and_then(|t| t.trim().parse().ok()).unwrap_or(0);
        #[cfg(not(windows))]
        crate::resources::memory().0
    })
}

fn dir_size(p: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(p) else { return 0 };
    rd.flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => dir_size(&e.path()),
            Ok(t) if t.is_file() => e.metadata().map(|m| m.len()).unwrap_or(0),
            _ => 0,
        })
        .sum()
}

/// Gewählter Ordner: voller Pfad, vorhanden, kein Zeilenumbruch. Leer = Datenordner des Nodes.
fn clean_dir(d: &str) -> Result<PathBuf, String> {
    let d = d.trim();
    let p = if d.is_empty() { std::env::current_dir().map_err(io)? } else { PathBuf::from(d) };
    if d.chars().any(char::is_control) || !p.is_absolute() {
        return Err("Bitte den vollständigen Pfad eines Ordners angeben".into());
    }
    if !p.is_dir() {
        return Err("Diesen Ordner gibt es nicht".into());
    }
    Ok(p)
}

/// Was gegen die Einrichtung spricht: `Err` = geht nicht, `Ok(true)` = geht nur mit Bestätigung.
fn verdict(ram: u64, free: u64, have: u64) -> Result<bool, String> {
    if std::env::var("LBRY_LBCD_ANYWAY").as_deref() == Ok("1") {
        return Ok(false); // nur für Tests auf kleinen Geräten
    }
    if ram > 0 && ram < RAM_MIN {
        return Err("Zu wenig Arbeitsspeicher: lbcd braucht mindestens 8 GB, besser 16 GB".into());
    }
    if free > 0 && free + have < MIN_GB * GB {
        return Err(format!("Zu wenig freier Speicherplatz: mindestens {MIN_GB} GB nötig, {} GB frei", free / GB));
    }
    Ok((ram > 0 && ram < RAM_WANT) || (free > 0 && free + have < WANT_GB * GB))
}

// ------------------------------------------------------------------ Verbindung zu lbcd

pub(crate) fn b64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            o.push(if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    o
}

fn rpc(c: &Conf, method: &str) -> Result<Json, String> {
    if c.port == 0 {
        return Err("lbcd antwortet nicht".into());
    }
    let url = format!("http://127.0.0.1:{}/", c.port);
    let mut r = crate::http::Request::get(&url);
    r.method = "POST";
    r.allow_http = true;
    r.timeout = Duration::from_secs(5);
    r.max_body = 4_000_000;
    r.headers = vec![("Authorization", format!("Basic {}", b64(format!("node:{}", c.pass).as_bytes()))), ("Content-Type", "application/json".into())];
    r.body = format!("{{\"jsonrpc\":\"1.0\",\"id\":\"n\",\"method\":\"{method}\",\"params\":[]}}").into_bytes();
    let a = crate::http::send(&r)?;
    if a.head.status != 200 {
        return Err(format!("lbcd antwortet mit {}", a.head.status));
    }
    crate::hub::parse_json(&String::from_utf8_lossy(&a.body))?.get("result").cloned().ok_or_else(|| "lbcd antwortet nicht".into())
}

fn sha2x(b: &[u8]) -> [u8; 32] {
    Sha256::digest(Sha256::digest(b)).into()
}

const MAGIC: [u8; 4] = [0xfa, 0xe4, 0xaa, 0xf1];

fn frame(cmd: &str, body: &[u8]) -> Vec<u8> {
    let mut v = MAGIC.to_vec();
    let mut c = [0u8; 12];
    c[..cmd.len()].copy_from_slice(cmd.as_bytes());
    v.extend(c);
    v.extend((body.len() as u32).to_le_bytes());
    v.extend(&sha2x(body)[..4]);
    v.extend(body);
    v
}

fn version_body(nonce: u64) -> Vec<u8> {
    let mut v = 70013i32.to_le_bytes().to_vec();
    v.extend(0u64.to_le_bytes());
    v.extend(now().to_le_bytes());
    v.extend([0u8; 52]); // zwei leere Adressen
    v.extend(nonce.to_le_bytes());
    let ua = b"/lbry-node:1/";
    v.push(ua.len() as u8);
    v.extend(ua);
    v.extend(0i32.to_le_bytes());
    v.push(0);
    v
}

/// Blockhöhe aus der `version`-Nachricht der Gegenseite.
fn height_of(body: &[u8]) -> Option<u64> {
    let n = *body.get(80)? as usize;
    if n > 252 {
        return None;
    }
    let h = i32::from_le_bytes(body.get(81 + n..85 + n)?.try_into().ok()?);
    (h >= 0).then_some(h as u64)
}

/// Höflicher Handshake mit einem lbcd auf diesem Gerät, liest nur dessen Blockhöhe.
fn peer_height(port: u16) -> Option<u64> {
    let mut s = std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(600)).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    s.set_write_timeout(Some(Duration::from_secs(3))).ok()?;
    s.write_all(&frame("version", &version_body(rand::random()))).ok()?;
    for _ in 0..4 {
        let mut h = [0u8; 24];
        s.read_exact(&mut h).ok()?;
        let n = u32::from_le_bytes(h[16..20].try_into().ok()?) as usize;
        if h[..4] != MAGIC || n > 100_000 {
            return None;
        }
        let mut b = vec![0u8; n];
        s.read_exact(&mut b).ok()?;
        if h[4..].starts_with(b"version\0") {
            return height_of(&b);
        }
    }
    None
}

/// Fremdes lbcd auf diesem Gerät (30 s gemerkt).
fn foreign() -> Option<u64> {
    static C: Mutex<Option<(Instant, Option<u64>)>> = Mutex::new(None);
    let mut g = C.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((t, v)) = *g {
        if t.elapsed() < Duration::from_secs(30) {
            return v;
        }
    }
    let v = peer_height(P2P);
    *g = Some((Instant::now(), v));
    v
}

fn port_used(p: u16) -> bool {
    std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], p).into(), Duration::from_millis(400)).is_ok()
}

fn pid_is_lbcd(pid: u32) -> bool {
    pid > 0 && crate::prog::name_of(pid) == "lbcd"
}

fn alive(c: &Conf) -> bool {
    CHILD.load(SeqCst) || pid_is_lbcd(c.pid) || rpc(c, "getblockcount").is_ok()
}

// ------------------------------------------------------------------ Fortschritt

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Ungefähre Höhe der Chain, nur solange es keine übereinstimmenden Gegenstellen gibt: Block 2.250.231 am 22.12.2026, 17:06 UTC.
/// Zwischen dem 10. und 22.12.2026 kam im Schnitt alle 159 Sekunden ein Block.
fn tip_guess(now: u64) -> u64 {
    2_250_231 + now.saturating_sub(1_797_959_166) / 159
}

/// Stand des Netzes: die höchste Höhe, die mindestens zwei Gegenstellen erreicht haben. So kann eine einzelne weder mit einer
/// erfundenen Zahl das Ziel verschieben noch das Ziel fehlen. Bis dahin (oder wenn alle weit zurückliegen) gilt die Schätzung.
fn target(mut heights: Vec<u64>, guess: u64) -> u64 {
    heights.sort_unstable_by(|a, b| b.cmp(a));
    // Die Schätzung läuft mit der Zeit davon: 10 % Spielraum über den Zuwachs, mindestens 5.000 Blöcke (gut eine Woche)
    let slack = 5_000 + guess.saturating_sub(2_250_231) / 10;
    match heights.get(1) {
        Some(h) if h + slack >= guess => *h,
        _ => guess,
    }
}

/// Geschaffte Arbeit in GB bis zu einer Höhe. Frühe Blöcke sind fast leer, deshalb zählt die Datenmenge und nicht die Blockzahl
/// (gemessen beim ersten Abgleich auf einem VPS).
fn work(h: u64) -> f64 {
    const P: [(f64, f64); 4] = [(0.0, 0.0), (864_000.0, 100.0), (1_777_000.0, 229.0), (2_237_000.0, 247.0)];
    let h = h as f64;
    for w in P.windows(2) {
        if h <= w[1].0 {
            return w[0].1 + (h - w[0].0) / (w[1].0 - w[0].0) * (w[1].1 - w[0].1);
        }
    }
    247.0 + (h - 2_237_000.0) * 18.0 / 460_000.0
}

/// Restzeit in Stunden aus dem Tempo der letzten Stunden, frühestens nach 20 Minuten.
fn eta(seen: &[(Instant, f64)]) -> Option<f64> {
    let (a, b) = (seen.first()?, seen.last()?);
    let t = b.0.duration_since(a.0).as_secs_f64();
    let d = b.1 - a.1;
    (t >= 1200.0 && d > 0.0).then(|| (1.0 - b.1).max(0.0) / d * t / 3600.0)
}

// ------------------------------------------------------------------ Ablauf

fn random_hex() -> Result<String, String> {
    Ok(hex::encode(crate::vault::random_bytes(24)?))
}

fn spawn(c: &mut Conf) -> Result<(), String> {
    let data = c.data();
    if !data.join(MARK).is_file() {
        return Err("Der Ordner mit der Blockchain ist nicht da. Ist das Laufwerk angeschlossen?".into());
    }
    let cwd = std::env::current_dir().map_err(io)?;
    c.port = std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map_err(io)?.port();
    c.pass = random_hex()?;
    let conf = Path::new(HOME).join("lbcd.conf");
    write_private(&conf, &format!("[Application Options]\nrpcuser=node\nrpcpass={}\nrpclisten=127.0.0.1:{}\nnotls=1\nupnp=0\n", c.pass, c.port))?;
    let bin = cwd.join(HOME).join(BIN);
    // Unter Linux mit niedriger Priorität, damit der Node flüssig bleibt
    let mut cmd = if cfg!(unix) {
        let mut x = command("nice");
        x.args(["-n", "10"]).arg(&bin);
        x
    } else {
        command(&bin)
    };
    let arg = |k: &str, p: PathBuf| {
        let mut o = std::ffi::OsString::from(format!("--{k}="));
        o.push(p);
        o
    };
    cmd.arg(arg("configfile", cwd.join(&conf))).arg(arg("datadir", data.join("data"))).arg(arg("logdir", data.join("logs")));
    let err = std::fs::File::create(Path::new(HOME).join("start.log")).map_err(io)?;
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::from(err));
    let mut child = cmd.spawn().map_err(|e| format!("lbcd lässt sich nicht starten: {e}"))?;
    c.pid = child.id();
    CHILD.store(true, SeqCst);
    c.save()?;
    println!("lbcd: gestartet, Ordner {}", data.display());
    crate::thr::spawn(move || {
        let r = child.wait();
        CHILD.store(false, SeqCst);
        println!("lbcd: beendet ({})", r.map(|s| s.to_string()).unwrap_or_default());
    });
    Ok(())
}

/// Sauber beenden: über die Schnittstelle, unter Linux auch während des Hochfahrens (dann antwortet sie noch nicht).
fn ask_stop(c: &Conf) {
    if rpc(c, "stop").is_err() && pid_is_lbcd(c.pid) {
        let _ = command("kill").arg(c.pid.to_string()).status();
    }
}

fn wait_stopped(c: &Conf, max: Duration) -> bool {
    let t = Instant::now();
    let mut n = 0;
    while alive(c) {
        if t.elapsed() > max {
            return false;
        }
        if n % 20 == 0 {
            ask_stop(c);
        }
        n += 1;
        std::thread::sleep(Duration::from_millis(500));
    }
    true
}

fn install() -> Result<(), String> {
    let p = pack().ok_or("Für dieses Gerät gibt es keine fertige Fassung von lbcd.")?;
    let dir = Path::new(HOME);
    if dir.join(BIN).is_file() {
        return Ok(());
    }
    let (arc, new) = (dir.join("archiv"), dir.join("neu"));
    let r = (|| {
        live(|l| (l.step, l.done) = ("lade", 0));
        crate::ffsetup::fetch(p, &arc, &mut |n| live(|l| l.done += n))?;
        live(|l| l.step = "entpacke");
        crate::ffsetup::unpack(&arc, p.inside, &new)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755)).map_err(io)?;
        }
        std::fs::rename(&new, dir.join(p.out)).map_err(io)?;
        let bin = std::env::current_dir().map_err(io)?.join(dir).join(p.out);
        let ok = command(&bin).arg("--version").stdin(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).contains(VERSION)).unwrap_or(false);
        if !ok {
            let _ = std::fs::remove_file(&bin);
            return Err("Das geladene Programm startet auf diesem Gerät nicht.".to_string());
        }
        Ok(())
    })();
    let _ = std::fs::remove_file(&arc);
    let _ = std::fs::remove_file(&new);
    r
}

fn background(g: BusyGuard, f: impl FnOnce() -> Result<(), String> + Send + 'static) {
    live(|l| l.error.clear());
    crate::thr::spawn(move || {
        let _g = g;
        if let Err(e) = f() {
            println!("lbcd: {e}");
            live(|l| l.error = e);
        }
    });
}

fn setup(dir: &str, sure: bool) -> Result<(), String> {
    crate::anon::guard("Eigene Blockchain (lbcd)")?;
    pack().ok_or("Für dieses Gerät gibt es keine fertige Fassung von lbcd.")?;
    let g = BusyGuard::take()?;
    if Conf::load().is_some() {
        return Err("lbcd ist schon eingerichtet".into());
    }
    if port_used(P2P) {
        return Err("Auf diesem Gerät läuft schon ein lbcd".into());
    }
    let dir = clean_dir(dir)?;
    let data = dir.join(SUB);
    let own = data.join(MARK).is_file();
    if !own && std::fs::read_dir(&data).map(|mut r| r.next().is_some()).unwrap_or(false) {
        return Err(format!("Im gewählten Ordner gibt es schon „{SUB}“ mit fremden Dateien"));
    }
    if verdict(ram(), disk(&dir).map(|d| d.1).unwrap_or(0), if own { dir_size(&data) } else { 0 })? && !sure {
        return Err("Bitte bestätigen: Das Gerät liegt unter der Empfehlung".into());
    }
    std::fs::create_dir_all(&data).and_then(|_| std::fs::write(data.join(MARK), "Angelegt vom LBRY Oxide. Dieser Ordner wird beim Entfernen von lbcd geloescht.\n")).map_err(io)?;
    std::fs::create_dir_all(HOME).map_err(io)?;
    live(|l| l.step = "lade");
    let mut c = Conf { on: true, dir: dir.to_string_lossy().to_string(), ..Default::default() };
    background(g, move || {
        let r = install().and_then(|_| spawn(&mut c));
        if r.is_err() && !own {
            // Nichts geladen: den eben angelegten Ordner wieder wegräumen
            let _ = std::fs::remove_file(data.join(MARK));
            let _ = std::fs::remove_dir(&data);
        }
        r?;
        start_monitor();
        Ok(())
    });
    Ok(())
}

fn resume() -> Result<(), String> {
    crate::anon::guard("Eigene Blockchain (lbcd)")?;
    let g = BusyGuard::take()?;
    let mut c = Conf::load().ok_or("lbcd ist nicht eingerichtet")?;
    c.on = true;
    if alive(&c) {
        c.save()?;
    } else {
        if port_used(P2P) {
            return Err("Auf diesem Gerät läuft schon ein lbcd".into());
        }
        spawn(&mut c)?;
    }
    live(|l| l.error.clear());
    drop(g);
    start_monitor();
    Ok(())
}

fn pause() -> Result<(), String> {
    let g = BusyGuard::take()?;
    let mut c = Conf::load().ok_or("lbcd ist nicht eingerichtet")?;
    c.on = false;
    c.save()?;
    live(|l| l.step = "beende");
    background(g, move || if wait_stopped(&c, Duration::from_secs(900)) { Ok(()) } else { Err("lbcd ließ sich nicht beenden".into()) });
    Ok(())
}

fn remove() -> Result<(), String> {
    let g = BusyGuard::take()?;
    let mut c = Conf::load().ok_or("lbcd ist nicht eingerichtet")?;
    c.on = false;
    c.save()?;
    live(|l| l.step = "beende");
    background(g, move || {
        if !wait_stopped(&c, Duration::from_secs(900)) {
            return Err("lbcd ließ sich nicht beenden, es wurde nichts gelöscht".into());
        }
        live(|l| l.step = "loesche");
        delete_data(&c.data())?;
        for f in [BIN, "lbcd.conf", "start.log", "state.txt"] {
            let _ = std::fs::remove_file(Path::new(HOME).join(f));
        }
        let _ = std::fs::remove_dir(HOME);
        live(|l| *l = Live::default());
        println!("lbcd: entfernt");
        Ok(())
    });
    Ok(())
}

/// Löscht nur einen echten Ordner (keine Verknüpfung) mit unserem Namen und unserer Marke.
fn delete_data(d: &Path) -> Result<(), String> {
    let Ok(m) = std::fs::symlink_metadata(d) else { return Err("Der Ordner mit der Blockchain ist nicht da. Ist das Laufwerk angeschlossen?".into()) };
    if !m.is_dir() || d.file_name().and_then(|x| x.to_str()) != Some(SUB) || !d.join(MARK).is_file() {
        return Err("Der Ordner stammt nicht vom Node und wurde nicht gelöscht".into());
    }
    // Zuerst die Daten, die Marke zuletzt: Nach einem Abbruch lässt sich das Löschen wiederholen.
    for s in ["data", "logs"] {
        let p = d.join(s);
        if p.exists() {
            std::fs::remove_dir_all(&p).map_err(|e| format!("Löschen fehlgeschlagen: {e}"))?;
        }
    }
    let _ = std::fs::remove_file(d.join(MARK));
    let _ = std::fs::remove_dir(d);
    Ok(())
}

/// Beim Start des Nodes: lbcd wieder starten, falls es eingeschaltet war.
pub fn autostart() {
    if !crate::anon::on() && Conf::load().map(|c| c.on).unwrap_or(false) {
        start_monitor();
    }
}

/// Die App wird geschlossen: lbcd sauber beenden, es bleibt eingeschaltet und startet beim nächsten Mal wieder mit.
pub fn on_exit() {
    if let Some(c) = Conf::load().filter(|c| c.on) {
        ask_stop(&c);
    }
}

fn start_monitor() {
    if MONITOR.swap(true, SeqCst) {
        return;
    }
    crate::thr::spawn(|| {
        let (mut round, mut fails, mut last) = (0u64, 0, None::<Instant>);
        while let Some(mut c) = Conf::load().filter(|c| c.on) {
            if !BUSY.load(SeqCst) {
                if alive(&c) {
                    if last.map(|t| t.elapsed() > Duration::from_secs(600)).unwrap_or(false) {
                        fails = 0;
                    }
                    measure(&c, round % if round < 60 { 6 } else { 60 } == 0);
                    if live(|l| l.free > 0 && l.free < STOP_GB * GB) {
                        c.on = false;
                        let _ = c.save();
                        ask_stop(&c);
                        live(|l| l.error = format!("Angehalten: Auf der Platte sind weniger als {STOP_GB} GB frei."));
                        break;
                    }
                } else if fails >= 4 {
                    c.on = false;
                    let _ = c.save();
                    let t = std::fs::read_to_string(Path::new(HOME).join("start.log")).unwrap_or_default();
                    let t = t.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").chars().take(200).collect::<String>();
                    live(|l| l.error = format!("lbcd beendet sich immer wieder. {t}"));
                    break;
                } else if !port_used(P2P) && last.map(|t| t.elapsed() > Duration::from_secs(30)).unwrap_or(true) {
                    // Belegt ist der Port, solange ein vorheriges lbcd noch herunterfährt: dann später noch einmal
                    fails += 1;
                    last = Some(Instant::now());
                    if let Err(e) = spawn(&mut c) {
                        live(|l| l.error = e);
                    }
                }
            }
            round += 1;
            std::thread::sleep(Duration::from_secs(10));
        }
        live(|l| (l.answers, l.peers) = (false, 0));
        MONITOR.store(false, SeqCst);
    });
}

/// Adressen der Nodes, mit denen die eigene Blockchain gerade verbunden ist. Leer, wenn hier keine läuft.
pub fn peer_ips() -> Vec<std::net::Ipv4Addr> {
    let Some(Ok(Json::Arr(a))) = Conf::load().map(|c| rpc(&c, "getpeerinfo")) else { return Vec::new() };
    a.iter().filter_map(|p| p.get("addr")?.as_str()?.rsplit_once(':')?.0.parse().ok()).collect()
}

fn measure(c: &Conf, disk_too: bool) {
    let h = rpc(c, "getblockcount").ok().and_then(|j| j.as_f64()).map(|h| h as u64);
    let mut best = Vec::new();
    let mut n = 0;
    if h.is_some() {
        if let Ok(Json::Arr(a)) = rpc(c, "getpeerinfo") {
            n = a.len() as u64;
            best = a.iter().map(|p| ["currentheight", "startingheight"].map(|k| p.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0) as u64).into_iter().max().unwrap_or(0)).collect();
        }
    }
    let space = disk_too.then(|| (dir_size(&c.data()), disk(&c.data()).map(|d| d.1).unwrap_or(0)));
    live(|l| {
        l.answers = h.is_some();
        l.peers = n;
        if let Some((b, f)) = space {
            (l.bytes, l.free) = (b, f);
        }
        if let Some(h) = h {
            l.height = h;
            l.target = target(best, tip_guess(now())).max(h);
            let f = work(h) / work(l.target).max(1.0);
            if l.seen.last().map(|x| x.0.elapsed() >= Duration::from_secs(60)).unwrap_or(true) {
                l.seen.push((Instant::now(), f));
                if l.seen.len() > 360 {
                    l.seen.remove(0);
                }
            }
        }
    });
}

// ------------------------------------------------------------------ Schnittstelle zur Oberfläche

pub fn json(dir: &str) -> String {
    let conf = Conf::load();
    let run = conf.as_ref().map(alive).unwrap_or(false);
    let other = if conf.is_none() { foreign() } else { None };
    let place = match &conf {
        Some(c) => Ok(PathBuf::from(&c.dir)),
        None => clean_dir(dir),
    };
    let free = place.as_ref().ok().and_then(|p| disk(p)).map(|d| d.1).unwrap_or(0);
    let have = match (&conf, &place) {
        (None, Ok(p)) if p.join(SUB).join(MARK).is_file() => dir_size(&p.join(SUB)),
        _ => 0,
    };
    let v = match &place {
        Ok(_) => verdict(ram(), free, have),
        Err(e) => Err(e.clone()),
    };
    live(|l| {
        let f = if l.target > 0 { work(l.height) / work(l.target) } else { 0.0 };
        let synced = l.answers && l.peers > 0 && l.height + 3 >= l.target;
        format!(
            "{{\"ok\":true,\"can\":{},\"version\":{},\"size\":{},\"installed\":{},\"on\":{},\"run\":{run},\"answers\":{},\"step\":{},\"pct\":{:.0},\"error\":{},\"dir\":{},\"folder\":{},\"ram\":{},\"free\":{free},\"have\":{have},\"block\":{},\"warn\":{},\"chain_gb\":{SIZE_GB},\"want_gb\":{WANT_GB},\"height\":{},\"target\":{},\"part\":{:.4},\"synced\":{synced},\"peers\":{},\"bytes\":{},\"eta_h\":{},\"other\":{}}}",
            pack().is_some(),
            json_str(VERSION),
            pack().map(|p| p.size).unwrap_or(0),
            conf.is_some(),
            conf.as_ref().map(|c| c.on).unwrap_or(false),
            l.answers && run,
            json_str(l.step),
            pack().map(|p| (l.done as f64 / p.size as f64 * 100.0).min(100.0)).unwrap_or(0.0),
            json_str(&l.error),
            json_str(&place.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default()),
            json_str(SUB),
            ram(),
            v.as_ref().err().map(|e| json_str(e)).unwrap_or("null".into()),
            v.as_ref().map(|w| *w).unwrap_or(false),
            l.height,
            l.target,
            f,
            l.peers,
            l.bytes,
            eta(&l.seen).filter(|_| !synced).map(|h| format!("{h:.1}")).unwrap_or("null".into()),
            other.map(|h| h.to_string()).unwrap_or("null".into()),
        )
    })
}

pub fn act(body: &str) -> Result<(), String> {
    let j = crate::hub::parse_json(body)?;
    let g = |k: &str| j.get(k).and_then(|x| x.as_str()).unwrap_or("");
    match g("do") {
        "setup" => setup(g("dir"), matches!(j.get("sure"), Some(Json::Bool(true)))),
        "start" => resume(),
        "pause" => pause(),
        "remove" if matches!(j.get("sure"), Some(Json::Bool(true))) => remove(),
        _ => Err("unbekannte Aktion".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zustand_hin_und_zurueck() {
        let c = Conf { on: true, dir: "/mnt/platte eins".into(), port: 4711, pass: "ab=cd".into(), pid: 9 };
        assert_eq!(Conf::parse(&c.to_text()), Some(c));
        assert_eq!(Conf::parse("on=1\n"), None);
    }

    #[test]
    fn base64_wie_im_standard() {
        for (a, b) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg==")] {
            assert_eq!(b64(a.as_bytes()), b);
        }
    }

    #[test]
    fn hoehe_aus_version() {
        let mut b = version_body(7);
        let n = b.len();
        b[n - 5..n - 1].copy_from_slice(&2_243_420i32.to_le_bytes());
        assert_eq!(height_of(&b), Some(2_243_420));
        assert_eq!(height_of(&b[..90]), None);
        assert_eq!(height_of(&[]), None);
    }

    #[test]
    fn urteil_ueber_das_geraet() {
        assert!(verdict(4 * GB, 900 * GB, 0).is_err());
        assert!(verdict(32 * GB, 200 * GB, 0).is_err());
        assert_eq!(verdict(32 * GB, 200 * GB, 180 * GB), Ok(false), "schon Geladenes zählt mit");
        assert_eq!(verdict(16_400_000_000, 900 * GB, 0), Ok(false), "ein 16-GB-Gerät");
        assert_eq!(verdict(8_200_000_000, 900 * GB, 0), Ok(true));
        assert_eq!(verdict(32 * GB, 300 * GB, 0), Ok(true));
    }

    #[test]
    fn loescht_nur_eigene_ordner() {
        let d = std::env::temp_dir().join(format!("lbcdt{}", std::process::id()));
        let own = d.join(SUB);
        std::fs::create_dir_all(own.join("data/x")).unwrap();
        std::fs::write(own.join("data/x/1"), b"1").unwrap();
        assert!(delete_data(&own).is_err(), "ohne Marke");
        assert!(own.join("data/x/1").exists());
        std::fs::write(own.join(MARK), b"").unwrap();
        std::fs::write(own.join("meins.txt"), b"").unwrap();
        delete_data(&own).unwrap();
        assert!(!own.join("data").exists() && own.join("meins.txt").exists(), "fremde Datei bleibt");
        assert!(delete_data(&d).is_err() && d.exists());
        std::fs::remove_dir_all(d).unwrap();
    }

    /// Mit echten Archiven: LBCD_DIR=/ordner cargo test lbcd -- --ignored
    #[test]
    #[ignore]
    fn echte_archive() {
        let d = PathBuf::from(std::env::var("LBCD_DIR").unwrap());
        for p in [&PACK_X64, &PACK_ARM, &PACK_WIN, &PACK_MAC_X64, &PACK_MAC_ARM] {
            let a = d.join(p.url.rsplit('/').next().unwrap());
            let b = std::fs::read(&a).unwrap();
            assert_eq!((b.len() as u64, hex::encode(Sha256::digest(&b))), (p.size, p.sha.to_string()), "{}", p.url);
            let o = d.join("probe.out");
            crate::ffsetup::unpack(&a, p.inside, &o).unwrap();
            assert!(std::fs::metadata(&o).unwrap().len() > 16_000_000);
        }
    }

    #[test]
    fn ziel_aus_gegenstellen() {
        let g = 2_260_000;
        assert_eq!(target(vec![2_259_100, 9_999_999, 2_259_101], g), 2_259_101, "eine erfundene Höhe zählt nicht");
        assert_eq!(target(vec![2_259_100], g), g, "eine einzelne reicht nicht");
        assert_eq!(target(vec![], g), g);
        assert_eq!(target(vec![1_000, 1_000], g), g, "alle noch beim Laden");
        // Nach zwei Jahren und 5 % Abweichung der Schätzung bleibt „Fertig“ erreichbar
        let later = tip_guess(1_797_959_166 + 2 * 365 * 86_400);
        let real = 2_250_231 + (later - 2_250_231) * 95 / 100;
        assert_eq!(target(vec![real, real], later), real);
        assert_eq!(tip_guess(1_797_959_166), 2_250_231);
    }

    #[test]
    fn restzeit() {
        let t = Instant::now();
        assert_eq!(eta(&[(t, 0.1)]), None);
        let e = eta(&[(t, 0.10), (t + Duration::from_secs(7200), 0.12)]).unwrap();
        assert!((e - 88.0).abs() < 0.1, "{e}");
        assert!(work(864_000) < work(1_000_000) && work(2_300_000) > 247.0);
    }
}
