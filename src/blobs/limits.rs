//! Dynamische Grenzen: der Node misst, was das Gerät gerade hat (RAM, Kerne, offene Dateien, Last)
//! und leitet daraus Verbindungslimit, Limit pro IP und Zahl der Hintergrund-Zähler ab.
//! Ein altes Handy bekommt kleine Werte, ein großer Server große. Die Werte werden alle paar
//! Sekunden neu berechnet und folgen so auch dem freien Speicher. Nur Standardbibliothek.

use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Speicherbedarf einer offenen Verbindung, großzügig gerechnet. Gemessen: rund 50 KB in Ruhe (Thread, Kern), beim Senden kaum
/// mehr, bei der ersten Abgabe eines Blobs 128 KB dazu (siehe `deliver.rs`). Früher hielt jede den Blob doppelt im Speicher.
const PER_SESSION: u64 = 256 * 1024;
/// Anteil des freien Speichers, den Verbindungen höchstens belegen dürfen.
const SESSION_SHARE: f64 = 0.30;
/// Mehr Verbindungen gibt es nur auf ausdrücklichen Wunsch (Einstellung `max_sessions`).
const AUTO_MAX: u64 = 4096;
/// So viele offene Dateien soll der Node haben dürfen.
#[cfg(any(target_os = "macos", all(any(target_os = "linux", target_os = "android"), target_pointer_width = "64")))]
const WANT_FILES: u64 = 65_536;

#[derive(Clone, Copy, Default)]
pub struct Snap {
    pub ram_total: u64,
    pub ram_avail: u64,
    pub cores: usize,
    pub fds: u64,
    pub load1: f32,
    pub known: bool,
}

static CACHE: Mutex<Option<(Instant, Snap)>> = Mutex::new(None);

fn meminfo(key: &str) -> Option<u64> {
    let t = std::fs::read_to_string("/proc/meminfo").ok()?;
    for l in t.lines() {
        if let Some(r) = l.strip_prefix(key) {
            let kb: u64 = r.trim_start_matches(':').trim().split_whitespace().next()?.parse().ok()?;
            return Some(kb * 1024);
        }
    }
    None
}

fn read_u64(p: &str) -> Option<u64> {
    std::fs::read_to_string(p).ok()?.trim().parse().ok()
}

/// Speichergrenze der Container-Gruppe (systemd, Docker), falls kleiner als der RAM des Geräts.
fn cgroup() -> Option<(u64, u64)> {
    let lim = read_u64("/sys/fs/cgroup/memory.max").or_else(|| read_u64("/sys/fs/cgroup/memory/memory.limit_in_bytes"))?;
    if lim == 0 || lim >= (1u64 << 60) {
        return None;
    }
    let cur = read_u64("/sys/fs/cgroup/memory.current").or_else(|| read_u64("/sys/fs/cgroup/memory/memory.usage_in_bytes")).unwrap_or(0);
    Some((lim, lim.saturating_sub(cur)))
}

/// Grenze für offene Dateien anheben, soweit das System es erlaubt. Dienste starten unter Linux meist mit 1024. Jede Verbindung
/// braucht eine Datei, und aus 1024 rechnete sich der Node nur 256 Verbindungen zu, egal wie groß das Gerät ist.
pub fn raise_open_files() {
    #[cfg(target_os = "macos")]
    crate::mac::raise_open_files(WANT_FILES);
    #[cfg(all(any(target_os = "linux", target_os = "android"), target_pointer_width = "64"))]
    {
        #[repr(C)]
        struct Limit {
            soft: u64,
            hard: u64,
        }
        extern "C" {
            fn getrlimit(what: i32, l: *mut Limit) -> i32;
            fn setrlimit(what: i32, l: *const Limit) -> i32;
        }
        const NOFILE: i32 = 7;
        let mut l = Limit { soft: 0, hard: 0 };
        // SAFETY: beide Aufrufe lesen oder schreiben nur die übergebene Struktur.
        unsafe {
            if getrlimit(NOFILE, &mut l) == 0 {
                let want = WANT_FILES.min(l.hard);
                if l.soft < want {
                    l.soft = want;
                    setrlimit(NOFILE, &l);
                }
            }
        }
    }
}

/// Windows begrenzt Verbindungen nicht über die Zahl offener Dateien.
#[cfg(windows)]
fn open_files_limit() -> u64 {
    65_536
}

/// Arbeitsspeicher unter Windows: (gesamt, frei).
#[cfg(windows)]
fn windows_memory() -> Option<(u64, u64)> {
    #[repr(C)]
    struct MemoryStatusEx {
        length: u32,
        load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page: u64,
        avail_page: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended: u64,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(m: *mut MemoryStatusEx) -> i32;
    }
    let mut m = MemoryStatusEx {
        length: std::mem::size_of::<MemoryStatusEx>() as u32,
        load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page: 0,
        avail_page: 0,
        total_virtual: 0,
        avail_virtual: 0,
        avail_extended: 0,
    };
    // SAFETY: `length` ist gesetzt, Windows füllt nur diese Struktur.
    let ok = unsafe { GlobalMemoryStatusEx(&mut m) } != 0;
    (ok && m.total_phys > 0).then_some((m.total_phys, m.avail_phys))
}

#[cfg(target_os = "macos")]
fn open_files_limit() -> u64 {
    crate::mac::open_files_limit()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn open_files_limit() -> u64 {
    if let Ok(t) = std::fs::read_to_string("/proc/self/limits") {
        for l in t.lines() {
            if l.starts_with("Max open files") {
                if let Some(v) = l.split_whitespace().nth(3) {
                    return v.parse().unwrap_or(1024);
                }
            }
        }
    }
    1024
}

fn measure() -> Snap {
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let fds = open_files_limit();
    let load1 = std::fs::read_to_string("/proc/loadavg").ok().and_then(|t| t.split_whitespace().next().and_then(|v| v.parse().ok())).unwrap_or(0.0);
    #[cfg(target_os = "macos")]
    if let (ram_total @ 1.., ram_avail) = crate::mac::memory() {
        return Snap { ram_total, ram_avail, cores, fds, load1: crate::mac::load1() as f32, known: true };
    }
    #[cfg(windows)]
    if let Some((ram_total, ram_avail)) = windows_memory() {
        return Snap { ram_total, ram_avail, cores, fds, load1, known: true };
    }
    match (meminfo("MemTotal"), meminfo("MemAvailable")) {
        (Some(mut total), Some(mut avail)) => {
            if let Some((lim, left)) = cgroup() {
                if lim < total {
                    total = lim;
                }
                avail = avail.min(left);
            }
            Snap { ram_total: total, ram_avail: avail, cores, fds, load1, known: true }
        }
        _ => Snap { ram_total: 0, ram_avail: 0, cores, fds, load1, known: false },
    }
}

pub fn snap() -> Snap {
    let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((t, s)) = *g {
        if t.elapsed() < Duration::from_secs(5) {
            return s;
        }
    }
    let s = measure();
    *g = Some((Instant::now(), s));
    s
}

fn sessions_from(s: &Snap) -> usize {
    if !s.known {
        return 1024;
    }
    let by_ram = (s.ram_avail as f64 * SESSION_SHARE) as u64 / PER_SESSION;
    let by_fd = s.fds / 4;
    (by_ram.min(by_fd).clamp(12, AUTO_MAX)) as usize
}

fn per_ip_from(sessions: usize) -> usize {
    (sessions / 32).clamp(4, 16)
}

fn workers_from(s: &Snap) -> usize {
    if s.known && s.ram_total < 2u64 << 30 {
        return 1;
    }
    (s.cores / 2).clamp(1, 8)
}

/// Höchstzahl gleichzeitig offener eingehender Verbindungen.
pub fn max_sessions() -> usize {
    if let Some(n) = sessions_override() {
        return n;
    }
    sessions_from(&snap())
}

/// Von Hand gesetztes Limit (Einstellung `max_sessions`, 0 = automatisch). Wird höchstens alle 5 Sekunden neu gelesen.
fn sessions_override() -> Option<usize> {
    static C: Mutex<Option<(Instant, usize)>> = Mutex::new(None);
    let mut g = C.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((t, v)) = *g {
        if t.elapsed() < Duration::from_secs(5) {
            return if v > 0 { Some(v) } else { None };
        }
    }
    let v = crate::settings::get_u64("max_sessions").unwrap_or(0).min(100_000) as usize;
    *g = Some((Instant::now(), v));
    if v > 0 { Some(v) } else { None }
}

/// Höchstzahl Verbindungen je Gegenstelle.
pub fn max_per_ip() -> usize {
    per_ip_from(max_sessions())
}

/// Anzahl gleichzeitiger Hintergrund-Zähler für Kanalgrößen.
pub fn workers() -> usize {
    workers_from(&snap())
}

/// Wahr, wenn das Gerät unter Druck steht: Hintergrundarbeit soll dann pausieren.
pub fn pressure() -> bool {
    let s = snap();
    if !s.known {
        return false;
    }
    s.ram_avail < 150 * 1024 * 1024 || s.ram_avail * 100 < s.ram_total * 8 || s.load1 > (s.cores as f32) * 1.5
}

pub fn json() -> String {
    let s = snap();
    let n = max_sessions();
    format!(
        "{{\"ok\":true,\"known\":{},\"ram_total\":{},\"ram_avail\":{},\"cores\":{},\"load1\":{:.2},\"auto_sessions\":{},\"set_sessions\":{},\"open_sessions\":{},\"max_sessions\":{},\"max_per_ip\":{},\"workers\":{},\"pressure\":{}}}",
        s.known, s.ram_total, s.ram_avail, s.cores, s.load1, sessions_from(&s), sessions_override().unwrap_or(0), crate::network::active_sessions(), n, per_ip_from(n), workers_from(&s), pressure()
    )
}

fn first_line(path: &str, keys: &[&str]) -> Option<String> {
    let t = std::fs::read_to_string(path).ok()?;
    for k in keys {
        for l in t.lines() {
            if l.starts_with(k) {
                if let Some((_, v)) = l.split_once(':') {
                    let v = v.trim();
                    if !v.is_empty() {
                        return Some(v.to_string());
                    }
                }
            }
        }
    }
    None
}

fn os_name() -> String {
    #[cfg(target_os = "macos")]
    return format!("macOS {}", crate::mac::text(c"kern.osproductversion"));
    #[cfg(not(target_os = "macos"))]
    {
    if let Ok(t) = std::fs::read_to_string("/etc/os-release") {
        for l in t.lines() {
            if let Some(v) = l.strip_prefix("PRETTY_NAME=") {
                return v.trim_matches('"').to_string();
            }
        }
    }
    std::env::consts::OS.to_string()
    }
}

fn proc_status(key: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|t| t.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok())))
        .unwrap_or(0)
}

// ---- Speicher-Pflege (nur Linux mit glibc) ----
#[cfg(all(target_os = "linux", target_env = "gnu"))]
extern "C" {
    fn mallopt(param: i32, value: i32) -> i32;
    fn malloc_trim(pad: usize) -> i32;
}

/// Ganz am Programmanfang aufrufen, bevor Threads starten: höchstens 2 Speicherbereiche
/// (Arenen) statt einer je Thread. Spart bei vielen kurzlebigen Threads deutlich RAM.
pub fn memory_setup() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    unsafe {
        mallopt(-8, 2); // M_ARENA_MAX
        // Feste Werte statt der mitwachsenden von glibc (bis 32 MB): Große Stöße gehen sofort ans System zurück.
        // 4 MB, damit die 2-MB-Blobs weiter ohne neue Systemaufrufe laufen (mit 128 KB kostete das Ausliefern 25 % mehr CPU).
        mallopt(-3, 4 << 20); // M_MMAP_THRESHOLD
        mallopt(-1, 8 << 20); // M_TRIM_THRESHOLD
    }
}

/// Freien Speicher ans System zurückgeben. `malloc_trim` lässt dabei das freie Ende des zweiten Speicherbereichs liegen, bis zu 8 MB
/// (M_TRIM_THRESHOLD): Das gibt glibc nur beim Freigeben ab. Deshalb die Schwelle kurz senken und in jedem Bereich etwas freigeben, neue
/// Threads bekommen die Bereiche reihum.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn give_back() {
    unsafe {
        malloc_trim(0);
        mallopt(-1, 256 << 10);
    }
    for _ in 0..4 {
        let t = std::thread::Builder::new().name("trim".into()).stack_size(128 << 10).spawn(|| drop(std::hint::black_box(Vec::<u8>::with_capacity(200 << 10))));
        let _ = t.map(|t| t.join());
    }
    unsafe {
        mallopt(-1, 8 << 20);
    }
}

/// Zwischenspeicher leeren, deren Inhalt abgelaufen ist. Von selbst geschähe das erst, wenn wieder jemand danach fragt.
fn tidy() {
    crate::streams::tidy();
    crate::dht::tidy();
    crate::bridge_iroh::tidy();
    crate::hub::tidy();
    crate::hublists::tidy();
    crate::feed_cards::tidy();
    crate::meta_store::tidy();
    crate::ui::tidy();
}

/// Alle 2 Minuten aufräumen und freien Speicher an das System zurückgeben, alle 10 Minuten eine Zeile in rss.log schreiben
/// (Zeit, RAM gesamt, davon eigener Speicher, Threads). So lässt sich Wachstum später ablesen.
pub fn start_housekeeping() {
    let _ = std::thread::Builder::new().name("housekeeping".into()).spawn(|| { let mut round = 0u32; loop {
        std::thread::sleep(Duration::from_secs(std::env::var("LBRY_HK_SECS").ok().and_then(|v| v.parse().ok()).filter(|n: &u64| *n >= 1).unwrap_or(120)));
        tidy();
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        give_back();
        #[cfg(target_os = "macos")]
        crate::mac::give_back();
        round += 1;
        if round % 5 != 0 {
            continue;
        }
        let (rss, threads) = crate::resources::own_memory();
        if rss == 0 {
            continue;
        }
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let line = format!("{} rss_kb={} anon_kb={} threads={}\n", t, rss / 1024, proc_status("RssAnon:"), threads);
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("rss.log") {
            let _ = f.write_all(line.as_bytes());
        }
    } });
}

/// Freier Platz am Datenordner: (gesamt, frei) in Bytes.
fn disk() -> (u64, u64) {
    match crate::resources::df_run() {
        Some((total, _used, free)) => (total, free),
        None => (0, 0),
    }
}

/// Rohdaten für die Systemanalyse in der Oberfläche; die Bewertung macht die Oberfläche.
pub fn is_android() -> bool {
    std::path::Path::new("/system/build.prop").exists() || std::env::var("ANDROID_ROOT").is_ok() || std::env::var("TERMUX_VERSION").is_ok()
}

/// Handy (Android, auch Termux): trägt sich nie selbst ins DHT ein und nimmt keine Verbindungen von außen an. Abgeben geht dort nur über
/// eine Brücke. `LBRY_DHT_ANNOUNCE=1` hebt das auf, zum Beispiel für ein altes Handy, das zuhause als Server läuft.
pub fn phone() -> bool {
    static P: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *P.get_or_init(|| is_android() && std::env::var("LBRY_DHT_ANNOUNCE").as_deref() != Ok("1"))
}

/// Was das Gerät über sich sagt, für die Systemanalyse.
struct Machine {
    cpu: String,
    model: String,
    kernel: String,
    uptime: u64,
    swap: (u64, u64),
    /// Ordner mit den offenen Dateien dieses Programms
    fd_dir: &'static str,
}

#[cfg(target_os = "macos")]
fn machine() -> Machine {
    use crate::mac::{swap, text, uptime};
    Machine { cpu: text(c"machdep.cpu.brand_string"), model: text(c"hw.model"), kernel: text(c"kern.osrelease"), uptime: uptime(), swap: swap(), fd_dir: "/dev/fd" }
}

#[cfg(not(target_os = "macos"))]
fn machine() -> Machine {
    let read = |p: &str| std::fs::read_to_string(p).unwrap_or_default();
    Machine {
        cpu: first_line("/proc/cpuinfo", &["model name", "Hardware", "Processor", "cpu model"]).unwrap_or_default(),
        model: read("/sys/firmware/devicetree/base/model").trim_matches('\0').trim().to_string(),
        kernel: read("/proc/sys/kernel/osrelease"),
        uptime: read("/proc/uptime").split_whitespace().next().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0) as u64,
        swap: (meminfo("SwapTotal").unwrap_or(0), meminfo("SwapFree").unwrap_or(0)),
        fd_dir: "/proc/self/fd",
    }
}

pub fn sysinfo_json() -> String {
    let s = snap();
    let (dt, df) = disk();
    let android = is_android();
    let Machine { cpu, model, kernel, uptime, swap: (swap_t, swap_f), fd_dir } = machine();
    let open_fds = std::fs::read_dir(fd_dir).map(|d| d.count()).unwrap_or(0);
    let (rss, threads) = crate::resources::own_memory();
    let q = crate::stats::json_str;
    format!(
        "{{\"ok\":true,\"known\":{},\"os\":{},\"kernel\":{},\"arch\":{},\"cpu\":{},\"model\":{},\"android\":{},\"cores\":{},\"load1\":{:.2},\"uptime\":{},\"ram_total\":{},\"ram_avail\":{},\"swap_total\":{},\"swap_free\":{},\"disk_total\":{},\"disk_free\":{},\"fds_limit\":{},\"fds_open\":{},\"rss\":{},\"threads\":{},\"max_sessions\":{},\"max_per_ip\":{},\"workers\":{},\"pressure\":{}}}",
        s.known, q(&os_name()), q(kernel.trim()), q(std::env::consts::ARCH), q(&cpu), q(&model), android, s.cores, s.load1, uptime, s.ram_total, s.ram_avail, swap_t, swap_f, dt, df, s.fds, open_fds,
        rss, threads, max_sessions(), max_per_ip(), workers_from(&s), pressure()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mk(total_gb: f64, avail_gb: f64, cores: usize) -> Snap {
        Snap { ram_total: (total_gb * 1073741824.0) as u64, ram_avail: (avail_gb * 1073741824.0) as u64, cores, fds: 65536, load1: 0.1, known: true }
    }
    #[test]
    fn scaling() {
        let phone = mk(4.0, 1.2, 8);
        let vps = mk(16.0, 10.0, 4);
        let farm = mk(256.0, 200.0, 64);
        assert!(sessions_from(&phone) < sessions_from(&vps));
        assert_eq!((sessions_from(&vps), sessions_from(&farm)), (4096, 4096));
        // ein VPS, auf dem die Blockchain-Kopie den meisten Speicher belegt
        assert_eq!(sessions_from(&mk(16.0, 2.5, 6)), 3072);
        // ohne angehobene Dateigrenze bleibt es klein, und das Gerät ist dann nicht der Grund
        assert_eq!(sessions_from(&Snap { fds: 1024, ..vps }), 256);
        assert_eq!((sessions_from(&mk(0.2, 0.02, 1)), sessions_from(&mk(0.2, 0.005, 1))), (24, 12));
        assert_eq!(workers_from(&mk(1.0, 0.5, 8)), 1);
        assert_eq!(workers_from(&farm), 8);
        assert!(per_ip_from(12) >= 4 && per_ip_from(2048) == 16);
    }
    #[test]
    fn sysinfo() {
        let j = sysinfo_json();
        println!("{}", j);
        assert!(j.contains("\"ok\":true"));
    }
    #[test]
    fn live() {
        let s = measure();
        println!("{}", json());
        assert!(s.cores >= 1);
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        assert!(s.known && s.ram_total > 256 << 20 && s.ram_avail <= s.ram_total);
        assert!(crate::hub::parse_json(&json()).is_ok() && crate::hub::parse_json(&sysinfo_json()).is_ok());
    }
}
