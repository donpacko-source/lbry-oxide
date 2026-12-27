//! Ressourcen des Nodes und des Servers auslesen (Linux: /proc und `df`), für den Kasten im Node-Tab.

use std::sync::Mutex;
use std::time::{Duration, Instant};

const GB: u64 = 1024 * 1024 * 1024;

/// Arbeitsspeicher aus /proc/self/status: (VmRSS, Threads) in Byte bzw. Anzahl.
pub fn parse_status(text: &str) -> (u64, u64) {
    let mut rss = 0;
    let mut threads = 0;
    for l in text.lines() {
        if let Some(v) = l.strip_prefix("VmRSS:") {
            rss = v.trim().trim_end_matches("kB").trim().parse::<u64>().unwrap_or(0) * 1024;
        } else if let Some(v) = l.strip_prefix("Threads:") {
            threads = v.trim().parse().unwrap_or(0);
        }
    }
    (rss, threads)
}

/// (MemTotal, MemAvailable) in Byte aus /proc/meminfo.
pub fn parse_meminfo(text: &str) -> (u64, u64) {
    let mut t = 0;
    let mut a = 0;
    for l in text.lines() {
        let kb = |p: &str| l.strip_prefix(p).map(|v| v.trim().trim_end_matches("kB").trim().parse::<u64>().unwrap_or(0) * 1024);
        if let Some(v) = kb("MemTotal:") {
            t = v;
        }
        if let Some(v) = kb("MemAvailable:") {
            a = v;
        }
    }
    (t, a)
}

/// (utime+stime, starttime) in Ticks aus /proc/self/stat. Der Name in Klammern kann Leerzeichen enthalten.
pub fn parse_stat(text: &str) -> Option<(u64, u64)> {
    let rest = &text[text.rfind(')')? + 1..];
    let f: Vec<&str> = rest.split_whitespace().collect();
    // nach ")" beginnt Feld 3 (state); utime = Feld 14, stime = 15, starttime = 22
    let g = |n: usize| f.get(n - 3).and_then(|x| x.parse::<u64>().ok());
    Some((g(14)? + g(15)?, g(22)?))
}

/// Anzahl bestehender TCP-Verbindungen (Zustand 01) aus /proc/net/tcp und tcp6.
pub fn count_established(text: &str) -> u64 {
    text.lines().skip(1).filter(|l| l.split_whitespace().nth(3) == Some("01")).count() as u64
}

/// Dieses Programm: (Arbeitsspeicher in Byte, Threads). Unter Windows hier ohne Angabe, dort misst `sample`.
pub fn own_memory() -> (u64, u64) {
    #[cfg(target_os = "macos")]
    return crate::mac::own_memory();
    #[cfg(not(target_os = "macos"))]
    parse_status(&std::fs::read_to_string("/proc/self/status").unwrap_or_default())
}

/// Rechenzeit dieses Programms in 1/100 s.
pub fn own_ticks() -> u64 {
    #[cfg(target_os = "macos")]
    return crate::mac::own_ticks();
    #[cfg(not(target_os = "macos"))]
    parse_stat(&std::fs::read_to_string("/proc/self/stat").unwrap_or_default()).map(|x| x.0).unwrap_or(0)
}

/// Arbeitsspeicher des Geräts: (gesamt, frei) in Byte.
pub fn memory() -> (u64, u64) {
    #[cfg(target_os = "macos")]
    return crate::mac::memory();
    #[cfg(not(target_os = "macos"))]
    parse_meminfo(&std::fs::read_to_string("/proc/meminfo").unwrap_or_default())
}

/// Bestehende TCP-Verbindungen des Geräts, höchstens alle 30 s neu gezählt: Linux geht dafür die ganze Verbindungstabelle durch,
/// auf Servern mit viel RAM ist sie groß.
pub fn established() -> u64 {
    #[cfg(target_os = "macos")]
    return crate::mac::established();
    #[cfg(not(target_os = "macos"))]
    {
        static C: Mutex<Option<(Instant, u64)>> = Mutex::new(None);
        let mut g = C.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, n)) = g.filter(|(t, _)| t.elapsed() < Duration::from_secs(30)) {
            return n;
        }
        let n = ["/proc/net/tcp", "/proc/net/tcp6"].iter().map(|p| count_established(&std::fs::read_to_string(p).unwrap_or_default())).sum();
        *g = Some((Instant::now(), n));
        n
    }
}

/// (gesamt, belegt, frei) in Byte aus der Ausgabe von `df -kP`.
/// Platte des Datenordners: (gesamt, belegt, frei) in Bytes. Unter Linux/Android per `df`.
#[cfg(not(windows))]
pub fn df_run() -> Option<(u64, u64, u64)> {
    crate::prog::command("df").args(["-kP", df_target()]).output().ok().and_then(|o| parse_df(&String::from_utf8_lossy(&o.stdout)))
}

/// Unter Windows gibt es kein `df`: PowerShell fragt die Platte des Arbeitsordners ab (ohne Konsolenfenster).
#[cfg(windows)]
pub fn df_run() -> Option<(u64, u64, u64)> {
    let o = crate::prog::command("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "$d=[System.IO.DriveInfo]::new((Get-Location).Path); \"$($d.TotalSize) $($d.AvailableFreeSpace)\"",
        ])
        .output()
        .ok()?;
    let t = String::from_utf8_lossy(&o.stdout).to_string();
    let mut it = t.split_whitespace();
    let total: u64 = it.next()?.parse().ok()?;
    let free: u64 = it.next()?.parse().ok()?;
    Some((total, total.saturating_sub(free), free))
}

pub fn parse_df(text: &str) -> Option<(u64, u64, u64)> {
    let l = text.lines().nth(1)?;
    let f: Vec<&str> = l.split_whitespace().collect();
    let k = |i: usize| f.get(i).and_then(|x| x.parse::<u64>().ok()).map(|v| v * 1024);
    Some((k(1)?, k(2)?, k(3)?))
}

/// Summe der Dateigrößen in einem Ordner.
fn dir_bytes(dir: &str) -> u64 {
    std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()).filter(|m| m.is_file()).map(|m| m.len()).sum()
}

/// Wartezeit bis zur nächsten Taktgrenze (volle Vielfache von `period_ms` seit der Epoche).
/// Liegt die Grenze weniger als 1 s entfernt (bei Takten ab 5 s), wird die übernächste genommen, damit kein Lauf doppelt kommt.
pub fn align_wait_ms(now_ms: u64, period_ms: u64) -> u64 {
    let p = period_ms.max(1);
    let mut rem = p - now_ms % p;
    if rem < 1000 && p >= 5000 {
        rem += p;
    }
    rem
}

/// Schläft bis zur nächsten Taktgrenze der Uhr. Alle Hintergrundaufgaben mit 5, 30, 60 oder 120 s Takt wachen so
/// gemeinsam auf und erledigen ihre Arbeit hintereinander, danach schläft die CPU durch (weniger Aufwachvorgänge, schont den Akku).
pub fn sleep_aligned(period_s: u64) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    std::thread::sleep(Duration::from_millis(align_wait_ms(now, period_s.max(1) * 1000)));
}

#[cfg(not(windows))]
static CPU: Mutex<Option<(Instant, u64)>> = Mutex::new(None);
static UPLOADS: Mutex<Option<(Instant, u64)>> = Mutex::new(None);

#[cfg(not(any(windows, target_os = "macos")))]
fn read(p: &str) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

/// Bytes in blobs/ und uploads/, Anzahl der Blobs. Die Blobs kennt der Node schon, dafür liest er den Ordner nicht noch einmal.
/// uploads/ zählt er höchstens alle 60 s.
fn dirs_cached() -> (u64, u64, u64) {
    let (n, b) = crate::dht::local_usage();
    let mut g = UPLOADS.lock().unwrap_or_else(|e| e.into_inner());
    let u = match *g {
        Some((t, u)) if t.elapsed() < Duration::from_secs(60) => u,
        _ => {
            let u = dir_bytes("uploads");
            *g = Some((Instant::now(), u));
            u
        }
    };
    (b, u, n as u64)
}

#[cfg(not(windows))]
fn cpu_percent(ticks: u64, start_ticks: u64, uptime: f64) -> f64 {
    let now = Instant::now();
    let mut g = CPU.lock().unwrap_or_else(|e| e.into_inner());
    let pct = match *g {
        Some((t, last)) if now.duration_since(t).as_secs_f64() >= 1.0 => {
            let dt = now.duration_since(t).as_secs_f64();
            (ticks.saturating_sub(last)) as f64 / 100.0 / dt * 100.0
        }
        Some(_) => return -1.0,
        // Android verrät die Laufzeit des Geräts nicht: Dann gibt es erst ab der zweiten Messung einen Wert
        None if uptime <= 0.0 => {
            *g = Some((now, ticks));
            return -1.0;
        }
        None => {
            let alive = (uptime - start_ticks as f64 / 100.0).max(1.0);
            ticks as f64 / 100.0 / alive * 100.0
        }
    };
    *g = Some((now, ticks));
    pct
}

/// Warnung, wenn das Speicher-Limit größer ist als der Platz, der auf der Platte dafür da wäre.
pub fn disk_warning(limit_gb: u64, blobs: u64, disk_total: u64, disk_used: u64) -> bool {
    let other = disk_used.saturating_sub(blobs);
    other + limit_gb.saturating_mul(GB) > disk_total / 100 * 95
}

/// Welche Platte zählt? Die, auf der die Blobs liegen (ein Link `blobs -> /mnt/...` wird verfolgt).
fn df_target() -> &'static str {
    if std::path::Path::new("blobs").exists() {
        "blobs"
    } else {
        "."
    }
}

/// So viel Platz bleibt auf der Platte immer frei, egal wie hoch das Limit steht:
/// mindestens 5 GB (auf dem Handy 2 GB), bei großen Platten 3 %. Schützt das System (und den Node selbst) vor einer vollen Platte.
pub fn reserve_bytes(disk_total: u64) -> u64 {
    let least = if crate::limits::phone() { 2 } else { 5 };
    (least * GB).max(disk_total / 100 * 3)
}

/// Reicht die Reserve noch, wenn `extra` Bytes dazukommen? Werte aus `df`, höchstens alle 20 s neu gemessen.
/// Klappt `df` nicht, wird nicht blockiert (das Speicher-Limit gilt trotzdem).
pub fn room_for(extra: u64) -> bool {
    short_by(extra) == 0
}

/// So viele Bytes fehlen auf der Platte, wenn `extra` dazukommen und die Reserve frei bleiben soll.
pub fn short_by(extra: u64) -> u64 {
    static C: Mutex<Option<(Instant, u64, u64)>> = Mutex::new(None);
    let mut g = C.lock().unwrap_or_else(|e| e.into_inner());
    let fresh = matches!(*g, Some((t, _, _)) if t.elapsed() < Duration::from_secs(20));
    if !fresh {
        let df = df_run();
        *g = Some((Instant::now(), df.map(|d| d.0).unwrap_or(0), df.map(|d| d.2).unwrap_or(0)));
    }
    let (_, total, avail) = (*g).unwrap_or((Instant::now(), 0, 0));
    if total == 0 {
        return 0;
    }
    (reserve_bytes(total) + extra).saturating_sub(avail)
}

/// `df` höchstens alle 10 s neu starten (die Oberfläche fragt alle 5 s, jeder Aufruf wäre ein neuer Prozess).
fn df_cached() -> Option<(u64, u64, u64)> {
    static C: Mutex<Option<(Instant, Option<(u64, u64, u64)>)>> = Mutex::new(None);
    let mut g = C.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((t, v)) = *g {
        if t.elapsed() < Duration::from_secs(10) {
            return v;
        }
    }
    let v = df_run();
    *g = Some((Instant::now(), v));
    v
}

/// Messwerte des Nodes und der Maschine.
struct Sample {
    rss: u64,
    threads: u64,
    mem_total: u64,
    mem_avail: u64,
    up_s: u64,
    cpu: f64,
    conns: u64,
    load1: String,
}

#[cfg(target_os = "macos")]
fn sample() -> Sample {
    use crate::mac;
    let ((rss, threads), (mem_total, mem_avail), up_s) = (mac::own_memory(), mac::memory(), mac::own_uptime());
    // Laufzeit statt Startzeit: Damit rechnet `cpu_percent` beim ersten Mal den Schnitt seit dem Start
    let cpu = cpu_percent(mac::own_ticks(), 0, up_s as f64);
    Sample { rss, threads, mem_total, mem_avail, up_s, cpu, conns: mac::established(), load1: format!("{:.2}", mac::load1()) }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn sample() -> Sample {
    let (rss, threads) = parse_status(&read("/proc/self/status"));
    let (mem_total, mem_avail) = parse_meminfo(&read("/proc/meminfo"));
    let uptime: f64 = read("/proc/uptime").split_whitespace().next().and_then(|x| x.parse().ok()).unwrap_or(0.0);
    let (ticks, start) = parse_stat(&read("/proc/self/stat")).unwrap_or((0, 0));
    // Auf Android ist /proc/uptime für Apps gesperrt: dann ab dem ersten Messpunkt zählen statt "0 min" zu zeigen.
    static T0: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    let t0 = *T0.get_or_init(Instant::now);
    let up_s = if uptime > 0.0 { (uptime - start as f64 / 100.0).max(0.0) as u64 } else { t0.elapsed().as_secs() };
    let cpu = cpu_percent(ticks, start, uptime);
    let conns = count_established(&read("/proc/net/tcp")) + count_established(&read("/proc/net/tcp6"));
    let load1: String = read("/proc/loadavg").split_whitespace().next().unwrap_or("0").to_string();
    Sample { rss, threads, mem_total, mem_avail, up_s, cpu, conns, load1 }
}

/// Windows: eine PowerShell-Abfrage (ohne Konsolenfenster) liefert alles auf einmal, höchstens alle 5 s.
/// Ausgabe: Arbeitssatz Byte, Threads, CPU-Zeit in 1/100 s, Laufzeit s, RAM gesamt KB, RAM frei KB, TCP-Verbindungen.
/// Alles als ganze Zahlen, damit die Spracheinstellung (Komma/Punkt) keine Rolle spielt.
#[cfg(windows)]
pub fn parse_win(t: &str) -> Option<[u64; 7]> {
    let v: Vec<u64> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    if v.len() < 7 {
        return None;
    }
    Some([v[0], v[1], v[2], v[3], v[4], v[5], v[6]])
}

#[cfg(windows)]
fn sample() -> Sample {
    static C: Mutex<Option<(Instant, Option<[u64; 7]>, Option<(Instant, u64)>, f64)>> = Mutex::new(None);
    let mut g = C.lock().unwrap_or_else(|e| e.into_inner());
    let fresh = matches!(*g, Some((t, _, _, _)) if t.elapsed() < Duration::from_secs(5));
    if !fresh {
        let cmd = format!(
            "$p=Get-Process -Id {pid}; $o=Get-CimInstance Win32_OperatingSystem; $c=@(Get-NetTCPConnection -State Established -ErrorAction SilentlyContinue).Count; \"$([int64]$p.WorkingSet64) $($p.Threads.Count) $([int64]($p.TotalProcessorTime.TotalSeconds*100)) $([int64]((Get-Date)-$p.StartTime).TotalSeconds) $([int64]$o.TotalVisibleMemorySize) $([int64]$o.FreePhysicalMemory) $c\"",
            pid = std::process::id()
        );
        let out = crate::prog::command("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &cmd]).output().ok();
        let v = out.and_then(|o| parse_win(&String::from_utf8_lossy(&o.stdout)));
        let (prev, mut cpu) = match &*g {
            Some((_, _, p, c)) => (*p, *c),
            None => (None, -1.0),
        };
        let now = Instant::now();
        if let Some(a) = v {
            match prev {
                Some((t0, cs0)) if now.duration_since(t0).as_secs_f64() >= 1.0 => {
                    cpu = a[2].saturating_sub(cs0) as f64 / 100.0 / now.duration_since(t0).as_secs_f64() * 100.0;
                }
                None => {
                    cpu = if a[3] > 0 { a[2] as f64 / 100.0 / a[3] as f64 * 100.0 } else { -1.0 };
                }
                _ => {}
            }
            *g = Some((now, v, Some((now, a[2])), cpu));
        } else {
            *g = Some((now, None, prev, cpu));
        }
    }
    let (_, v, _, cpu) = (*g).unwrap_or((Instant::now(), None, None, -1.0));
    match v {
        Some(a) => Sample { rss: a[0], threads: a[1], mem_total: a[4] * 1024, mem_avail: a[5] * 1024, up_s: a[3], cpu, conns: a[6], load1: "0".to_string() },
        None => Sample { rss: 0, threads: 0, mem_total: 0, mem_avail: 0, up_s: 0, cpu: -1.0, conns: 0, load1: "0".to_string() },
    }
}

/// Nummer des Updates und wann es gepackt wurde (Unix-Sekunden). Steht in `version.txt` und wird beim Packen gesetzt.
pub fn version() -> (&'static str, u64) {
    let mut w = include_str!("../version.txt").split_whitespace();
    (w.next().unwrap_or(""), w.next().and_then(|x| x.parse().ok()).unwrap_or(0))
}

pub fn json(limit_gb: u64, reflector_gb: u64) -> String {
    let (ver, built) = version();
    let Sample { rss, threads, mem_total, mem_avail, up_s, cpu, conns, load1 } = sample();
    let df = df_cached();
    let (d_total, d_used, d_avail) = df.unwrap_or((0, 0, 0));
    let (blobs, uploads, blob_files) = dirs_cached();
    let headers = std::fs::metadata("headers.dat").map(|m| m.len()).unwrap_or(0);
    let warn = d_total > 0 && disk_warning(limit_gb, blobs, d_total, d_used);
    format!(
        "{{\"ok\":true,\"ver\":\"{ver}\",\"built\":{built},\"rss\":{rss},\"threads\":{threads},\"uptime\":{up_s},\"cpu\":{:.1},\"mem_total\":{mem_total},\"mem_avail\":{mem_avail},\"load1\":{},\"conns\":{conns},\"disk_total\":{d_total},\"disk_used\":{d_used},\"disk_avail\":{d_avail},\"blobs\":{blobs},\"blob_files\":{blob_files},\"uploads\":{uploads},\"headers\":{headers},\"limit_gb\":{limit_gb},\"reflector_gb\":{reflector_gb},\"disk_warning\":{warn},\"reserve\":{reserve},\"thr\":{thr},\"mem\":{mem},\"ds\":{ds},\"hubs\":{hubs},\"fw\":\"{fw}\"}}",
        cpu,
        crate::stats::json_str(&load1),
        reserve = reserve_bytes(d_total),
        thr = crate::thr::top_json(),
        mem = crate::thr::mem_json(),
        ds = crate::streams::mem_json(),
        hubs = crate::hubfind::json(),
        fw = crate::firewall::word().unwrap_or("")
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_lesbar() {
        let (v, t) = super::version();
        // "m104" (Update-Paket) oder "0.7.5" (veröffentlichte Fassung)
        let zahl = |x: &str| x.parse::<u32>().is_ok();
        assert!(v.strip_prefix('m').is_some_and(zahl) || (v.split('.').count() == 3 && v.split('.').all(zahl)), "{v}");
        assert!(t > 1_700_000_000);
    }

    #[test]
    fn takt_grenzen() {
        // genau auf der Grenze: volle Periode warten
        assert_eq!(super::align_wait_ms(60_000, 30_000), 30_000);
        // mitten im Intervall: Rest bis zur Grenze
        assert_eq!(super::align_wait_ms(70_000, 30_000), 20_000);
        // knapp vor der Grenze (unter 1 s): übernächste nehmen
        assert_eq!(super::align_wait_ms(89_500, 30_000), 30_500);
        // kleine Takte: nie 0 und nie über eine Periode
        for now in [0u64, 1, 999, 1000, 4999, 5000, 123_456] {
            let w = super::align_wait_ms(now, 5000);
            assert!(w > 0 && w <= 10_000, "{now} -> {w}");
        }
    }

    use super::*;

    #[test]
    fn proc_dateien_lesen() {
        assert_eq!(parse_status("Name:\tx\nVmRSS:\t   70216 kB\nThreads:\t8\n"), (70216 * 1024, 8));
        assert_eq!(parse_meminfo("MemTotal:       8132000 kB\nMemFree: 1 kB\nMemAvailable:   7557000 kB\n"), (8132000 * 1024, 7557000 * 1024));
        // Name mit Leerzeichen und Klammer
        let st = "694407 (lbry (node) x) S 1 694407 694407 0 -1 4194560 1 0 0 0 1500 700 0 0 20 0 8 0 123456 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29";
        assert_eq!(parse_stat(st), Some((2200, 123456)));
        assert_eq!(parse_stat("kaputt"), None);
        let tcp = "  sl  local_address rem_address   st tx_queue\n   0: 0100007F:15BC 0100007F:C3A2 01 00000000:00000000 00:00000000 00000000\n   1: 00000000:115C 00000000:0000 0A 00000000:00000000 00:00000000 00000000\n";
        assert_eq!(count_established(tcp), 1);
        assert_eq!(parse_df("Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/sda1 100663296 24117248 77594624 24% /\n"), Some((100663296 * 1024, 24117248 * 1024, 77594624 * 1024)));
        assert_eq!(parse_df(""), None);
    }

    #[cfg(windows)]
    #[test]
    fn windows_ausgabe_lesen() {
        assert_eq!(parse_win("73400320 24 1520 3600 16777216 8388608 42\r\n"), Some([73400320, 24, 1520, 3600, 16777216, 8388608, 42]));
        assert_eq!(parse_win("Fehler"), None);
    }

    #[test]
    fn warnung_bei_zu_grossem_limit() {
        let g = GB;
        // wie bei dir: 96 GB Platte, 23 GB belegt, davon 10 GB Blobs
        assert!(disk_warning(90, 10 * g, 96 * g, 23 * g));
        assert!(!disk_warning(60, 10 * g, 96 * g, 23 * g));
    }

    #[test]
    fn reserve_waechst_mit_der_platte() {
        assert_eq!(reserve_bytes(96 * GB), 5 * GB); // 3 % wären 2,88 GB
        assert_eq!(reserve_bytes(1000 * GB), 30 * GB);
        assert!(room_for(0) || !room_for(0)); // läuft ohne Absturz, Ergebnis hängt von der Maschine ab
    }

    #[test]
    fn live_ausgabe_ist_gueltiges_json() {
        let j = json(10, 0);
        let v = crate::hub::parse_json(&j).unwrap();
        assert!(v.get("rss").and_then(|x| x.as_f64()).unwrap() > 0.0, "{j}");
        assert!(v.get("threads").and_then(|x| x.as_f64()).unwrap() >= 1.0);
        let j2 = json(10, 0); // zweiter Aufruf direkt danach: CPU-Wert darf fehlen (-1), JSON bleibt gültig
        assert!(crate::hub::parse_json(&j2).is_ok());
    }
}
