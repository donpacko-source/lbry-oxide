//! Studio: Videos schneiden, teilen, verbinden und umwandeln, bevor sie veröffentlicht werden.
//! Die Arbeit macht das Programm FFmpeg (eigener Prozess, nicht eingebaut). Der Node sucht es zuerst im Ordner `ffmpeg/`,
//! dann im System. Quellen und Ergebnisse liegen in `uploads/`; das Original wird nie verändert.
//!
//! Zwei Wege:
//!  * schnell: ohne Neuberechnung. Geschnitten wird nur an Schlüsselbildern, dafür ohne Qualitätsverlust und in Sekunden.
//!  * genau: neu berechnen (bildgenau, andere Größe, Hochformat, gleiche Lautstärke). Das braucht viel Rechenzeit.
//! Es läuft höchstens ein Auftrag, mit niedriger Priorität und höchstens der Hälfte der Kerne.

use crate::hub::{parse_json, Json};
use crate::stats::json_str;
use crate::upload_run::{free_name, safe_upload_name, Dirs};
use std::io::{BufRead, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const MAX_CLIPS: usize = 50;

// ------------------------------------------------------------------ Programme
fn tool(name: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    let own = Path::new("ffmpeg").join(&exe);
    if own.is_file() {
        return std::env::current_dir().ok().map(|d| d.join(own));
    }
    // Aus dem Finder gestartet kennt ein Programm die Ordner von Homebrew nicht
    let more = if cfg!(target_os = "macos") { ["/opt/homebrew/bin", "/usr/local/bin"].as_slice() } else { &[] };
    std::env::split_paths(&std::env::var_os("PATH")?).chain(more.iter().map(PathBuf::from)).map(|d| d.join(&exe)).find(|p| p.is_file())
}

/// Startet das Programm auf diesem System?
pub(crate) fn runs(p: &Path) -> bool {
    let mut c = command(p, false);
    c.arg("-version");
    output(c, Duration::from_secs(20)).is_ok()
}

fn command(prog: &Path, low: bool) -> Command {
    #[cfg(unix)]
    if low && (Path::new("/usr/bin/nice").is_file() || Path::new("/bin/nice").is_file()) {
        let mut c = crate::prog::command("nice");
        c.args(["-n", "15"]).arg(prog);
        return c;
    }
    #[allow(unused_mut)]
    let mut c = crate::prog::command(prog);
    #[cfg(windows)]
    if low {
        use std::os::windows::process::CommandExt;
        c.creation_flags(crate::prog::NO_WINDOW | 0x0000_4000); // Priorität unter normal
    }
    let _ = low;
    c
}

/// Startet ein Programm und wartet höchstens `max`. Gibt die Standardausgabe zurück.
fn output(mut c: Command, max: Duration) -> Result<String, String> {
    let mut ch = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| format!("FFmpeg starten: {e}"))?;
    let mut out = ch.stdout.take().ok_or("keine Ausgabe")?;
    let t = std::thread::spawn(move || {
        let mut v = Vec::new();
        let _ = out.by_ref().take(16 * 1024 * 1024).read_to_end(&mut v);
        String::from_utf8_lossy(&v).to_string()
    });
    let t0 = std::time::Instant::now();
    loop {
        match ch.try_wait() {
            Ok(Some(st)) => {
                let s = t.join().unwrap_or_default();
                return if st.success() { Ok(s) } else { Err("FFmpeg kann die Datei nicht lesen".into()) };
            }
            Ok(None) if t0.elapsed() < max => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = ch.kill();
                let _ = ch.wait();
                return Err("FFmpeg antwortet nicht".into());
            }
        }
    }
}

/// Der beste H.264-Encoder, der auf diesem Rechner wirklich läuft (kurze Probe), sonst VP9.
fn encoder(ff: &Path) -> Option<String> {
    static E: Mutex<Option<(PathBuf, Option<String>)>> = Mutex::new(None);
    let mut g = E.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((p, e)) = g.as_ref() {
        if p == ff {
            return e.clone();
        }
    }
    let mut c = command(ff, false);
    c.args(["-hide_banner", "-encoders"]);
    let list = output(c, Duration::from_secs(15)).unwrap_or_default();
    let has = |n: &str| list.lines().any(|l| l.split_whitespace().nth(1) == Some(n));
    let found = ["libx264", "h264_nvenc", "h264_qsv", "h264_amf", "h264_mf", "h264_videotoolbox", "libvpx-vp9"].iter().filter(|n| has(n)).find(|n| {
        let mut c = command(ff, false);
        c.args(["-v", "error", "-f", "lavfi", "-i", "color=s=320x240:d=0.2:r=10", "-pix_fmt", "yuv420p", "-c:v", n, "-f", "null", "-"]);
        output(c, Duration::from_secs(20)).is_ok()
    });
    let r = found.map(|s| s.to_string());
    *g = Some((ff.to_path_buf(), r.clone()));
    r
}

// ------------------------------------------------------------------ Angaben einer Datei
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Info {
    pub dur: f64,
    pub w: u32,
    pub h: u32,
    pub fps: f64,
    pub vcodec: String,
    pub pix: String,
    pub space: String,
    pub acodec: String,
    pub rate: String,
    pub channels: u32,
}

fn src_path(name: &str) -> Result<(String, String), String> {
    let n = safe_upload_name(name)?;
    let p = format!("{}/{n}", Dirs::default().uploads);
    if !Path::new(&p).is_file() {
        return Err("Datei nicht gefunden".into());
    }
    Ok((n, p))
}

fn num(j: &Json, k: &str) -> f64 {
    j.get(k).and_then(|x| x.as_f64().or_else(|| x.as_str().and_then(|s| s.parse().ok()))).unwrap_or(0.0)
}

fn parse_info(t: &str) -> Result<Info, String> {
    let j = parse_json(t)?;
    let mut i = Info { dur: j.get("format").map(|f| num(f, "duration")).unwrap_or(0.0), ..Default::default() };
    if let Some(Json::Arr(a)) = j.get("streams") {
        for s in a {
            let g = |k: &str| s.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
            match g("codec_type").as_str() {
                // Titelbilder in Musikdateien sind auch „video“, zählen aber nicht
                "video" if i.vcodec.is_empty() && s.get("disposition").map(|d| num(d, "attached_pic")).unwrap_or(0.0) == 0.0 => {
                    i.vcodec = g("codec_name");
                    i.pix = g("pix_fmt");
                    i.space = g("color_space");
                    if i.space == "unknown" {
                        i.space.clear();
                    }
                    (i.w, i.h) = (num(s, "width") as u32, num(s, "height") as u32);
                    let turn = match s.get("side_data_list") {
                        Some(Json::Arr(d)) => d.iter().map(|x| num(x, "rotation")).find(|r| *r != 0.0).unwrap_or(0.0),
                        _ => 0.0,
                    };
                    if (turn.abs() as i64) % 180 == 90 {
                        std::mem::swap(&mut i.w, &mut i.h);
                    }
                    let f = g("avg_frame_rate");
                    if let Some((a, b)) = f.split_once('/') {
                        let (a, b) = (a.parse::<f64>().unwrap_or(0.0), b.parse::<f64>().unwrap_or(0.0));
                        i.fps = if b > 0.0 { a / b } else { 0.0 };
                    }
                }
                "audio" if i.acodec.is_empty() => {
                    i.acodec = g("codec_name");
                    i.rate = g("sample_rate");
                    i.channels = num(s, "channels") as u32;
                }
                _ => {}
            }
        }
    }
    if !(i.dur > 0.0) || !i.dur.is_finite() {
        return Err("Die Länge der Datei ist unbekannt".into());
    }
    if i.vcodec.is_empty() && i.acodec.is_empty() {
        return Err("Die Datei enthält weder Bild noch Ton".into());
    }
    Ok(i)
}

fn probe(path: &str) -> Result<Info, String> {
    let fp = tool("ffprobe").ok_or(MISSING)?;
    let mut c = command(&fp, false);
    c.args(["-v", "error", "-protocol_whitelist", "file", "-show_entries", "format=duration:stream=codec_type,codec_name,width,height,avg_frame_rate,pix_fmt,color_space,sample_rate,channels:stream_disposition=attached_pic:stream_side_data=rotation", "-of", "json", "-i", path]);
    parse_info(&output(c, Duration::from_secs(60))?)
}

const MISSING: &str = "FFmpeg ist auf diesem Rechner nicht installiert";

/// Letztes Schlüsselbild bei oder vor `t` (Sekunden).
fn key_before(path: &str, t: f64) -> Result<f64, String> {
    if t <= 0.05 {
        return Ok(0.0);
    }
    let fp = tool("ffprobe").ok_or(MISSING)?;
    for back in [20.0, 200.0, f64::MAX] {
        let from = (t - back).max(0.0);
        let mut c = command(&fp, false);
        c.args(["-v", "error", "-protocol_whitelist", "file", "-select_streams", "v:0", "-show_entries", "packet=pts_time,flags", "-of", "csv=p=0", "-read_intervals", &format!("{from:.3}%{:.3}", t + 0.02), "-i", path]);
        let out = output(c, Duration::from_secs(120))?;
        let best = best_key(&out, t);
        if let Some(b) = best {
            return Ok(b);
        }
        if from <= 0.0 {
            break;
        }
    }
    Ok(0.0)
}

fn best_key(out: &str, t: f64) -> Option<f64> {
    out.lines()
        .filter_map(|l| {
            let mut f = l.trim().split(',');
            let p = f.next()?.parse::<f64>().ok()?;
            f.next()?.contains('K').then_some(p)
        })
        .filter(|p| *p <= t + 0.021)
        .fold(None, |a: Option<f64>, p| Some(a.map_or(p, |x| x.max(p))))
}

// ------------------------------------------------------------------ Auftrag
#[derive(Clone, Debug)]
pub struct Clip {
    pub name: String,
    pub a: f64,
    pub b: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Opts {
    pub exact: bool,
    /// Zielhöhe (0 = wie die erste Datei)
    pub height: u32,
    pub vertical: bool,
    pub loud: bool,
    /// Name eines Farbfilters (leer = keiner)
    pub look: String,
    /// Aufgelegte Bilder aus der Oberfläche (durchsichtige PNG): Rahmen und Text
    pub frame: bool,
    pub text: bool,
    /// Text nur in den ersten Sekunden zeigen (0 = immer)
    pub text_secs: f64,
    /// Untertitel: Anfang und Ende im fertigen Video, Bild `sub<n>.png` (ab 1); `sub0.png` ist leer.
    pub subs: Vec<(f64, f64)>,
    /// Ein- und Ausblenden in Sekunden, 0 = aus.
    pub fade: f64,
}

/// Farbfilter: Farbmatrix (Zeilen R, G, B), Tonkurve bei 0, 1/4, 1/2, 3/4, 1 und dunkler Rand.
/// Dieselben Werte stehen in ui/js/creator/24a-studio-grafik-v1.js, damit die Vorschau stimmt.
/// Benutzt nur Filter, die auch in der LGPL-Fassung von FFmpeg stecken (deshalb nicht `eq`).
fn look(name: &str) -> Option<([f64; 9], [f64; 5], bool)> {
    const ID: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
    let sat = |s: f64| {
        let (r, g, b) = (0.2126 * (1.0 - s), 0.7152 * (1.0 - s), 0.0722 * (1.0 - s));
        [r + s, g, b, r, g + s, b, r, g, b + s]
    };
    Some(match name {
        "vivid" => (sat(1.35), [0.0, 0.21, 0.5, 0.8, 1.0], false),
        "pop" => (sat(1.8), [0.0, 0.22, 0.53, 0.83, 1.0], false),
        "warm" => ([1.08, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.86], ID, false),
        "cool" => ([0.88, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.1], ID, false),
        "film" => (sat(0.75), [0.08, 0.29, 0.51, 0.72, 0.92], false),
        "sepia" => ([0.393, 0.769, 0.189, 0.349, 0.686, 0.168, 0.272, 0.534, 0.131], ID, false),
        "bw" => (sat(0.0), [0.0, 0.22, 0.5, 0.79, 1.0], false),
        "drama" => (sat(0.8), [0.0, 0.16, 0.5, 0.84, 1.0], true),
        "noir" => (sat(0.0), [0.0, 0.1, 0.45, 0.85, 1.0], true),
        _ => return None,
    })
}

fn look_filter(name: &str) -> String {
    let Some((m, c, dark)) = look(name) else { return String::new() };
    let mut s = format!("format=gbrp,colorchannelmixer=rr={:.4}:rg={:.4}:rb={:.4}:gr={:.4}:gg={:.4}:gb={:.4}:br={:.4}:bg={:.4}:bb={:.4}", m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8]);
    s += &format!(",curves=all='0/{} 0.25/{} 0.5/{} 0.75/{} 1/{}'", c[0], c[1], c[2], c[3], c[4]);
    if dark {
        s += ",vignette=PI/4.5";
    }
    s + ","
}

fn art_dir() -> String {
    format!("{}/.studio-art", Dirs::default().uploads)
}

/// Nimmt ein durchsichtiges PNG aus der Oberfläche an (Rahmen oder Text).
pub fn save_overlay(kind: &str, png: &[u8]) -> Result<(), String> {
    let sub = kind.strip_prefix("sub").map(|n| n.len() <= 3 && n.bytes().all(|b| b.is_ascii_digit()) && n.parse::<usize>().map(|x| x <= MAX_SUBS && x.to_string() == n).unwrap_or(false)).unwrap_or(false);
    if !sub && !matches!(kind, "frame" | "text") {
        return Err("Art unbekannt".into());
    }
    if png.len() > 8 * 1024 * 1024 || !png.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("Bild ungültig oder zu groß".into());
    }
    if job().as_ref().map(|x| x.state == "läuft").unwrap_or(false) {
        return Err("Es läuft schon ein Auftrag".into());
    }
    std::fs::create_dir_all(art_dir()).and_then(|_| std::fs::write(format!("{}/{kind}.png", art_dir()), png)).map_err(|e| format!("Bild ablegen: {e}"))
}

struct Job {
    state: &'static str, // "läuft" | "fertig" | "Fehler" | "abgebrochen"
    out: String,
    size: u64,
    pct: f64,
    dur: f64,
    error: String,
    /// tatsächliche Anfänge der Teile (nur beim schnellen Weg verschoben)
    starts: Vec<f64>,
    began: std::time::Instant,
    secs: u64,
}

fn job() -> std::sync::MutexGuard<'static, Option<Job>> {
    static J: OnceLock<Mutex<Option<Job>>> = OnceLock::new();
    J.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|e| e.into_inner())
}

type Slot = Arc<Mutex<(Option<Child>, bool)>>;
fn slot() -> &'static Slot {
    static C: OnceLock<Slot> = OnceLock::new();
    C.get_or_init(Default::default)
}

fn even(x: f64) -> u32 {
    ((x / 2.0).round() as u32 * 2).max(2)
}

/// Zielgröße des Bildes.
fn target(i: &Info, o: &Opts) -> (u32, u32) {
    let (w, h) = (i.w.max(2) as f64, i.h.max(2) as f64);
    if o.vertical {
        let short = if o.height == 0 { w.min(h).min(1080.0) } else { (o.height as f64).min(1080.0) };
        return (even(short), even(short * 16.0 / 9.0));
    }
    // Die gewählte Höhe meint die kurze Seite („1080p“), nie größer als das Original
    let k = if o.height == 0 { 1.0 } else { (o.height as f64 / w.min(h)).min(1.0) };
    (even(w * k), even(h * k))
}

/// Darf ohne Neuberechnung verbunden werden? Alle Teile müssen gleich aufgebaut sein.
fn same_kind(a: &Info, b: &Info) -> bool {
    a.vcodec == b.vcodec && a.w == b.w && a.h == b.h && a.pix == b.pix && a.acodec == b.acodec && a.rate == b.rate && a.channels == b.channels
}

fn ext_of(name: &str) -> String {
    name.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default()
}

/// Behälter für den schnellen Weg.
fn copy_ext(name: &str, i: &Info) -> &'static str {
    if i.vcodec.is_empty() {
        return match i.acodec.as_str() {
            "mp3" => "mp3",
            "aac" | "alac" => "m4a",
            "opus" | "vorbis" => "ogg",
            _ => "mkv",
        };
    }
    let mp4v = matches!(i.vcodec.as_str(), "h264" | "hevc" | "av1" | "mpeg4");
    let mp4a = matches!(i.acodec.as_str(), "" | "aac" | "mp3" | "ac3" | "alac");
    if ext_of(name) == "webm" && matches!(i.vcodec.as_str(), "vp8" | "vp9" | "av1") && matches!(i.acodec.as_str(), "" | "opus" | "vorbis") {
        "webm"
    } else if mp4v && mp4a {
        "mp4"
    } else {
        "mkv"
    }
}

/// Zeile für die Dateiliste von FFmpeg (concat): einfache Anführungszeichen maskieren.
fn list_entry(path: &str, a: f64, b: f64) -> String {
    format!("file 'file:{}'\ninpoint {:.3}\noutpoint {:.3}\n", path.replace('\'', "'\\''"), a, b)
}

fn copy_args(list: &str, i: &Info, ext: &str, out: &str) -> Vec<String> {
    let mut v: Vec<String> = ["-f", "concat", "-safe", "0", "-protocol_whitelist", "file,pipe", "-i", list, "-map", "0:v:0?", "-map", "0:a:0?", "-c", "copy", "-avoid_negative_ts", "make_zero"].iter().map(|s| s.to_string()).collect();
    if ext == "mp4" || ext == "m4a" {
        v.extend(["-movflags".into(), "+faststart".into()]);
        if i.vcodec == "hevc" {
            v.extend(["-tag:v".into(), "hvc1".into()]);
        }
    }
    v.extend(["-f".into(), muxer(ext).into(), out.into()]);
    v
}

fn muxer(ext: &str) -> &'static str {
    match ext {
        "mp4" | "m4a" => "mp4",
        "webm" => "webm",
        "mp3" => "mp3",
        "ogg" => "ogg",
        _ => "matroska",
    }
}

/// Höhe des Bildstreifens für Untertitel (Anteil am Bild). Muss zu SUBH in 24c-studio-schnitt-v1.js passen.
const SUB_STRIP: f64 = 0.34;
const MAX_SUBS: usize = 400;

/// Ablaufliste der Untertitelbilder: leer, Text, leer, Text …
fn subs_list(subs: &[(f64, f64)], total: f64) -> String {
    let dir = std::fs::canonicalize(art_dir()).unwrap_or_else(|_| art_dir().into());
    let one = |n: usize| format!("file 'file:{}'\n", dir.join(format!("sub{n}.png")).to_string_lossy().replace('\'', "'\\''"));
    let mut s = String::from("ffconcat version 1.0\n");
    let mut at = 0.0;
    for (i, (a, b)) in subs.iter().enumerate() {
        if *a > at + 0.001 {
            s += &format!("{}duration {:.3}\n", one(0), a - at);
        }
        s += &format!("{}duration {:.3}\n", one(i + 1), b - a);
        at = *b;
    }
    s += &format!("{}duration {:.3}\n{}", one(0), (total - at).max(0.1), one(0));
    s
}

fn exact_args(clips: &[(String, f64, f64, Info)], o: &Opts, enc: &str, threads: usize, out: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for (p, a, b, _) in clips {
        v.extend(["-protocol_whitelist".into(), "file".into(), "-ss".into(), format!("{a:.3}"), "-t".into(), format!("{:.3}", b - a), "-i".into(), format!("file:{p}")]);
    }
    let art: Vec<&str> = [("frame", o.frame), ("text", o.text)].iter().filter(|x| x.1).map(|x| x.0).collect();
    for k in &art {
        v.extend(["-f".into(), "png_pipe".into(), "-i".into(), format!("file:{}/{k}.png", art_dir())]);
    }
    let sub_in = clips.len() + art.len();
    if !o.subs.is_empty() {
        v.extend(["-f".into(), "concat".into(), "-safe".into(), "0".into(), "-protocol_whitelist".into(), "file".into(), "-i".into(), format!("file:{}/subs.txt", art_dir())]);
    }
    let total: f64 = clips.iter().map(|c| c.2 - c.1).sum();
    let fade = if o.fade > 0.0 && total > o.fade * 2.5 { o.fade } else { 0.0 };
    let fades = |k: &str| if fade > 0.0 { format!(",{k}=t=in:st=0:d={fade:.2},{k}=t=out:st={:.3}:d={fade:.2}", total - fade) } else { String::new() };
    let first = clips.iter().map(|c| &c.3).find(|i| !i.vcodec.is_empty());
    let audio = clips.iter().any(|c| !c.3.acodec.is_empty());
    let (w, h) = first.map(|i| target(i, o)).unwrap_or((0, 0));
    let fps = first.map(|i| if i.fps > 1.0 { i.fps.min(60.0) } else { 30.0 }).unwrap_or(30.0);
    let mut f = String::new();
    let mut join = String::new();
    for (k, (_, a, b, i)) in clips.iter().enumerate() {
        let d = b - a;
        if first.is_some() {
            let fit = if o.vertical { format!("scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h}") } else { format!("scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2") };
            if i.vcodec.is_empty() {
                f += &format!("color=c=black:s={w}x{h}:r={fps:.3}:d={d:.3},setsar=1,format=yuv420p[v{k}];");
            } else {
                // Ohne Angabe im Video: HD gilt als BT.709. Sonst verschieben sich Farben beim Umrechnen.
                let m = if i.space.is_empty() && i.w.min(i.h) >= 720 { "scale=in_color_matrix=bt709:out_color_matrix=bt709," } else { "scale=out_color_matrix=bt709," };
                f += &format!("[{k}:v:0]{m}{fit},setsar=1,fps={fps:.3},format=yuv420p,setpts=PTS-STARTPTS[v{k}];");
            }
            join += &format!("[v{k}]");
        }
        if audio {
            if i.acodec.is_empty() {
                f += &format!("anullsrc=r=48000:cl=stereo,atrim=duration={d:.3}[a{k}];");
            } else {
                f += &format!("[{k}:a:0]aresample=48000:async=1:first_pts=0,aformat=sample_fmts=fltp:channel_layouts=stereo[a{k}];");
            }
            join += &format!("[a{k}]");
        }
    }
    let nv = first.is_some() as u8;
    f += &format!("{join}concat=n={}:v={nv}:a={}", clips.len(), audio as u8);
    if nv == 1 {
        f += "[vc]";
    }
    let mut tail = String::new();
    if nv == 1 {
        tail += &format!(";[vc]scale=in_color_matrix=bt709:in_range=tv,{}scale=out_color_matrix=bt709:out_range=tv,format=yuv420p[w0]", look_filter(&o.look));
        for (n, k) in art.iter().enumerate() {
            let when = if *k == "text" && o.text_secs > 0.0 { format!(":enable='lt(t,{:.2})'", o.text_secs) } else { String::new() };
            tail += &format!(";[{}:v]scale={w}:{h}:out_color_matrix=bt709:out_range=tv,format=yuva420p[o{n}];[w{n}][o{n}]overlay=0:0:eof_action=repeat{when}[w{}]", clips.len() + n, n + 1);
        }
        let mut last = art.len();
        if !o.subs.is_empty() {
            let sh = even(h as f64 * SUB_STRIP);
            tail += &format!(";[{sub_in}:v]scale={w}:{sh}:out_color_matrix=bt709:out_range=tv,format=yuva420p[os];[w{last}][os]overlay=0:H-h:eof_action=repeat[w{}]", last + 1);
            last += 1;
        }
        tail += &format!(";[w{last}]format=yuv420p,trim=duration={total:.3}{}[v]", fades("fade"));
    }
    if audio {
        f += "[ac]";
        f += &format!(";[ac]{}{}[a]", if o.loud { "loudnorm=I=-16:TP=-1.5:LRA=11,aresample=48000" } else { "anull" }, fades("afade"));
    }
    f += &tail;
    v.extend(["-filter_complex".into(), f]);
    let webm = enc == "libvpx-vp9";
    if nv == 1 {
        v.extend(["-map".into(), "[v]".into(), "-c:v".into(), enc.into()]);
        let q: &[&str] = match enc {
            "libx264" => &["-preset", "veryfast", "-crf", "21"],
            "libvpx-vp9" => &["-crf", "33", "-deadline", "realtime", "-cpu-used", "5", "-row-mt", "1"],
            _ => &[],
        };
        v.extend(q.iter().map(|s| s.to_string()));
        // Obergrenze der Datenrate: ohne sie kann eine Datei mit viel Bildrauschen beim Umrechnen sogar größer werden
        let cap = max_kbit(w, h, fps);
        if enc != "libx264" {
            v.extend(["-b:v".into(), format!("{cap}k")]);
        }
        if enc != "libvpx-vp9" {
            v.extend(["-maxrate".into(), format!("{cap}k"), "-bufsize".into(), format!("{}k", cap * 2)]);
        }
        for k in ["-colorspace", "-color_primaries", "-color_trc"] {
            v.extend([k.to_string(), "bt709".into()]);
        }
        // Alle 2 bis 4 Sekunden ein Schlüsselbild: Springen im Player und späteres schnelles Schneiden gehen damit gut
        v.extend(["-g".into(), format!("{}", (fps * 3.0).round() as u64), "-threads".into(), threads.to_string()]);
    }
    if audio {
        v.extend(["-map".into(), "[a]".into()]);
        v.extend(if webm { ["-c:a", "libopus", "-b:a", "128k"] } else { ["-c:a", "aac", "-b:a", "160k"] }.iter().map(|s| s.to_string()));
    }
    if !webm {
        v.extend(["-movflags".into(), "+faststart".into()]);
    }
    v.extend(["-f".into(), if webm { "webm" } else { "mp4" }.into(), out.into()]);
    v
}

/// Höchste Datenrate (kbit/s) nach der kurzen Bildseite; bei mehr als 35 Bildern je Sekunde die Hälfte mehr.
fn max_kbit(w: u32, h: u32, fps: f64) -> u64 {
    let k = match w.min(h) {
        0..=400 => 900,
        401..=600 => 1_800,
        601..=800 => 3_500,
        801..=1200 => 6_000,
        1201..=1600 => 12_000,
        _ => 20_000,
    };
    if fps > 35.0 { k * 3 / 2 } else { k }
}

fn work_dir() -> String {
    format!("{}/.studio", Dirs::default().uploads)
}

/// Freier Platz (Bytes) am Ort der Uploads, falls das System ihn nennt.
pub(crate) fn free_space() -> Option<u64> {
    let mut c = crate::prog::command("df");
    c.args(["-Pk", &Dirs::default().uploads]);
    let t = output(c, Duration::from_secs(5)).ok()?;
    t.lines().nth(1)?.split_whitespace().nth(3)?.parse::<u64>().ok().map(|k| k * 1024)
}

/// Prüft den Auftrag und startet ihn im Hintergrund.
pub fn start(clips: Vec<Clip>, o: Opts, title: &str) -> Result<(), String> {
    let ff = tool("ffmpeg").ok_or(MISSING)?;
    if clips.is_empty() {
        return Err("Kein Teil ausgewählt".into());
    }
    if clips.len() > MAX_CLIPS {
        return Err(format!("Höchstens {MAX_CLIPS} Teile"));
    }
    if !matches!(o.height, 0 | 360 | 480 | 720 | 1080 | 1440 | 2160) {
        return Err("Größe ungültig".into());
    }
    {
        let mut j = job();
        if j.as_ref().map(|x| x.state == "läuft").unwrap_or(false) {
            return Err("Es läuft schon ein Auftrag".into());
        }
        *j = Some(Job { state: "läuft", out: String::new(), size: 0, pct: 0.0, dur: 0.0, error: String::new(), starts: vec![], began: std::time::Instant::now(), secs: 0 });
    }
    slot().lock().unwrap_or_else(|e| e.into_inner()).1 = false;
    let title = title.to_string();
    crate::thr::spawn(move || {
        let r = run(&ff, clips, &o, &title);
        let _ = std::fs::remove_dir_all(work_dir());
        let _ = std::fs::remove_dir_all(art_dir());
        let stopped = slot().lock().unwrap_or_else(|e| e.into_inner()).1;
        if let Some(j) = job().as_mut() {
            j.secs = j.began.elapsed().as_secs();
            match r {
                _ if stopped && r.is_err() => j.state = "abgebrochen",
                Ok((n, s)) => {
                    println!("studio: {n} fertig ({s} Byte, {} s)", j.secs);
                    (j.state, j.out, j.size, j.pct) = ("fertig", n, s, 100.0);
                }
                Err(e) => {
                    println!("studio: Fehler: {e}");
                    (j.state, j.error) = ("Fehler", e);
                }
            }
        }
    });
    Ok(())
}

fn run(ff: &Path, clips: Vec<Clip>, o: &Opts, title: &str) -> Result<(String, u64), String> {
    let up = Dirs::default().uploads;
    let mut seen: std::collections::HashMap<String, Info> = Default::default();
    let mut parts: Vec<(String, f64, f64, Info)> = Vec::new();
    let mut need = 0f64;
    for c in &clips {
        let (n, p) = src_path(&c.name)?;
        let i = match seen.get(&n) {
            Some(i) => i.clone(),
            None => {
                let i = probe(&p)?;
                seen.insert(n.clone(), i.clone());
                i
            }
        };
        let b = if c.b > 0.0 { c.b.min(i.dur) } else { i.dur };
        let a = c.a.max(0.0);
        if !(a.is_finite() && b.is_finite()) || b - a < 0.2 {
            return Err("Ein Teil ist zu kurz oder liegt außerhalb der Datei".into());
        }
        need += std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0) as f64 * (b - a) / i.dur;
        parts.push((p, a, b, i));
    }
    // Neu berechnen kann eine Datei auch vergrößern: Sicherheitsabstand
    if let Some(f) = free_space() {
        if (f as f64) < need * if o.exact { 2.0 } else { 1.1 } + 1e9 {
            return Err("Zu wenig freier Speicherplatz".into());
        }
    }
    let wd = work_dir();
    let _ = std::fs::remove_dir_all(&wd);
    std::fs::create_dir_all(&wd).map_err(|e| format!("Arbeitsordner: {e}"))?;
    let (args, ext) = if o.exact {
        let enc = encoder(ff).ok_or("Dieses FFmpeg kann hier kein Video erzeugen (weder H.264 noch VP9)")?;
        let ext = if enc == "libvpx-vp9" { "webm" } else { "mp4" };
        if !o.subs.is_empty() {
            let total = parts.iter().map(|p| p.2 - p.1).sum();
            std::fs::write(format!("{}/subs.txt", art_dir()), subs_list(&o.subs, total)).map_err(|e| format!("Untertitel ablegen: {e}"))?;
        }
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2);
        (exact_args(&parts, o, &enc, (cores / 2).max(1), &format!("{wd}/out.{ext}")), ext)
    } else {
        if parts.iter().any(|p| !same_kind(&p.3, &parts[0].3)) {
            return Err("Die Teile sind verschieden aufgebaut (Größe, Format oder Ton). Wähle „Genau“, dann werden sie angeglichen.".into());
        }
        let mut list = String::from("ffconcat version 1.0\n");
        let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
        for p in parts.iter_mut() {
            if !p.3.vcodec.is_empty() {
                p.1 = key_before(&p.0, p.1)?;
            }
            // 1 ms hinter dem Schlüsselbild, sonst springt FFmpeg durch Rundung ein Bild zu weit zurück
            let a = if p.1 > 0.0 { p.1 + 0.001 } else { 0.0 };
            list += &list_entry(&cwd.join(&p.0).to_string_lossy().replace('\\', "/"), a, p.2);
        }
        let lf = format!("{wd}/liste.txt");
        std::fs::write(&lf, list).map_err(|e| format!("Liste schreiben: {e}"))?;
        let ext = copy_ext(&clips[0].name, &parts[0].3);
        (copy_args(&lf, &parts[0].3, ext, &format!("{wd}/out.{ext}")), ext)
    };
    let total: f64 = parts.iter().map(|p| p.2 - p.1).sum();
    if let Some(j) = job().as_mut() {
        j.dur = total;
        j.starts = parts.iter().map(|p| p.1).collect();
    }
    exec(ff, &args, total)?;
    let tmp = format!("{wd}/out.{ext}");
    let size = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
    // Gegenprobe: Das Ergebnis muss lesbar sein und ungefähr die erwartete Länge haben
    let got = probe(&tmp).map_err(|e| format!("Das Ergebnis ist nicht lesbar: {e}"))?;
    if (got.dur - total).abs() > 2.0 + total * 0.03 {
        return Err(format!("Das Ergebnis hat eine falsche Länge ({:.0} statt {:.0} Sekunden)", got.dur, total));
    }
    let stem: String = {
        let t = safe_upload_name(title).unwrap_or_default();
        let t = t.strip_suffix(&format!(".{ext}")).unwrap_or(&t).to_string();
        if t.trim().is_empty() {
            let n = safe_upload_name(&clips[0].name)?;
            format!("{}-schnitt", n.rsplit_once('.').map(|x| x.0).unwrap_or(&n))
        } else {
            t
        }
    };
    let name = free_name(&up, &format!("{}.{ext}", stem.chars().take(120).collect::<String>()));
    std::fs::rename(&tmp, format!("{up}/{name}")).map_err(|e| format!("Ergebnis ablegen: {e}"))?;
    Ok((name, size))
}

fn exec(ff: &Path, args: &[String], total: f64) -> Result<(), String> {
    let mut c = command(ff, true);
    c.args(["-hide_banner", "-nostdin", "-v", "error", "-y", "-progress", "pipe:1", "-nostats"]).args(args);
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let (out, err) = {
        let mut g = slot().lock().unwrap_or_else(|e| e.into_inner());
        if g.1 {
            return Err("abgebrochen".into());
        }
        let mut ch = c.spawn().map_err(|e| format!("FFmpeg starten: {e}"))?;
        let r = (ch.stdout.take().ok_or("keine Ausgabe")?, ch.stderr.take().ok_or("keine Ausgabe")?);
        g.0 = Some(ch);
        r
    };
    let et = std::thread::spawn(move || {
        let mut last = Vec::new();
        for l in std::io::BufReader::new(err).split(b'\n').map_while(Result::ok) {
            last.push(String::from_utf8_lossy(&l).chars().take(300).collect::<String>());
            if last.len() > 4 {
                last.remove(0);
            }
        }
        last.join(" | ")
    });
    for l in std::io::BufReader::new(out).lines().map_while(Result::ok) {
        if let Some(us) = l.strip_prefix("out_time_us=").and_then(|v| v.trim().parse::<f64>().ok()) {
            if let Some(j) = job().as_mut() {
                j.pct = (us / 1e6 / total.max(0.1) * 100.0).clamp(0.0, 99.0);
            }
        }
    }
    let msg = et.join().unwrap_or_default();
    // Nicht mit gehaltener Sperre warten, sonst könnte „Abbrechen“ hängen
    let ch = slot().lock().unwrap_or_else(|e| e.into_inner()).0.take();
    let ok = ch.map(|mut c| c.wait().map(|s| s.success()).unwrap_or(false)).unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err(format!("FFmpeg: {}", if msg.is_empty() { "unerwartet beendet" } else { &msg }))
    }
}

pub fn cancel() -> bool {
    let mut g = slot().lock().unwrap_or_else(|e| e.into_inner());
    if !job().as_ref().map(|j| j.state == "läuft").unwrap_or(false) {
        return false;
    }
    g.1 = true;
    if let Some(c) = g.0.as_mut() {
        let _ = c.kill();
    }
    true
}

// ------------------------------------------------------------------ Schnittstelle
pub fn status_json() -> String {
    let have = tool("ffmpeg").is_some() && tool("ffprobe").is_some();
    let j = match job().as_ref() {
        None => "null".to_string(),
        Some(j) => format!(
            "{{\"state\":{},\"out\":{},\"size\":{},\"pct\":{:.1},\"dur\":{:.2},\"error\":{},\"starts\":[{}],\"secs\":{}}}",
            json_str(j.state),
            json_str(&j.out),
            j.size,
            j.pct,
            j.dur,
            json_str(&j.error),
            j.starts.iter().map(|s| format!("{s:.2}")).collect::<Vec<_>>().join(","),
            if j.state == "läuft" { j.began.elapsed().as_secs() } else { j.secs }
        ),
    };
    format!("{{\"ok\":true,\"ffmpeg\":{have},\"os\":{},\"setup\":{},\"job\":{j}}}", json_str(std::env::consts::OS), crate::ffsetup::json())
}

pub fn info_json(name: &str) -> Result<String, String> {
    let (n, p) = src_path(name)?;
    let i = probe(&p)?;
    let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
    let mbit = size as f64 * 8.0 / i.dur / 1e6;
    Ok(format!("{{\"ok\":true,\"late\":{},\"mbit\":{mbit:.1},\"name\":{},\"dur\":{:.3},\"w\":{},\"h\":{},\"fps\":{:.2},\"v\":{},\"a\":{}}}", index_late(&p).unwrap_or(false), json_str(&n), i.dur, i.w, i.h, i.fps, json_str(&i.vcodec), json_str(&i.acodec)))
}

/// Browser-Aufnahmen (Studio, Live) haben oft keine Länge und kein Inhaltsverzeichnis. Hier wird die Datei ohne
/// Neuberechnung neu verpackt und ersetzt. Schlägt das fehl, bleibt sie unverändert.
pub fn mend(name: &str) -> Result<(), String> {
    static ONE: Mutex<()> = Mutex::new(());
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let (n, p) = src_path(name)?;
    let ext = ext_of(&n);
    if !matches!(ext.as_str(), "webm" | "mkv" | "mp4") {
        return Err("Dieses Format lässt sich so nicht reparieren".into());
    }
    if job().as_ref().map(|x| x.state == "läuft").unwrap_or(false) {
        return Err("Es läuft schon ein Auftrag".into());
    }
    let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
    if free_space().map(|f| f < size + 100 * 1024 * 1024).unwrap_or(false) {
        return Err("Zu wenig freier Speicherplatz".into());
    }
    let ff = tool("ffmpeg").ok_or("FFmpeg fehlt")?;
    let tmp = format!("{p}.neu.part");
    let mut c = command(&ff, true);
    c.args(["-v", "error", "-y", "-protocol_whitelist", "file", "-i", &format!("file:{p}"), "-map", "0:v?", "-map", "0:a?", "-c", "copy"]);
    if ext == "mp4" {
        c.args(["-movflags", "+faststart"]);
    }
    c.args(["-f", muxer(&ext), &format!("file:{tmp}")]);
    let r = output(c, Duration::from_secs(1800)).and_then(|_| {
        let i = probe(&tmp)?;
        // Beinahe gleiche Größe: sonst ging beim Verpacken etwas verloren
        if i.dur <= 0.0 || std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0) < size / 10 * 9 {
            return Err("Die Aufnahme ließ sich nicht neu verpacken".into());
        }
        std::fs::rename(&tmp, &p).map_err(|e| format!("Ersetzen: {e}"))
    });
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

/// Für übernommene Videos: Inhaltsverzeichnis nach vorn (schneller Start), dann Breite, Höhe, Dauer. Ohne FFmpeg bleibt die Datei, wie sie ist.
/// `change` = false: nur die Maße lesen, die Datei gehört dem Nutzer.
pub(crate) fn tidy(name: &str, change: bool) -> (u32, u32, u32) {
    let Ok((_, p)) = src_path(name) else { return (0, 0, 0) };
    if change && index_late(&p) == Some(true) {
        let _ = mend(name);
    }
    probe(&p).map(|i| (i.w as u32, i.h as u32, i.dur.round() as u32)).unwrap_or((0, 0, 0))
}

/// Standbild (JPEG, höchstens 1280 breit) aus dem ersten Fünftel des Videos.
pub(crate) fn still(name: &str) -> Result<Vec<u8>, String> {
    let (_, p) = src_path(name)?;
    let i = probe(&p)?;
    let ff = tool("ffmpeg").ok_or("FFmpeg fehlt")?;
    let tmp = format!("{p}.jpg.part");
    let mut c = command(&ff, true);
    c.args(["-v", "error", "-y", "-protocol_whitelist", "file", "-ss", &format!("{:.2}", (i.dur * 0.2).min(20.0)), "-i", &format!("file:{p}"), "-frames:v", "1", "-vf", "scale='min(1280,iw)':-2", "-q:v", "4", "-f", "image2", "-update", "1", &format!("file:{tmp}")]);
    let r = output(c, Duration::from_secs(60)).and_then(|_| std::fs::read(&tmp).map_err(|e| e.to_string()));
    let _ = std::fs::remove_file(&tmp);
    r
}

/// Steht das Inhaltsverzeichnis einer MP4-Datei („moov“) hinter den Bilddaten („mdat“)? Dann startet das Video langsam.
fn index_late(path: &str) -> Option<bool> {
    use std::io::{Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let (mut pos, mut first) = (0u64, true);
    for _ in 0..64 {
        f.seek(SeekFrom::Start(pos)).ok()?;
        let mut h = [0u8; 16];
        f.read_exact(&mut h).ok()?;
        let mut n = u32::from_be_bytes([h[0], h[1], h[2], h[3]]) as u64;
        if n == 1 {
            n = u64::from_be_bytes(h[8..16].try_into().ok()?);
        }
        match &h[4..8] {
            b"ftyp" => {}
            _ if first => return None, // keine MP4-Datei
            b"moov" => return Some(false),
            b"mdat" => return Some(true),
            _ => {}
        }
        first = false;
        if n < 8 {
            return None;
        }
        pos = pos.checked_add(n)?;
    }
    None
}

pub fn key_json(name: &str, t: f64) -> Result<String, String> {
    if !t.is_finite() {
        return Err("Zeit ungültig".into());
    }
    let (_, p) = src_path(name)?;
    Ok(format!("{{\"ok\":true,\"t\":{:.3}}}", key_before(&p, t)?))
}

/// Datei aus `uploads/` für die Vorschau öffnen (nur Bild und Ton).
pub fn open_src(name: &str) -> Result<(String, std::fs::File, u64), String> {
    let (n, p) = src_path(name)?;
    let f = std::fs::File::open(p).map_err(|e| e.to_string())?;
    let len = f.metadata().map_err(|e| e.to_string())?.len();
    Ok((n, f, len))
}

/// Auftrag aus JSON: {clips:[{name,a,b}], exact, height, vertical, loud, title}
pub fn start_json(body: &str) -> Result<(), String> {
    let j = parse_json(body)?;
    let Some(Json::Arr(a)) = j.get("clips") else { return Err("Kein Teil ausgewählt".into()) };
    let clips = a.iter().map(|c| Clip { name: c.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(), a: num(c, "a"), b: num(c, "b") }).collect();
    let on = |k: &str| matches!(j.get(k), Some(Json::Bool(true)));
    let o = Opts {
        exact: on("exact"),
        height: num(&j, "height") as u32,
        vertical: on("vertical"),
        loud: on("loud"),
        look: j.get("look").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        frame: on("frame"),
        text: on("text"),
        text_secs: num(&j, "text_secs").clamp(0.0, 3600.0),
        subs: match j.get("subs") {
            Some(Json::Arr(a)) => a.iter().map(|c| (num(c, "a"), num(c, "b"))).collect(),
            _ => vec![],
        },
        fade: num(&j, "fade").clamp(0.0, 5.0),
    };
    if !o.exact && (o.height > 0 || o.vertical || o.loud || !o.look.is_empty() || o.frame || o.text || !o.subs.is_empty() || o.fade > 0.0) {
        return Err("Größe, Hochformat, Lautstärke, Filter, Rahmen, Text, Untertitel und Blenden gehen nur mit „Genau“".into());
    }
    if !o.look.is_empty() && look(&o.look).is_none() {
        return Err("Filter unbekannt".into());
    }
    for (k, on) in [("frame", o.frame), ("text", o.text)] {
        if on && !Path::new(&format!("{}/{k}.png", art_dir())).is_file() {
            return Err("Das Bild für Rahmen oder Text fehlt".into());
        }
    }
    if !o.subs.is_empty() {
        let mut at = 0.0;
        for (a, b) in &o.subs {
            if !a.is_finite() || !b.is_finite() || *a < at - 0.0005 || *b < a + 0.05 || *b > 360_000.0 {
                return Err("Die Zeiten der Untertitel überschneiden sich oder sind ungültig".into());
            }
            at = *b;
        }
        if o.subs.len() > MAX_SUBS {
            return Err("Höchstens 400 Untertitel pro Video".into());
        }
        if (0..=o.subs.len()).any(|n| !Path::new(&format!("{}/sub{n}.png", art_dir())).is_file()) {
            return Err("Die Bilder für die Untertitel fehlen".into());
        }
    }
    start(clips, o, j.get("title").and_then(|x| x.as_str()).unwrap_or(""))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(w: u32, h: u32, v: &str, a: &str) -> Info {
        Info { dur: 10.0, w, h, fps: 30.0, vcodec: v.into(), pix: "yuv420p".into(), space: String::new(), acodec: a.into(), rate: "48000".into(), channels: 2 }
    }

    #[test]
    fn angaben_lesen() {
        let t = r#"{"streams":[{"codec_name":"mjpeg","codec_type":"video","width":500,"height":500,"disposition":{"attached_pic":1}},{"codec_name":"h264","codec_type":"video","width":1920,"height":1080,"pix_fmt":"yuv420p","avg_frame_rate":"30000/1001","disposition":{"attached_pic":0},"side_data_list":[{"rotation":-90}]},{"codec_name":"aac","codec_type":"audio","sample_rate":"44100","channels":2,"disposition":{"attached_pic":0}}],"format":{"duration":"12.500000"}}"#;
        let i = parse_info(t).unwrap();
        assert_eq!((i.w, i.h, i.vcodec.as_str(), i.acodec.as_str(), i.rate.as_str()), (1080, 1920, "h264", "aac", "44100"));
        assert!((i.fps - 29.97).abs() < 0.01 && i.dur == 12.5);
        assert!(parse_info(r#"{"streams":[],"format":{"duration":"5"}}"#).is_err());
        assert!(parse_info(r#"{"streams":[{"codec_type":"audio","codec_name":"mp3"}],"format":{}}"#).is_err());
    }

    #[test]
    fn schluesselbild_und_groesse() {
        let out = "0.000000,K__\n0.033,___\n4.000000,K__\n8.000000,K__\nN/A,K__\n";
        assert_eq!(best_key(out, 7.9), Some(4.0));
        assert_eq!(best_key(out, 8.0), Some(8.0));
        assert_eq!(best_key("1.0,___\n", 5.0), None);
        let o = |height, vertical| Opts { exact: true, height, vertical, ..Default::default() };
        assert_eq!(target(&info(1920, 1080, "h264", ""), &o(720, false)), (1280, 720));
        assert_eq!(target(&info(1080, 1920, "h264", ""), &o(720, false)), (720, 1280));
        assert_eq!(target(&info(640, 360, "h264", ""), &o(1080, false)), (640, 360), "nie vergrößern");
        assert_eq!(target(&info(1920, 1080, "h264", ""), &o(0, true)), (1080, 1920));
        assert_eq!((max_kbit(1920, 1080, 30.0), max_kbit(720, 1280, 60.0)), (6_000, 5_250));
        assert_eq!(target(&info(853, 481, "h264", ""), &o(0, false)).0 % 2, 0);
    }

    #[test]
    fn filter_und_verzeichnis() {
        assert!(look_filter("").is_empty() && look("eq=evil").is_none());
        assert!(look_filter("drama").contains("vignette") && !look_filter("warm").contains("vignette"));
        let p = std::env::temp_dir().join(format!("studio-{}.mp4", std::process::id()));
        let b = |t: &[u8; 4], n: usize| [&(n as u32 + 8).to_be_bytes()[..], t, &vec![0u8; n]].concat();
        let ps = p.to_string_lossy().to_string();
        for (parts, want) in [(vec![b(b"ftyp", 8), b(b"moov", 20), b(b"mdat", 20)], Some(false)), (vec![b(b"ftyp", 8), b(b"free", 8), b(b"mdat", 40), b(b"moov", 20)], Some(true)), (vec![b(b"RIFF", 30)], None)] {
            std::fs::write(&p, parts.concat()).unwrap();
            assert_eq!(index_late(&ps), want);
        }
        let _ = std::fs::remove_file(&p);
        let l = subs_list(&[(0.0, 1.0), (1.0, 2.5), (4.0, 5.0)], 8.0);
        let dur: f64 = l.lines().filter_map(|x| x.strip_prefix("duration ")).map(|x| x.parse::<f64>().unwrap()).sum();
        assert!((dur - 8.0).abs() < 1e-6 && l.matches("sub0.png").count() == 3, "{l}");
        for k in ["sub401", "sub01", "sub", "sub-1", "sub1/..", "subs"] {
            assert!(save_overlay(k, b"\x89PNG\r\n\x1a\n").is_err(), "{k}");
        }
        assert!(save_overlay("text", b"GIF89a").is_err() && save_overlay("../x", b"\x89PNG\r\n\x1a\n").is_err());
    }

    #[test]
    fn behaelter_und_liste() {
        assert_eq!(copy_ext("a.mov", &info(1, 1, "h264", "aac")), "mp4");
        assert_eq!(copy_ext("a.webm", &info(1, 1, "vp9", "opus")), "webm");
        assert_eq!(copy_ext("a.mkv", &info(1, 1, "h264", "flac")), "mkv");
        assert_eq!(copy_ext("a.mp3", &info(0, 0, "", "mp3")), "mp3");
        assert_eq!(list_entry("/x/it's.mp4", 1.0, 2.5), "file 'file:/x/it'\\''s.mp4'\ninpoint 1.000\noutpoint 2.500\n");
        assert!(!same_kind(&info(1, 1, "h264", "aac"), &info(1, 1, "h264", "opus")));
    }
}
