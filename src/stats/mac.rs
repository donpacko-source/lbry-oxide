//! macOS: Arbeitsspeicher, Rechenzeit, Laufwerke, Namen von Programmen. Was Linux in /proc aufschreibt, sagt macOS nur auf Systemaufrufe.
use std::ffi::{c_char, c_int, CStr};
use std::mem::{size_of, zeroed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Ein Zahlenwert aus `sysctl`.
fn sysctl<T: Copy>(name: &CStr) -> Option<T> {
    // SAFETY: Ziel und Größe gehören zusammen, macOS schreibt höchstens `n` Bytes. T sind nur einfache Zahlen und C-Strukturen.
    unsafe {
        let (mut v, mut n) = (zeroed::<T>(), size_of::<T>());
        let r = libc::sysctlbyname(name.as_ptr(), (&mut v as *mut T).cast(), &mut n, std::ptr::null_mut(), 0);
        (r == 0 && n == size_of::<T>()).then_some(v)
    }
}

/// Ein Text aus `sysctl`, zum Beispiel der Name des Prozessors.
pub fn text(name: &CStr) -> String {
    let (mut b, mut n) = ([0u8; 256], 256);
    // SAFETY: wie oben, höchstens 256 Bytes.
    let r = unsafe { libc::sysctlbyname(name.as_ptr(), b.as_mut_ptr().cast(), &mut n, std::ptr::null_mut(), 0) };
    if r != 0 {
        return String::new();
    }
    String::from_utf8_lossy(&b[..n.min(b.len())]).trim_end_matches('\0').trim().to_string()
}

fn chars(c: &[c_char]) -> String {
    let b: Vec<u8> = c.iter().take_while(|x| **x != 0).map(|x| *x as u8).collect();
    String::from_utf8_lossy(&b).to_string()
}

fn since_1970() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Dieses Programm: (Arbeitsspeicher in Byte, wie ihn die Aktivitätsanzeige nennt; Threads).
pub fn own_memory() -> (u64, u64) {
    let pid = std::process::id() as c_int;
    // SAFETY: Beide Aufrufe füllen nur die übergebene Struktur, ihre Größe ist angegeben oder durch die Art festgelegt.
    unsafe {
        let mut t = zeroed::<libc::proc_taskinfo>();
        let size = size_of::<libc::proc_taskinfo>() as c_int;
        let known = libc::proc_pidinfo(pid, libc::PROC_PIDTASKINFO, 0, (&mut t as *mut libc::proc_taskinfo).cast(), size) == size;
        let mut r = zeroed::<libc::rusage_info_v0>();
        let foot = libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V0, (&mut r as *mut libc::rusage_info_v0).cast()) == 0;
        (if foot { r.ri_phys_footprint } else { t.pti_resident_size }, if known { t.pti_threadnum as u64 } else { 0 })
    }
}

/// Speicher, den das Programm gerade nicht braucht, an das System zurückgeben (unter Linux macht das `malloc_trim`).
pub fn give_back() {
    extern "C" {
        fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
    }
    // SAFETY: Null steht für alle Bereiche, 0 für „so viel wie möglich“.
    unsafe { malloc_zone_pressure_relief(std::ptr::null_mut(), 0) };
}

/// Rechenzeit dieses Programms in 1/100 s.
pub fn own_ticks() -> u64 {
    // SAFETY: füllt nur die übergebene Struktur.
    unsafe {
        let mut u = zeroed::<libc::rusage>();
        if libc::getrusage(libc::RUSAGE_SELF, &mut u) != 0 {
            return 0;
        }
        (u.ru_utime.tv_sec + u.ru_stime.tv_sec) as u64 * 100 + (u.ru_utime.tv_usec + u.ru_stime.tv_usec) as u64 / 10_000
    }
}

/// So lange läuft dieses Programm schon, in Sekunden.
pub fn own_uptime() -> u64 {
    static START: OnceLock<u64> = OnceLock::new();
    let start = *START.get_or_init(|| {
        // SAFETY: füllt nur die übergebene Struktur, die Größe ist angegeben.
        unsafe {
            let mut b = zeroed::<libc::proc_bsdinfo>();
            let size = size_of::<libc::proc_bsdinfo>() as c_int;
            let ok = libc::proc_pidinfo(std::process::id() as c_int, libc::PROC_PIDTBSDINFO, 0, (&mut b as *mut libc::proc_bsdinfo).cast(), size) == size;
            if ok && b.pbi_start_tvsec > 0 { b.pbi_start_tvsec } else { since_1970() }
        }
    });
    since_1970().saturating_sub(start)
}

/// Arbeitsspeicher des Geräts: (gesamt, frei) in Byte. Frei heißt: unbenutzt oder ohne Umweg wieder zu haben.
pub fn memory() -> (u64, u64) {
    static HOST: OnceLock<libc::mach_port_t> = OnceLock::new();
    // Einmal fragen und merken: Jeder Aufruf erhöht sonst einen Zähler im System.
    #[allow(deprecated)]
    let host = *HOST.get_or_init(|| unsafe { libc::mach_host_self() });
    let total = sysctl::<u64>(c"hw.memsize").unwrap_or(0);
    let page = sysctl::<u64>(c"hw.pagesize").or_else(|| sysctl::<u32>(c"hw.pagesize").map(u64::from)).unwrap_or(4096);
    // SAFETY: füllt nur die übergebene Struktur, `n` nennt ihre Größe in 4-Byte-Schritten.
    let free = unsafe {
        let mut v = zeroed::<libc::vm_statistics64>();
        let mut n = libc::HOST_VM_INFO64_COUNT;
        if libc::host_statistics64(host, libc::HOST_VM_INFO64, (&mut v as *mut libc::vm_statistics64).cast(), &mut n) == 0 {
            (v.free_count as u64 + v.inactive_count as u64) * page
        } else {
            0
        }
    };
    (total, free.min(total))
}

/// Auslagerung: (gesamt, frei) in Byte.
pub fn swap() -> (u64, u64) {
    sysctl::<libc::xsw_usage>(c"vm.swapusage").map(|s| (s.xsu_total, s.xsu_avail)).unwrap_or((0, 0))
}

/// Durchschnittliche Last der letzten Minute.
pub fn load1() -> f64 {
    let mut l = [0f64; 1];
    // SAFETY: schreibt genau einen Wert.
    if unsafe { libc::getloadavg(l.as_mut_ptr(), 1) } == 1 { l[0] } else { 0.0 }
}

/// Der Mac läuft seit so vielen Sekunden.
pub fn uptime() -> u64 {
    sysctl::<libc::timeval>(c"kern.boottime").map(|t| since_1970().saturating_sub(t.tv_sec as u64)).unwrap_or(0)
}

/// Bestehende TCP-Verbindungen des ganzen Geräts, höchstens alle 10 s neu gezählt.
pub fn established() -> u64 {
    static C: Mutex<Option<(Instant, u64)>> = Mutex::new(None);
    let mut g = C.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((t, n)) = *g {
        if t.elapsed() < Duration::from_secs(10) {
            return n;
        }
    }
    let n = crate::prog::command("netstat").args(["-an", "-p", "tcp"]).output().map(|o| String::from_utf8_lossy(&o.stdout).lines().filter(|l| l.trim_end().ends_with("ESTABLISHED")).count() as u64).unwrap_or(0);
    *g = Some((Instant::now(), n));
    n
}

fn files() -> libc::rlimit {
    // SAFETY: füllt nur die übergebene Struktur.
    unsafe {
        let mut l = zeroed::<libc::rlimit>();
        libc::getrlimit(libc::RLIMIT_NOFILE, &mut l);
        l
    }
}

/// So viele Dateien darf das Programm offen haben.
pub fn open_files_limit() -> u64 {
    files().rlim_cur.min(1 << 20)
}

/// Aus dem Finder gestartete Programme dürfen nur 256 Dateien öffnen, daraus rechnet sich der Node 64 Verbindungen zu (`limits.rs`).
/// Deshalb bis `want` anheben.
pub fn raise_open_files(want: u64) {
    let mut l = files();
    let most = sysctl::<i32>(c"kern.maxfilesperproc").filter(|n| *n > 0).unwrap_or(10_240) as u64;
    let want = want.min(l.rlim_max).min(most);
    if l.rlim_cur < want {
        l.rlim_cur = want;
        // SAFETY: liest nur die übergebene Struktur.
        unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &l) };
    }
}

/// Name des Programms mit dieser Nummer, leer wenn es keines gibt.
pub fn process_name(pid: u32) -> String {
    let mut b = [0u8; 128];
    // SAFETY: schreibt höchstens 128 Bytes.
    let n = unsafe { libc::proc_name(pid as c_int, b.as_mut_ptr().cast(), b.len() as u32) };
    String::from_utf8_lossy(&b[..(n.max(0) as usize).min(b.len())]).to_string()
}

/// Eingehängte Laufwerke: (Gerät, Ort, Dateisystem, nur lesbar).
pub fn mounts() -> Vec<(String, String, String, bool)> {
    // SAFETY: Erst die Anzahl erfragen, dann höchstens so viele Einträge schreiben lassen, wie Platz ist.
    let list = unsafe {
        let n = libc::getfsstat(std::ptr::null_mut(), 0, libc::MNT_NOWAIT);
        if n <= 0 {
            return Vec::new();
        }
        let mut v: Vec<libc::statfs> = Vec::with_capacity(n as usize + 8);
        let n = libc::getfsstat(v.as_mut_ptr(), (v.capacity() * size_of::<libc::statfs>()) as c_int, libc::MNT_NOWAIT);
        v.set_len((n.max(0) as usize).min(v.capacity()));
        v
    };
    list.iter()
        .map(|f| {
            let fs = chars(&f.f_fstypename);
            // Linux nennt FAT „vfat“, die übrigen Namen sind gleich oder nur hier bekannt
            (chars(&f.f_mntfromname), chars(&f.f_mntonname), if fs == "msdos" { "vfat".into() } else { fs }, f.f_flags & libc::MNT_RDONLY as u32 != 0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn der_mac_nennt_seine_werte() {
        let (rss, threads) = own_memory();
        assert!(rss > 1 << 20 && threads >= 1, "{rss} {threads}");
        let (total, free) = memory();
        assert!(total > 1 << 30 && free > 0 && free <= total, "{total} {free}");
        let t0 = own_ticks();
        let mut x = 1u64;
        let until = Instant::now() + Duration::from_millis(300);
        while Instant::now() < until {
            x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        }
        assert!(x != 0 && own_ticks() >= t0 + 10, "Rechenzeit läuft mit");
        assert!(own_uptime() < 3600 && uptime() > 0 && load1() >= 0.0);
        assert!(text(c"kern.osproductversion").contains('.'), "{}", text(c"kern.osproductversion"));
        assert!(!text(c"machdep.cpu.brand_string").is_empty());
        assert!(!process_name(std::process::id()).is_empty());
        assert!(mounts().iter().any(|m| m.1 == "/" && !m.2.is_empty()), "{:?}", mounts());
        raise_open_files(65_536);
        assert!(open_files_limit() >= 10_240 || open_files_limit() == files().rlim_max, "{}", open_files_limit());
    }
}
