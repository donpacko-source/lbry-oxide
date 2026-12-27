//! FFmpeg auf Knopfdruck einrichten. Der Node lädt feste Fassungen von PyPI (ffmpeg) und npm (ffprobe), prüft die SHA-256
//! und legt beide Programme in den Ordner `ffmpeg/`. Sie laufen als eigene Prozesse neben dem Node.
//! Geladen und entpackt wird stückweise über die Platte, damit auch kleine Geräte genug Arbeitsspeicher haben.
use crate::stats::json_str;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

pub struct Pack {
    pub url: &'static str,
    pub sha: &'static str,
    pub size: u64,
    /// Endung des Pfads im Archiv (ZIP: Anfang des Dateinamens, da die Versionsnummer folgt)
    pub inside: &'static str,
    pub out: &'static str,
}

const LINUX_X64: [Pack; 2] = [
    Pack { url: "https://files.pythonhosted.org/packages/5d/14/3b70aad546d18016d41ab45f41046ea0ab857a9b353fdf12f3f07a7a6f15/imageio_ffmpeg-0.8.2-py3-none-manylinux_2_28_x86_64.whl", sha: "4749aa8d7c46c0c194373e97d0dba0b8cee66cd1c4fcea84a91ac37d46f79dc1", size: 67_998_765, inside: "imageio_ffmpeg/binaries/ffmpeg-", out: "ffmpeg" },
    Pack { url: "https://registry.npmjs.org/@ffprobe-installer/linux-x64/-/linux-x64-5.2.0.tgz", sha: "8b6b2e34bad5ea7cfbe1914185145f514f620f24203a1a421e8d00a698bf8e61", size: 28_996_468, inside: "package/ffprobe", out: "ffprobe" },
];
const LINUX_ARM: [Pack; 2] = [
    Pack { url: "https://files.pythonhosted.org/packages/1f/bb/215ed2738b3bc7ecfd2021d6017fcecfdd596615ff2ee4316e04ddd34868/imageio_ffmpeg-0.8.2-py3-none-manylinux_2_28_aarch64.whl", sha: "adc2265a001ea60b92b11898c01e47a4d1f3ff8443d7d5992c8e907dbfe8da92", size: 60_956_994, inside: "imageio_ffmpeg/binaries/ffmpeg-", out: "ffmpeg" },
    Pack { url: "https://registry.npmjs.org/@ffprobe-installer/linux-arm64/-/linux-arm64-5.2.0.tgz", sha: "369ec8159c5a347e460fe5e2cc9a7e3ed9c53acecb8f29e2a6491e756103c060", size: 25_198_251, inside: "package/ffprobe", out: "ffprobe" },
];
const WIN_X64: [Pack; 2] = [
    Pack { url: "https://files.pythonhosted.org/packages/d9/07/73b19acba7237928a8199c5526d9370b842bf51db457c4cbe835d7d2b9cd/imageio_ffmpeg-0.8.2-py3-none-win_amd64.whl", sha: "c5d528e1daa9c17c71d7a600c31e1a0983ca739a20dd014159b2b7431b0b1ea7", size: 38_893_844, inside: "imageio_ffmpeg/binaries/ffmpeg-", out: "ffmpeg.exe" },
    Pack { url: "https://registry.npmjs.org/@ffprobe-installer/win32-x64/-/win32-x64-5.1.0.tgz", sha: "97992b5e3b651c7df625831fd369eecc5ec0e9532ac98921138b1c4fbc8de96e", size: 28_822_426, inside: "package/ffprobe.exe", out: "ffprobe.exe" },
];
const MAC_X64: [Pack; 2] = [
    Pack { url: "https://files.pythonhosted.org/packages/9a/ba/3fec33193ac1ac28eb1a096d753955fa1db6cb09affc9eb935f3f6abbb2f/imageio_ffmpeg-0.8.2-py3-none-macosx_10_13_x86_64.whl", sha: "f9cbd6416cf0238f0e94167d91b3326b22d4588eeae1fd788c2e7cac9fc0c7c5", size: 26_974_745, inside: "imageio_ffmpeg/binaries/ffmpeg-", out: "ffmpeg" },
    Pack { url: "https://registry.npmjs.org/@ffprobe-installer/darwin-x64/-/darwin-x64-5.1.0.tgz", sha: "efe50b1fc86deb59a0263013a3f2c08ad5771ad1258a436e117e44b75ec8bd47", size: 24_997_148, inside: "package/ffprobe", out: "ffprobe" },
];
const MAC_ARM: [Pack; 2] = [
    Pack { url: "https://files.pythonhosted.org/packages/dc/4d/6dd3d55215c69761ffcdd5042ac761cc8b70f2777f363e0e7850336523d0/imageio_ffmpeg-0.8.2-py3-none-macosx_12_0_arm64.whl", sha: "113f7c0b6ea4bbc67005ddb0d8b63ed27a35b01c13c79ea9c459442f627aa4f3", size: 22_625_837, inside: "imageio_ffmpeg/binaries/ffmpeg-", out: "ffmpeg" },
    Pack { url: "https://registry.npmjs.org/@ffprobe-installer/darwin-arm64/-/darwin-arm64-5.0.1.tgz", sha: "27069fc32879761968823c3ce5353d3c6573f5df7d83d40b60bc2d878e886d39", size: 8_398_999, inside: "package/ffprobe", out: "ffprobe" },
];

const NOTE: &str = "FFmpeg und ffprobe (https://ffmpeg.org), hier in einer Fassung unter der GNU GPL (Version 2 oder 3).\nDer Node hat sie auf Knopfdruck von PyPI (Paket imageio-ffmpeg) und npm (Paket @ffprobe-installer) geladen. Sie laufen als eigene Programme.\nZum Entfernen diesen Ordner löschen.\n\nFFmpeg and ffprobe (https://ffmpeg.org), in a build licensed under the GNU GPL (version 2 or 3).\nThe node downloaded them at the push of a button from PyPI (package imageio-ffmpeg) and npm (package @ffprobe-installer). They run as separate programs.\nTo remove them, delete this folder.\n";

/// Platz für Archive und Programme, großzügig gerechnet.
const NEED: u64 = 500 * 1024 * 1024;
const MAX_OUT: u64 = 400 * 1024 * 1024;

fn packs() -> Option<&'static [Pack; 2]> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some(&LINUX_X64),
        ("linux", "aarch64") => Some(&LINUX_ARM),
        ("windows", "x86_64") => Some(&WIN_X64),
        ("macos", "x86_64") => Some(&MAC_X64),
        ("macos", "aarch64") => Some(&MAC_ARM),
        _ => None,
    }
}

#[derive(Default)]
struct State {
    run: bool,
    done: u64,
    step: &'static str,
    error: String,
}
static ST: Mutex<State> = Mutex::new(State { run: false, done: 0, step: "", error: String::new() });

fn st() -> std::sync::MutexGuard<'static, State> {
    ST.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn json() -> String {
    let total: u64 = packs().map(|p| p.iter().map(|x| x.size).sum()).unwrap_or(0);
    let s = st();
    let pct = if total > 0 { (s.done as f64 / total as f64 * 100.0).min(100.0) } else { 0.0 };
    format!("{{\"can\":{},\"size\":{total},\"run\":{},\"pct\":{pct:.0},\"step\":{},\"error\":{}}}", total > 0, s.run, json_str(s.step), json_str(&s.error))
}

fn io(e: std::io::Error) -> String {
    format!("Schreiben fehlgeschlagen: {e}")
}

/// Lädt in eine Datei und prüft dabei Größe und Prüfsumme. Folgt höchstens 4 Weiterleitungen (GitHub), nur zu https.
pub fn fetch(p: &Pack, to: &Path, on: &mut dyn FnMut(u64)) -> Result<(), String> {
    fetch_url(p.url, p.size, p.sha, to, on)
}

/// Lädt genau `size` Bytes nach `to` und prüft die SHA-256 (`sha` leer = keine Angabe). Folgt Weiterleitungen nur zu https.
pub fn fetch_url(from: &str, size: u64, sha: &str, to: &Path, on: &mut dyn FnMut(u64)) -> Result<(), String> {
    let mut url = from.to_string();
    for _ in 0..5 {
        let local = url.starts_with("http://127.0.0.1:"); // nur in Tests
        let mut r = crate::http::Request::get(&url);
        r.timeout = Duration::from_secs(3600);
        r.max_body = size.max(100_000);
        r.allow_http = local;
        r.headers.push(("User-Agent", "lbry-node".into()));
        let (mut h, mut n) = (Sha256::new(), 0u64);
        let mut f = BufWriter::new(File::create(to).map_err(io)?);
        let head = crate::http::send_stream(&r, None, &mut |b: &[u8]| {
            n += b.len() as u64;
            if n > size.max(100_000) {
                return Err("Der Download ist größer als erwartet".into());
            }
            h.update(b);
            f.write_all(b).map_err(io)?;
            on(b.len() as u64);
            Ok(true)
        })?;
        f.flush().map_err(io)?;
        if matches!(head.status, 301 | 302 | 303 | 307 | 308) {
            let next = crate::http::resolve_location(&url, head.header("location").ok_or("Weiterleitung ohne Ziel")?.trim())?;
            if !next.starts_with("https://") && !local {
                return Err("Weiterleitung nicht erlaubt".into());
            }
            url = next;
            continue;
        }
        if head.status != 200 {
            return Err(format!("Server antwortet mit {}", head.status));
        }
        if n != size || (!sha.is_empty() && hex::encode(h.finalize()) != sha) {
            return Err("Prüfsumme stimmt nicht, die Datei wird nicht benutzt".into());
        }
        return Ok(());
    }
    Err("Zu viele Weiterleitungen".into())
}

fn copy_out(mut r: impl Read, to: &Path, size: u64) -> Result<(), String> {
    if size == 0 || size > MAX_OUT {
        return Err("Archiv beschädigt".into());
    }
    let mut f = BufWriter::new(File::create(to).map_err(io)?);
    let n = std::io::copy(&mut (&mut r).take(size), &mut f).map_err(|e| format!("Entpacken fehlgeschlagen: {e}"))?;
    f.flush().map_err(io)?;
    if n != size {
        return Err("Archiv beschädigt".into());
    }
    Ok(())
}

/// Holt genau eine Datei aus dem Archiv (ZIP oder tar.gz). Pfade aus dem Archiv werden nie als Ziel benutzt.
pub fn unpack(arc: &Path, inside: &str, to: &Path) -> Result<(), String> {
    let bad = |_| "Archiv beschädigt".to_string();
    let mut f = File::open(arc).map_err(io)?;
    let mut m = [0u8; 2];
    f.read_exact(&mut m).map_err(bad)?;
    if m == [0x1f, 0x8b] {
        f.seek(SeekFrom::Start(0)).map_err(bad)?;
        let mut g = flate2::read::GzDecoder::new(BufReader::new(f));
        let mut h = [0u8; 512];
        for _ in 0..1000 {
            g.read_exact(&mut h).map_err(bad)?;
            let text = |a: &[u8]| String::from_utf8_lossy(a).trim_end_matches(['\0', ' ']).to_string();
            let name = text(&h[..100]);
            if name.is_empty() {
                break;
            }
            let size = u64::from_str_radix(text(&h[124..136]).trim(), 8).map_err(|_| "Archiv beschädigt".to_string())?;
            if name == inside && matches!(h[156], b'0' | 0) {
                return copy_out(g, to, size);
            }
            let skip = size.div_ceil(512) * 512;
            if std::io::copy(&mut (&mut g).take(skip), &mut std::io::sink()).map_err(bad)? != skip {
                break;
            }
        }
        return Err("Programm nicht im Archiv gefunden".into());
    }
    // ZIP: Verzeichnis am Ende lesen
    let len = f.metadata().map_err(io)?.len();
    let tail = len.min(66_000);
    f.seek(SeekFrom::Start(len - tail)).map_err(bad)?;
    let mut t = Vec::new();
    f.read_to_end(&mut t).map_err(bad)?;
    let u = |b: &[u8], i: usize, n: usize| -> Option<u64> { b.get(i..i + n).map(|x| x.iter().rev().fold(0u64, |a, c| a << 8 | *c as u64)) };
    let miss = || "Archiv beschädigt".to_string();
    let e = (0..t.len().saturating_sub(21)).rev().find(|&i| t[i..].starts_with(b"PK\x05\x06")).ok_or_else(miss)?;
    let (csz, cof) = (u(&t, e + 12, 4).ok_or_else(miss)?, u(&t, e + 16, 4).ok_or_else(miss)?);
    if csz > 1_000_000 {
        return Err(miss());
    }
    f.seek(SeekFrom::Start(cof)).map_err(bad)?;
    let mut c = vec![0u8; csz as usize];
    f.read_exact(&mut c).map_err(bad)?;
    let mut i = 0;
    while c.get(i..i + 4) == Some(b"PK\x01\x02") {
        let g = |o: usize, n: usize| u(&c, i + o, n).ok_or_else(miss);
        let (method, comp, size, nl) = (g(10, 2)?, g(20, 4)?, g(24, 4)?, g(28, 2)? as usize);
        let (rest, lh) = ((g(30, 2)? + g(32, 2)?) as usize, g(42, 4)?);
        let name = String::from_utf8_lossy(c.get(i + 46..i + 46 + nl).ok_or_else(miss)?).to_string();
        i += 46 + nl + rest;
        if !name.starts_with(inside) {
            continue;
        }
        f.seek(SeekFrom::Start(lh)).map_err(bad)?;
        let mut l = [0u8; 30];
        f.read_exact(&mut l).map_err(bad)?;
        let off = lh + 30 + u(&l, 26, 2).ok_or_else(miss)? + u(&l, 28, 2).ok_or_else(miss)?;
        f.seek(SeekFrom::Start(off)).map_err(bad)?;
        let raw = BufReader::new(f).take(comp);
        return match method {
            0 => copy_out(raw, to, size),
            8 => copy_out(flate2::read::DeflateDecoder::new(raw), to, size),
            _ => Err(miss()),
        };
    }
    Err("Programm nicht im Archiv gefunden".into())
}

fn setup(ps: &[Pack; 2]) -> Result<(), String> {
    let dir = Path::new("ffmpeg");
    let tmp = dir.join("neu");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(io)?;
    let r = (|| {
        for p in ps {
            let (arc, new) = (tmp.join("archiv"), tmp.join(p.out));
            st().step = "lade";
            fetch(p, &arc, &mut |n| st().done += n)?;
            st().step = "entpacke";
            unpack(&arc, p.inside, &new)?;
            let _ = std::fs::remove_file(&arc);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755)).map_err(io)?;
            }
            // Erst nach einer Probe übernehmen
            let abs: PathBuf = std::env::current_dir().map_err(io)?.join(&new);
            if !crate::studio::runs(&abs) {
                return Err("Das geladene Programm startet auf diesem System nicht. Installiere FFmpeg über dein Betriebssystem.".to_string());
            }
        }
        for p in ps {
            std::fs::rename(tmp.join(p.out), dir.join(p.out)).map_err(io)?;
        }
        std::fs::write(dir.join("LIZENZ.txt"), NOTE).map_err(io)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

/// Startet die Einrichtung im Hintergrund (nur auf Knopfdruck).
pub fn start() -> Result<(), String> {
    let ps = packs().ok_or("Für dieses Gerät gibt es keine fertige Fassung. Installiere FFmpeg über dein Betriebssystem.")?;
    if crate::studio::free_space().map(|f| f < NEED).unwrap_or(false) {
        return Err("Zu wenig freier Speicherplatz (500 MB nötig)".into());
    }
    {
        let mut s = st();
        if s.run {
            return Err("Die Installation läuft schon".into());
        }
        *s = State { run: true, step: "lade", ..Default::default() };
    }
    crate::thr::spawn(move || {
        let r = setup(ps);
        let mut s = st();
        s.run = false;
        s.step = "";
        match r {
            Ok(()) => println!("studio: FFmpeg eingerichtet"),
            Err(e) => {
                println!("studio: FFmpeg einrichten: {e}");
                s.error = e;
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mit echten Archiven: FFSETUP_DIR=/ordner cargo test ffsetup -- --ignored
    #[test]
    #[ignore]
    fn echte_archive() {
        let d = PathBuf::from(std::env::var("FFSETUP_DIR").unwrap());
        for p in LINUX_X64.iter().chain(&LINUX_ARM).chain(&WIN_X64).chain(&MAC_X64).chain(&MAC_ARM) {
            let a = d.join(p.url.rsplit('/').next().unwrap());
            let b = std::fs::read(&a).unwrap();
            assert_eq!((b.len() as u64, hex::encode(Sha256::digest(&b))), (p.size, p.sha.to_string()), "{}", p.url);
            let o = d.join("probe.out");
            unpack(&a, p.inside, &o).unwrap();
            let h = std::fs::read(&o).unwrap();
            let kind = if p.url.contains("darwin") || p.url.contains("macosx") { &b"\xcf\xfa\xed\xfe"[..] } else if p.out.ends_with(".exe") { &b"MZ"[..] } else { &b"\x7fELF"[..] };
            assert!(h.len() > 18_000_000 && h.starts_with(kind), "{}", p.url);
            assert!(unpack(&a, "gibtsnicht", &o).is_err());
        }
    }

    #[test]
    fn beschaedigtes_archiv() {
        let d = std::env::temp_dir().join(format!("ffs{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for (i, b) in [&b""[..], b"PK", b"PK\x05\x06aaaaaaaaaaaaaaaaaaaaaaaaaa", b"\x1f\x8bxxxx", &[0u8; 5000]].iter().enumerate() {
            let a = d.join(i.to_string());
            std::fs::write(&a, b).unwrap();
            assert!(unpack(&a, "x", &d.join("o")).is_err());
        }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn laden_mit_weiterleitung() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for c in l.incoming().take(6) {
                let mut c = c.unwrap();
                let mut b = [0u8; 2000];
                let n = c.read(&mut b).unwrap();
                let a: &[u8] = match String::from_utf8_lossy(&b[..n]).split(' ').nth(1).unwrap() {
                    "/a" => b"HTTP/1.1 302 Found\r\nLocation: /b\r\nContent-Length: 5\r\n\r\nabcde",
                    "/b" => b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhallo",
                    _ => b"HTTP/1.1 302 Found\r\nLocation: /kreis\r\nContent-Length: 0\r\n\r\n",
                };
                let _ = c.write_all(a);
            }
        });
        let to = std::env::temp_dir().join(format!("ffw{port}"));
        let u = |p: &str| -> &'static str { Box::leak(format!("http://127.0.0.1:{port}{p}").into_boxed_str()) };
        let sha: &'static str = Box::leak(hex::encode(Sha256::digest(b"hallo")).into_boxed_str());
        assert_eq!(fetch(&Pack { url: u("/a"), sha, size: 5, inside: "", out: "" }, &to, &mut |_| {}), Ok(()));
        assert_eq!(std::fs::read(&to).unwrap(), b"hallo");
        assert!(fetch(&Pack { url: u("/b"), sha: "00", size: 5, inside: "", out: "" }, &to, &mut |_| {}).unwrap_err().contains("Prüfsumme"));
        assert!(fetch(&Pack { url: u("/kreis"), sha, size: 5, inside: "", out: "" }, &to, &mut |_| {}).is_err());
        let _ = std::fs::remove_file(to);
    }
}
