//! Externe Speicher: erkennen, anzeigen, als Blob-Speicher nutzen.
//!
//! Die Node legt ihre Blobs im Ordner `blobs` ab. Dieser Ordner darf ein Link auf ein anderes Laufwerk sein
//! (`blobs -> /mnt/platte/lbry-blobs`), alle anderen Teile des Programms merken davon nichts. Dieses Modul
//! 1. erkennt angeschlossene Laufwerke (Linux: `lsblk`, sonst `/proc/mounts`, macOS: `/Volumes`) und ihren freien Platz,
//! 2. bindet auf Wunsch eine nicht eingebundene Partition ein,
//! 3. wechselt den Blob-Speicher auf ein Laufwerk: kopieren, prüfen, Link umlegen, Nachzügler nachkopieren.
//! Die alte Kopie bleibt liegen, bis der Betreiber sie ausdrücklich löscht. Fehlt das Laufwerk später (abgezogen),
//! zeigt `blobs` ins Leere: Schreiben schlägt dann fehl, die Systemplatte läuft nicht voll.
//! Aufgerufen wird nur aus der lokalen Oberfläche; jeder Gerätename und jeder Einhängepunkt wird gegen die
//! eigene Erkennung geprüft, nie als Befehlstext benutzt.

use crate::hub::{parse_json, Json};
use crate::stats::json_str;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use crate::prog::command;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const BLOBS: &str = "blobs";
const INFO_FILE: &str = "storage_volume.txt";
/// Dateisysteme, die wir für Blobs benutzen (und einbinden) wollen.
const FS_OK: &[&str] = &["ext2", "ext3", "ext4", "xfs", "btrfs", "exfat", "vfat", "ntfs", "ntfs3", "f2fs", "apfs", "hfs"];
const FS_NET: &[&str] = &["nfs", "nfs4", "cifs", "smb3", "smbfs"];

#[derive(Clone, Debug, Default)]
struct Row {
    dev: String,
    name: String,
    size: u64,
    fstype: String,
    mount: String,
    total: u64,
    used: u64,
    avail: u64,
    kind: String,
    removable: bool,
    readonly: bool,
    system: bool,
    network: bool,
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn jnum(v: Option<&Json>) -> u64 {
    match v {
        Some(Json::Num(n)) if *n >= 0.0 => *n as u64,
        Some(Json::Str(s)) => s.trim().parse().unwrap_or(0),
        Some(Json::Bool(true)) => 1,
        _ => 0,
    }
}

fn jstr(v: Option<&Json>) -> String {
    match v {
        Some(Json::Str(s)) => s.trim().to_string(),
        _ => String::new(),
    }
}

// ───────────── Einhängepunkte ─────────────

fn unescape_mount(s: &str) -> String {
    s.replace("\\040", " ").replace("\\011", "\t").replace("\\134", "\\")
}

/// (Gerät, Einhängepunkt, Dateisystem, nur lesbar)
#[cfg(target_os = "macos")]
fn mounts() -> Vec<(String, String, String, bool)> {
    crate::mac::mounts()
}

/// (Gerät, Einhängepunkt, Dateisystem, nur lesbar)
#[cfg(not(target_os = "macos"))]
fn mounts() -> Vec<(String, String, String, bool)> {
    let text = fs::read_to_string("/proc/mounts").unwrap_or_default();
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() < 4 {
                return None;
            }
            Some((f[0].to_string(), unescape_mount(f[1]), f[2].to_string(), f[3].split(',').any(|o| o == "ro")))
        })
        .collect()
}

fn is_system_mount(m: &str) -> bool {
    m == "/" || m.starts_with("/boot") || m.starts_with("/snap") || m == "/home" || m == "/var" || m == "/usr" || m == "/etc"
}

/// Findet das Dateisystem unter `dir` einen Namen über ein Verzeichnis? FAT und exFAT suchen der Reihe nach, ebenso manche
/// Laufwerke über FUSE. Ohne Auskunft (Windows) gilt ja.
pub fn searches_names_fast(dir: &Path) -> bool {
    let Ok(real) = fs::canonicalize(dir) else { return true };
    let mts = mounts();
    let Some(m) = mount_of(&real, &mts) else { return true };
    let fs = mts.iter().rev().find(|x| x.1 == m).map(|x| x.2.as_str()).unwrap_or("");
    !matches!(fs, "exfat" | "vfat" | "msdos" | "fuseblk" | "fuse" | "sdcardfs")
}

/// Der Einhängepunkt, auf dem ein Pfad liegt (der längste passende).
fn mount_of(path: &Path, mts: &[(String, String, String, bool)]) -> Option<String> {
    let mut best: Option<&String> = None;
    for (_, m, _, _) in mts {
        let mp = Path::new(m);
        if path.starts_with(mp) && best.map(|b| m.len() > b.len()).unwrap_or(true) {
            best = Some(m);
        }
    }
    best.cloned()
}

/// `df -kP` für mehrere Einhängepunkte auf einmal: Einhängepunkt -> (gesamt, belegt, frei) in Bytes.
fn df_many(mounts: &[String]) -> HashMap<String, (u64, u64, u64)> {
    let mut out = HashMap::new();
    if mounts.is_empty() {
        return out;
    }
    let Ok(o) = command("df").arg("-kP").args(mounts).output() else { return out };
    for l in String::from_utf8_lossy(&o.stdout).lines().skip(1) {
        let t: Vec<&str> = l.split_whitespace().collect();
        if t.len() < 6 {
            continue;
        }
        let (Ok(a), Ok(b), Ok(c)) = (t[1].parse::<u64>(), t[2].parse::<u64>(), t[3].parse::<u64>()) else { continue };
        out.insert(t[5..].join(" "), (a * 1024, b * 1024, c * 1024));
    }
    out
}

// ───────────── Erkennung ─────────────

fn lsblk_rows(mts: &[(String, String, String, bool)]) -> Option<Vec<Row>> {
    let o = command("lsblk")
        .args(["-J", "-b", "-o", "NAME,PATH,SIZE,TYPE,FSTYPE,LABEL,MOUNTPOINT,RM,RO,ROTA,TRAN,MODEL,HOTPLUG"])
        .output()
        .ok()?;
    if !o.status.success() {
        return None;
    }
    let j = parse_json(&String::from_utf8_lossy(&o.stdout)).ok()?;
    let Some(Json::Arr(devs)) = j.get("blockdevices") else { return None };
    let mut rows = Vec::new();
    for d in devs {
        walk(d, &Row::default(), mts, &mut rows);
    }
    Some(rows)
}

/// Geht den Baum Laufwerk -> Partition durch. Eigenschaften des Laufwerks (USB, Drehplatte, Modell) erben die Partitionen.
fn walk(n: &Json, parent: &Row, mts: &[(String, String, String, bool)], rows: &mut Vec<Row>) {
    let typ = jstr(n.get("type"));
    let mut me = parent.clone();
    if typ == "disk" {
        let tran = jstr(n.get("tran"));
        let rota = jnum(n.get("rota")) == 1;
        let rm = jnum(n.get("rm")) == 1 || jnum(n.get("hotplug")) == 1 || tran == "usb";
        me.kind = if tran == "usb" {
            if rota { "USB-Festplatte".into() } else { "USB-Speicher".into() }
        } else if jstr(n.get("path")).contains("nvme") {
            "NVMe-SSD".into()
        } else if jstr(n.get("path")).contains("mmcblk") {
            "SD-Karte".into()
        } else if rota {
            "Festplatte".into()
        } else {
            "SSD".into()
        };
        me.removable = rm;
        me.name = jstr(n.get("model"));
    }
    if matches!(typ.as_str(), "loop" | "rom" | "zram") || jstr(n.get("path")).contains("/zram") {
        return;
    }
    let fstype = jstr(n.get("fstype"));
    let kids = match n.get("children") {
        Some(Json::Arr(k)) => k.as_slice(),
        _ => &[],
    };
    // Eine Zeile je Dateisystem: Partition oder Laufwerk ohne Partitionstabelle.
    if !fstype.is_empty() && (typ == "part" || typ == "disk" || typ == "crypt" || typ == "lvm") {
        let mut r = me.clone();
        r.dev = jstr(n.get("path"));
        let label = jstr(n.get("label"));
        if !label.is_empty() {
            r.name = label;
        } else if r.name.is_empty() {
            r.name = r.dev.clone();
        }
        r.size = jnum(n.get("size"));
        r.fstype = fstype;
        r.mount = jstr(n.get("mountpoint"));
        r.readonly = jnum(n.get("ro")) == 1 || mts.iter().any(|(d, m, _, ro)| *ro && *m == r.mount && *d == r.dev);
        r.system = !r.mount.is_empty() && is_system_mount(&r.mount);
        rows.push(r);
    }
    for k in kids {
        walk(k, &me, mts, rows);
    }
}

fn fallback_rows(mts: &[(String, String, String, bool)]) -> Vec<Row> {
    let mut rows = Vec::new();
    for (dev, m, fs, ro) in mts {
        let external = m.starts_with("/mnt/") || m.starts_with("/media/") || m.starts_with("/run/media/") || m.starts_with("/Volumes/") || (m.starts_with("/storage/") && m != "/storage/emulated");
        if !external || !(FS_OK.contains(&fs.as_str()) || FS_NET.contains(&fs.as_str()) || fs == "fuseblk" || fs == "sdcardfs" || fs == "fuse") {
            continue;
        }
        rows.push(Row {
            dev: dev.clone(),
            name: Path::new(m).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| m.clone()),
            fstype: fs.clone(),
            mount: m.clone(),
            kind: "Laufwerk".into(),
            readonly: *ro,
            ..Default::default()
        });
    }
    rows
}

fn detect() -> (Vec<Row>, bool) {
    let mts = mounts();
    let (mut rows, have_lsblk) = match lsblk_rows(&mts) {
        Some(r) => (r, true),
        None => (fallback_rows(&mts), false),
    };
    // Netzlaufwerke (kein Blockgerät)
    for (dev, m, fs, ro) in &mts {
        if FS_NET.contains(&fs.as_str()) && !rows.iter().any(|r| r.mount == *m) {
            rows.push(Row {
                dev: dev.clone(),
                name: dev.clone(),
                fstype: fs.clone(),
                mount: m.clone(),
                kind: "Netzwerk".into(),
                network: true,
                readonly: *ro,
                ..Default::default()
            });
        }
    }
    // Nicht auswählbar: Swap, Container, verschlüsselte Hüllen ohne Inhalt
    rows.retain(|r| !matches!(r.fstype.as_str(), "swap" | "LVM2_member" | "crypto_LUKS" | "linux_raid_member" | "squashfs" | "iso9660" | "vfat_boot"));
    let mounted: Vec<String> = rows.iter().filter(|r| !r.mount.is_empty()).map(|r| r.mount.clone()).collect();
    let df = df_many(&mounted);
    for r in rows.iter_mut() {
        if let Some((t, u, a)) = df.get(&r.mount) {
            r.total = *t;
            r.used = *u;
            r.avail = *a;
        }
        if r.size == 0 {
            r.size = r.total;
        }
    }
    (rows, have_lsblk)
}

// ───────────── Aktueller Blob-Speicher ─────────────

struct Current {
    /// Auflösung des Ordners `blobs` (leer, wenn der Link ins Leere zeigt)
    real: String,
    is_link: bool,
    missing: bool,
    link_target: String,
    mount: String,
}

fn current() -> Current {
    let meta = fs::symlink_metadata(BLOBS);
    let is_link = meta.as_ref().map(|m| m.file_type().is_symlink()).unwrap_or(false);
    let link_target = if is_link { fs::read_link(BLOBS).map(|p| p.to_string_lossy().to_string()).unwrap_or_default() } else { String::new() };
    match fs::canonicalize(BLOBS) {
        Ok(p) => {
            let mts = mounts();
            Current { real: p.to_string_lossy().to_string(), is_link, missing: false, link_target, mount: mount_of(&p, &mts).unwrap_or_default() }
        }
        Err(_) => Current { real: String::new(), is_link, missing: is_link, link_target, mount: String::new() },
    }
}

fn dir_stats(dir: &str) -> (u64, u64) {
    let (mut n, mut b) = (0u64, 0u64);
    for e in crate::shelf::entries_in(Path::new(dir)).into_iter().flatten() {
        if let Ok(m) = fs::metadata(e.path()) {
            if m.is_file() && !e.file_name().to_string_lossy().ends_with(".part") {
                n += 1;
                b += m.len();
            }
        }
    }
    (n, b)
}

fn old_copies() -> Vec<String> {
    let mut v = Vec::new();
    if let Ok(rd) = fs::read_dir(".") {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("blobs.alt-") && e.path().is_dir() {
                v.push(n);
            }
        }
    }
    v.sort();
    v
}

// ───────────── Anzeige ─────────────

static CACHE: Mutex<Option<(Instant, String)>> = Mutex::new(None);

pub fn list_json() -> String {
    {
        let g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((t, s)) = g.as_ref() {
            if t.elapsed() < Duration::from_secs(4) {
                return s.clone();
            }
        }
    }
    let (rows, have) = detect();
    let cur = current();
    let items: Vec<String> = rows
        .iter()
        .map(|r| {
            let active = !cur.missing && !cur.mount.is_empty() && cur.mount == r.mount;
            let usable = !r.mount.is_empty() && !r.readonly && !r.system && (FS_OK.contains(&r.fstype.as_str()) || r.network || r.fstype == "fuseblk");
            format!(
                "{{\"dev\":{},\"name\":{},\"size\":{},\"fstype\":{},\"mount\":{},\"total\":{},\"used\":{},\"avail\":{},\"kind\":{},\"removable\":{},\"readonly\":{},\"system\":{},\"network\":{},\"active\":{},\"usable\":{},\"mountable\":{}}}",
                json_str(&r.dev),
                json_str(&r.name),
                r.size,
                json_str(&r.fstype),
                json_str(&r.mount),
                r.total,
                r.used,
                r.avail,
                json_str(&r.kind),
                r.removable,
                r.readonly,
                r.system,
                r.network,
                active,
                usable,
                r.mount.is_empty() && FS_OK.contains(&r.fstype.as_str()) && r.dev.starts_with("/dev/")
            )
        })
        .collect();
    // Die Seite fragt alle paar Sekunden: Anzahl und Größe kennt der Node schon
    let (nfiles, nbytes) = if cur.missing { (0, 0) } else { crate::dht::local_usage() };
    let olds: Vec<String> = old_copies().iter().map(|n| json_str(n)).collect();
    let s = format!(
        "{{\"ok\":true,\"detect\":{},\"devices\":[{}],\"current\":{{\"path\":{},\"link\":{},\"link_target\":{},\"missing\":{},\"mount\":{},\"files\":{},\"bytes\":{}}},\"old_copies\":[{}],\"job\":{}}}",
        if have { "\"lsblk\"" } else { "\"proc\"" },
        items.join(","),
        json_str(&cur.real),
        cur.is_link,
        json_str(&cur.link_target),
        cur.missing,
        json_str(&cur.mount),
        nfiles,
        nbytes,
        olds.join(","),
        job_json()
    );
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), s.clone()));
    s
}

fn invalidate() {
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    crate::network::Network::used_invalidate();
}

// ───────────── Einbinden und Lösen ─────────────

fn safe_dev(d: &str) -> bool {
    d.starts_with("/dev/") && d.len() < 40 && d[5..].chars().all(|c| c.is_ascii_alphanumeric() || c == '/' || c == '-' || c == '_') && !d.contains("..")
}

/// Binde eine erkannte, nicht eingebundene Partition ein. Erst `udisksctl` (kein Root nötig), sonst `mount` als Root.
pub fn mount_dev(dev: &str) -> Result<String, String> {
    if !safe_dev(dev) {
        return Err("Ungültiger Gerätename".into());
    }
    let (rows, _) = detect();
    let row = rows.iter().find(|r| r.dev == dev && r.mount.is_empty() && FS_OK.contains(&r.fstype.as_str())).ok_or("Gerät nicht gefunden oder schon eingebunden")?;
    if let Ok(o) = command("udisksctl").args(["mount", "-b", dev]).output() {
        if o.status.success() {
            invalidate();
            return Ok(String::from_utf8_lossy(&o.stdout).trim().to_string());
        }
    }
    let uid_root = fs::read_to_string("/proc/self/status").map(|s| s.lines().any(|l| l.starts_with("Uid:") && l.split_whitespace().nth(1) == Some("0"))).unwrap_or(false);
    if !uid_root {
        return Err("Einbinden braucht Root-Rechte oder udisks. Einmal von Hand: sudo mount, oder das Laufwerk im Dateimanager öffnen.".into());
    }
    let tag: String = row.name.chars().filter(|c| c.is_ascii_alphanumeric()).take(20).collect();
    let dir = format!("/mnt/lbry-{}", if tag.is_empty() { dev.trim_start_matches("/dev/").replace('/', "-") } else { tag });
    fs::create_dir_all(&dir).map_err(|e| format!("Ordner {dir}: {e}"))?;
    let o = command("mount").arg(dev).arg(&dir).output().map_err(|e| e.to_string())?;
    invalidate();
    if o.status.success() {
        Ok(format!("eingebunden unter {dir}"))
    } else {
        Err(String::from_utf8_lossy(&o.stderr).trim().to_string())
    }
}

/// Löst ein nicht aktives Laufwerk (zum sicheren Abziehen).
pub fn unmount(mount: &str) -> Result<String, String> {
    let (rows, _) = detect();
    let r = rows.iter().find(|r| r.mount == mount).ok_or("Laufwerk nicht gefunden")?;
    if r.system {
        return Err("Systemlaufwerk".into());
    }
    let cur = current();
    if !cur.missing && cur.mount == mount {
        return Err("Hier liegen gerade die Blobs. Erst auf anderen Speicher umstellen.".into());
    }
    let o = command("udisksctl").args(["unmount", "-b", &r.dev]).output();
    if let Ok(o) = &o {
        if o.status.success() {
            invalidate();
            return Ok("gelöst, du kannst das Laufwerk abziehen".into());
        }
    }
    let o = command("umount").arg(mount).output().map_err(|e| e.to_string())?;
    invalidate();
    if o.status.success() {
        Ok("gelöst, du kannst das Laufwerk abziehen".into())
    } else {
        Err(String::from_utf8_lossy(&o.stderr).trim().to_string())
    }
}

// ───────────── Wechsel des Blob-Speichers ─────────────

#[derive(Clone, Default)]
struct Job {
    running: bool,
    phase: String,
    target: String,
    files_total: u64,
    files_done: u64,
    bytes_total: u64,
    bytes_done: u64,
    error: String,
    finished: u64,
}

static JOB: Mutex<Option<Job>> = Mutex::new(None);

fn job_set(f: impl FnOnce(&mut Job)) {
    let mut g = JOB.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(Job::default));
}

fn job_json() -> String {
    let j = JOB.lock().unwrap_or_else(|e| e.into_inner()).clone();
    match j {
        None => "null".to_string(),
        Some(j) => format!(
            "{{\"running\":{},\"phase\":{},\"target\":{},\"files_total\":{},\"files_done\":{},\"bytes_total\":{},\"bytes_done\":{},\"error\":{},\"finished\":{}}}",
            j.running,
            json_str(&j.phase),
            json_str(&j.target),
            j.files_total,
            j.files_done,
            j.bytes_total,
            j.bytes_done,
            json_str(&j.error),
            j.finished
        ),
    }
}

/// Wird der Bestand gerade auf ein anderes Laufwerk kopiert?
pub fn job_running() -> bool {
    JOB.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|j| j.running).unwrap_or(false)
}

pub fn job_status_json() -> String {
    format!("{{\"ok\":true,\"job\":{}}}", job_json())
}

fn is_blob_name(n: &str) -> bool {
    n.len() == 96 && n.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Kopiert alle Blobs, die im Ziel fehlen oder anders groß sind. Gibt (Dateien, Bytes) der kopierten zurück.
/// `split`: im Ziel in Unterordner legen; schaltet sich selbst ein, wenn dort ein Ordner nichts mehr aufnimmt.
fn copy_missing(src: &Path, dst: &Path, split: &mut bool, count: bool) -> Result<(u64, u64), String> {
    let mut files = 0u64;
    let mut bytes = 0u64;
    for e in crate::shelf::entries_in(src).map_err(|e| format!("{}: {e}", src.display()))? {
        let name = e.file_name().to_string_lossy().to_string();
        if !is_blob_name(&name) {
            continue;
        }
        let Ok(m) = fs::metadata(e.path()) else { continue };
        if !m.is_file() {
            continue;
        }
        let to = crate::shelf::path_in(&dst.to_string_lossy(), &name);
        if fs::metadata(&to).map(|t| t.len() == m.len()).unwrap_or(false) {
            if count {
                job_set(|j| {
                    j.files_done += 1;
                    j.bytes_done += m.len();
                });
            }
            continue;
        }
        *split = crate::shelf::place(dst, *split, &name, &|tmp| fs::copy(e.path(), tmp).map(|_| ())).map_err(|e| format!("Kopieren von {}…: {e}", &name[..12]))?;
        files += 1;
        bytes += m.len();
        if count {
            job_set(|j| {
                j.files_done += 1;
                j.bytes_done += m.len();
            });
        }
    }
    Ok((files, bytes))
}

#[cfg(unix)]
fn make_link(target: &Path, link: &str) -> Result<(), String> {
    std::os::unix::fs::symlink(target, link).map_err(|e| format!("Link anlegen: {e}"))
}
#[cfg(not(unix))]
fn make_link(_t: &Path, _l: &str) -> Result<(), String> {
    Err("Der Wechsel des Blob-Speichers funktioniert auf diesem System noch nicht (nur Linux, Android, macOS).".into())
}

fn run_switch(target: PathBuf, src: PathBuf, src_is_link: bool) -> Result<(), String> {
    job_set(|j| j.phase = "prüfe".into());
    fs::create_dir_all(&target).map_err(|e| format!("Zielordner: {e}"))?;
    let probe = target.join(".lbry-write-test");
    fs::write(&probe, b"x").map_err(|e| format!("Auf dem Laufwerk lässt sich nicht schreiben: {e}"))?;
    let _ = fs::remove_file(&probe);
    let (n, b) = dir_stats(&src.to_string_lossy());
    let mts = mounts();
    if let Some(m) = mount_of(&target, &mts) {
        let df = df_many(&[m]);
        if let Some((total, _, avail)) = df.values().next() {
            let reserve = crate::resources::reserve_bytes(*total);
            if avail.saturating_sub(b + b / 20) < reserve {
                return Err(format!("Zu wenig Platz auf dem Ziel: frei {} MB, gebraucht {} MB plus Reserve", avail / 1_048_576, b / 1_048_576));
            }
        }
    }
    job_set(|j| {
        j.phase = "kopiere".into();
        j.files_total = n;
        j.bytes_total = b;
        j.files_done = 0;
        j.bytes_done = 0;
    });
    // Mehr, als auf dem Ziel in einen Ordner soll: gleich in Unterordner
    let mut split = target.join("00").is_dir() || n >= crate::shelf::room(&target);
    if split {
        crate::shelf::mark(&target).map_err(|e| format!("Unterordner: {e}"))?;
    }
    copy_missing(&src, &target, &mut split, true)?;
    // Prüfen: gleiche Zahl und Größe
    let (n2, b2) = dir_stats(&target.to_string_lossy());
    let (n_now, b_now) = dir_stats(&src.to_string_lossy());
    if n2 < n_now.min(n) || b2 + 1 < b_now.min(b) {
        return Err(format!("Prüfung fehlgeschlagen: Ziel {n2} Dateien, Quelle {n_now}"));
    }
    job_set(|j| j.phase = "tausche".into());
    let _ = command("sync").output();
    // Link umlegen. Ein echter Ordner wird zur alten Kopie `blobs.alt-<Zeit>`, ein Link wird nur ersetzt.
    let alt = format!("blobs.alt-{}", now());
    if src_is_link {
        fs::remove_file(BLOBS).map_err(|e| format!("Alten Link entfernen: {e}"))?;
    } else {
        fs::rename(BLOBS, &alt).map_err(|e| format!("Ordner umbenennen: {e}"))?;
    }
    if let Err(e) = make_link(&target, BLOBS) {
        // zurückrollen, damit die Node weiter läuft
        if src_is_link {
            let _ = make_link(&src, BLOBS);
        } else {
            let _ = fs::rename(&alt, BLOBS);
        }
        return Err(e);
    }
    crate::shelf::reset();
    // Nachzügler: was während des Kopierens neu in die Quelle geschrieben wurde
    job_set(|j| j.phase = "Nachzügler".into());
    let src_final = if src_is_link { src.clone() } else { PathBuf::from(&alt) };
    let _ = copy_missing(&src_final, &target, &mut split, false);
    let info = format!("target\t{}\nprevious\t{}\nwhen\t{}\n", target.display(), src_final.display(), now());
    let _ = fs::write(INFO_FILE, info);
    crate::blobindex::reset(); // anderer Ordner: der Blob-Index wird bei Bedarf neu aufgebaut
    Ok(())
}

/// Blob-Speicher auf `<mount>/lbry-blobs` (oder einen beliebigen Ordner bei „intern“) umstellen. Läuft im Hintergrund.
pub fn switch_to_mount(mount: &str) -> Result<(), String> {
    let (rows, _) = detect();
    let r = rows.iter().find(|r| r.mount == mount && !r.mount.is_empty()).ok_or("Laufwerk nicht gefunden oder nicht eingebunden")?;
    if r.system {
        return Err("Das ist das Systemlaufwerk. Dafür gibt es „Auf internen Speicher zurück“.".into());
    }
    if r.readonly {
        return Err("Das Laufwerk ist schreibgeschützt".into());
    }
    if !(FS_OK.contains(&r.fstype.as_str()) || r.network || r.fstype == "fuseblk") {
        return Err(format!("Dateisystem {} wird nicht unterstützt", r.fstype));
    }
    start(Path::new(mount).join("lbry-blobs"))
}

/// Zurück auf einen Ordner neben dem Programm (`blobs-intern`).
pub fn switch_to_internal() -> Result<(), String> {
    let abs = std::env::current_dir().map_err(|e| e.to_string())?.join("blobs-intern");
    start(abs)
}

fn start(target: PathBuf) -> Result<(), String> {
    {
        let mut g = JOB.lock().unwrap_or_else(|e| e.into_inner());
        if g.as_ref().map(|j| j.running).unwrap_or(false) {
            return Err("Es läuft schon ein Wechsel".into());
        }
        *g = Some(Job { running: true, phase: "start".into(), target: target.to_string_lossy().to_string(), ..Default::default() });
    }
    let cur = current();
    if cur.missing {
        job_set(|j| {
            j.running = false;
            j.error = "Der aktuelle Blob-Speicher ist nicht erreichbar (Laufwerk abgezogen?). Erst wieder anschließen.".into();
        });
        return Err("Der aktuelle Blob-Speicher ist nicht erreichbar. Erst das Laufwerk wieder anschließen.".into());
    }
    let src = if cur.real.is_empty() { PathBuf::from(BLOBS) } else { PathBuf::from(&cur.real) };
    if src == target {
        job_set(|j| {
            j.running = false;
            j.error = "Die Blobs liegen schon dort.".into();
        });
        return Err("Die Blobs liegen schon dort.".into());
    }
    let is_link = cur.is_link;
    crate::thr::spawn(move || {
        let r = run_switch(target, src, is_link);
        job_set(|j| {
            j.running = false;
            j.finished = now();
            match r {
                Ok(()) => {
                    j.phase = "fertig".into();
                    j.error.clear();
                }
                Err(e) => {
                    j.phase = "Fehler".into();
                    j.error = e;
                }
            }
        });
        invalidate();
    });
    Ok(())
}

/// Löscht eine alte Kopie `blobs.alt-<Zahl>` neben dem Programm. Nur genau dieses Namensmuster, nie etwas anderes.
pub fn delete_old(name: &str) -> Result<u64, String> {
    let ok = name.strip_prefix("blobs.alt-").map(|z| !z.is_empty() && z.bytes().all(|b| b.is_ascii_digit())).unwrap_or(false);
    if !ok {
        return Err("Ungültiger Name".into());
    }
    let p = Path::new(name);
    let meta = fs::symlink_metadata(p).map_err(|_| "Nicht gefunden".to_string())?;
    if !meta.is_dir() {
        return Err("Kein Ordner".into());
    }
    let cur = current();
    if cur.real == fs::canonicalize(p).map(|c| c.to_string_lossy().to_string()).unwrap_or_default() {
        return Err("Das ist der aktive Blob-Speicher".into());
    }
    let (_, bytes) = dir_stats(name);
    fs::remove_dir_all(p).map_err(|e| e.to_string())?;
    invalidate();
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gerätenamen_streng() {
        assert!(safe_dev("/dev/sdb1"));
        assert!(safe_dev("/dev/mapper/vg-data"));
        assert!(safe_dev("/dev/nvme0n1p2"));
        assert!(!safe_dev("/dev/sdb1; rm -rf /"));
        assert!(!safe_dev("/etc/passwd"));
        assert!(!safe_dev("/dev/../etc/passwd"));
    }

    #[test]
    fn blobnamen() {
        assert!(is_blob_name(&"a".repeat(96)));
        assert!(!is_blob_name(&"A".repeat(96)));
        assert!(!is_blob_name("abc.part"));
    }

    #[test]
    fn systemlaufwerke() {
        assert!(is_system_mount("/"));
        assert!(is_system_mount("/boot/firmware"));
        assert!(!is_system_mount("/mnt/speicher"));
        assert!(!is_system_mount("/media/pi/USB"));
    }

    #[test]
    fn lsblk_baum() {
        let t = r#"{"blockdevices":[{"name":"sda","path":"/dev/sda","size":"1000204886016","type":"disk","fstype":null,"label":null,"mountpoint":null,"rm":false,"ro":false,"rota":true,"tran":"usb","model":"My Passport","hotplug":true,"children":[{"name":"sda1","path":"/dev/sda1","size":1000203804160,"type":"part","fstype":"ext4","label":"Archiv","mountpoint":"/media/pi/Archiv","rm":false,"ro":false,"rota":true,"tran":null,"model":null,"hotplug":true}]}]}"#;
        let j = parse_json(t).unwrap();
        let mut rows = Vec::new();
        if let Some(Json::Arr(d)) = j.get("blockdevices") {
            for x in d {
                walk(x, &Row::default(), &[], &mut rows);
            }
        }
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "Archiv");
        assert_eq!(rows[0].kind, "USB-Festplatte");
        assert!(rows[0].removable);
        assert_eq!(rows[0].size, 1000203804160);
        assert!(!rows[0].system);
    }
}
