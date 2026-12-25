//! README-Entwürfe zu Software-Projekten. Sie liegen nur auf diesem Node (`readme/`), bis der Nutzer sie veröffentlicht. Dann
//! geht eine Kopie als gewöhnliche Markdown-Datei durch die Warteschlange in `ytsync.rs`.
//!
//!  * `<Kennung>.md` ist der aktuelle Stand, `<Kennung>.<Zeit>.md` sind frühere Fassungen, `<Kennung>.name` ist der Projektname.
//!  * Beim Speichern nennt die Oberfläche die Prüfsumme des Stands, den sie geladen hat. Passt sie nicht mehr, wurde der Entwurf
//!    woanders geändert, und es wird nichts überschrieben.
//!  * Bilder liegen in `<Kennung>.img/` und stehen im Entwurf als `![Text](bild:NAME)`. Beim Veröffentlichen wandern sie als
//!    `data:`-Adressen ans Ende derselben Datei, damit die README nur ein Eintrag bleibt.

use crate::claim::{sha256, to_hex};
use crate::lbrykeys::sha384;
use crate::stats::json_str as q;
use std::sync::Mutex;

const DIR: &str = "readme";
/// Grenze für den Editor.
pub const MAX: usize = 8 * 1024 * 1024;
const KEEP: usize = 30;
/// Größtes einzelnes Bild. Die Oberfläche verkleinert vorher.
pub const IMG_MAX: usize = 1_500_000;
/// Beim automatischen Speichern höchstens so oft eine Fassung aufheben.
const GAP: u64 = 300;

static LOCK: Mutex<()> = Mutex::new(());

fn name_of(p: &str) -> Result<String, String> {
    let n: String = p.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).take(60).collect();
    if n.is_empty() { Err("Projekt fehlt".into()) } else { Ok(n) }
}

fn key(name: &str) -> String {
    to_hex(&sha256(name.to_lowercase().as_bytes())[..10])
}

fn write(path: &str, b: &[u8]) -> Result<(), String> {
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, b).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| format!("Schreiben: {e}"))
}

fn img_ok(n: &str) -> bool {
    let (a, b) = n.split_once('.').unwrap_or(("", ""));
    a.len() == 16 && a.bytes().all(|c| c.is_ascii_hexdigit()) && matches!(b, "webp" | "jpg" | "png")
}

/// Ein Bild zum Entwurf ablegen. Zurück kommt sein Name.
fn put_img_at(dir: &str, project: &str, b: &[u8]) -> Result<String, String> {
    let ext = match crate::thumbs::sniff(b) {
        Some("image/webp") => "webp",
        Some("image/jpeg") => "jpg",
        Some("image/png") => "png",
        _ => return Err("Das ist kein Bild, das hier geht (WebP, JPEG oder PNG)".into()),
    };
    if b.len() > IMG_MAX {
        return Err("Das Bild ist zu groß".into());
    }
    let d = format!("{dir}/{}.img", key(&name_of(project)?));
    std::fs::create_dir_all(&d).map_err(|e| format!("Schreiben: {e}"))?;
    let n = format!("{}.{ext}", to_hex(&sha256(b)[..8]));
    write(&format!("{d}/{n}"), b)?;
    Ok(n)
}

pub fn put_img(project: &str, b: &[u8]) -> Result<String, String> {
    put_img_at(DIR, project, b).map(|n| format!("{{\"ok\":true,\"name\":{}}}", q(&n)))
}

pub fn img(project: &str, name: &str) -> Option<(Vec<u8>, &'static str)> {
    if !img_ok(name) {
        return None;
    }
    let b = std::fs::read(format!("{DIR}/{}.img/{name}", key(&name_of(project).ok()?))).ok()?;
    let t = crate::thumbs::sniff(&b)?;
    Some((b, t))
}

/// Der Text, wie er veröffentlicht wird: benutzte Bilder stehen am Ende als Verweis.
fn full(dir: &str, k: &str, text: &[u8]) -> Vec<u8> {
    let Ok(t) = std::str::from_utf8(text) else { return text.to_vec() };
    let (mut out, mut refs, mut done) = (String::with_capacity(t.len()), String::new(), std::collections::HashSet::new());
    let mut rest = t;
    while let Some(i) = rest.find("](bild:") {
        let after = &rest[i + 7..];
        let name = after.split(')').next().unwrap_or("");
        let data = (img_ok(name) && after.len() > name.len()).then(|| std::fs::read(format!("{dir}/{k}.img/{name}")).ok()).flatten();
        match data {
            Some(b) => {
                out.push_str(&rest[..i]);
                out.push_str(&format!("][{name}]"));
                rest = &after[name.len() + 1..];
                if done.insert(name.to_string()) {
                    refs.push_str(&format!("\n[{name}]: data:{};base64,{}", crate::thumbs::sniff(&b).unwrap_or("image/webp"), crate::lbcd::b64(&b)));
                }
            }
            None => {
                out.push_str(&rest[..i + 7]);
                rest = after;
            }
        }
    }
    if refs.is_empty() {
        return text.to_vec();
    }
    out.push_str(rest);
    format!("{}\n{refs}\n", out.trim_end()).into_bytes()
}

/// Frühere Fassungen, neueste zuerst.
fn revs(dir: &str, k: &str) -> Vec<(u64, u64)> {
    let mut v: Vec<(u64, u64)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().into_string().ok()?;
            let t = n.strip_prefix(k)?.strip_prefix('.')?.strip_suffix(".md")?.parse().ok()?;
            Some((t, e.metadata().ok()?.len()))
        })
        .collect();
    v.sort_unstable_by(|a, b| b.cmp(a));
    v
}

fn mtime(p: &str) -> u64 {
    std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0)
}

fn save_at(dir: &str, now: u64, project: &str, base: &str, force: bool, text: &[u8]) -> Result<(), String> {
    let name = name_of(project)?;
    if text.len() > MAX {
        return Err("Der Text ist zu groß (höchstens 8 MB)".into());
    }
    std::str::from_utf8(text).map_err(|_| "Das ist keine Textdatei (UTF-8)".to_string())?;
    let _ = std::fs::create_dir_all(dir);
    let k = key(&name);
    let path = format!("{dir}/{k}.md");
    if let Ok(old) = std::fs::read(&path) {
        if old == text {
            return Ok(());
        }
        if to_hex(&sha384(&old)) != base {
            return Err("Der Entwurf wurde woanders geändert".into());
        }
        let v = revs(dir, &k);
        let last = v.first().map(|x| x.0).unwrap_or(0);
        if !old.is_empty() && (force || now >= last + GAP) {
            write(&format!("{dir}/{k}.{}.md", now.max(last + 1)), &old)?;
            for (t, _) in v.iter().skip(KEEP - 1) {
                let _ = std::fs::remove_file(format!("{dir}/{k}.{t}.md"));
            }
        }
    } else if !base.is_empty() {
        return Err("Der Entwurf wurde woanders geändert".into());
    }
    write(&format!("{dir}/{k}.name"), name.as_bytes())?;
    write(&path, text)
}

pub fn save(project: &str, base: &str, force: bool, text: &[u8]) -> Result<String, String> {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    save_at(DIR, crate::stats::now(), project, base, force, text)?;
    one(project, false)
}

/// Ein Entwurf, auf Wunsch mit Text.
fn one(project: &str, text: bool) -> Result<String, String> {
    let name = name_of(project)?;
    let k = key(&name);
    let path = format!("{DIR}/{k}.md");
    let b = std::fs::read(&path).ok();
    let shown = std::fs::read_to_string(format!("{DIR}/{k}.name")).unwrap_or(name);
    let r: Vec<String> = revs(DIR, &k).iter().map(|(t, n)| format!("{{\"at\":{t},\"size\":{n}}}")).collect();
    let b2 = b.as_deref().unwrap_or(&[]);
    let f = full(DIR, &k, b2);
    Ok(format!(
        "{{\"ok\":true,\"project\":{},\"exists\":{},\"at\":{},\"size\":{},\"sha384\":{},\"full\":{},\"full_size\":{},\"sha256\":{},\"revs\":[{}]{}}}",
        q(&shown),
        b.is_some(),
        mtime(&path),
        b2.len(),
        q(&b.as_ref().map(|x| to_hex(&sha384(x))).unwrap_or_default()),
        q(&to_hex(&sha384(&f))),
        f.len(),
        q(&to_hex(&sha256(&f))),
        r.join(","),
        if text { format!(",\"text\":{}", q(&String::from_utf8_lossy(b2))) } else { String::new() }
    ))
}

pub fn get(project: &str) -> Result<String, String> {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    one(project, true)
}

pub fn revision(project: &str, at: u64) -> Result<String, String> {
    let k = key(&name_of(project)?);
    let t = std::fs::read_to_string(format!("{DIR}/{k}.{at}.md")).map_err(|_| "Diese Fassung gibt es nicht mehr".to_string())?;
    Ok(format!("{{\"ok\":true,\"text\":{}}}", q(&t)))
}

pub fn list() -> String {
    let mut v: Vec<(u64, String)> = std::fs::read_dir(DIR)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().into_string().ok()?;
            let k = n.strip_suffix(".name")?;
            let p = format!("{DIR}/{k}.md");
            let size = std::fs::metadata(&p).ok()?.len();
            let at = mtime(&p);
            Some((at, format!("{{\"project\":{},\"at\":{at},\"size\":{size}}}", q(&std::fs::read_to_string(e.path()).ok()?))))
        })
        .collect();
    v.sort_by(|a, b| b.cmp(a));
    format!("{{\"ok\":true,\"items\":[{}]}}", v.into_iter().map(|x| x.1).collect::<Vec<_>>().join(","))
}

/// Entwurf mit allen früheren Fassungen löschen.
pub fn del(project: &str) -> Result<String, String> {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let k = key(&name_of(project)?);
    for (t, _) in revs(DIR, &k) {
        let _ = std::fs::remove_file(format!("{DIR}/{k}.{t}.md"));
    }
    let _ = std::fs::remove_file(format!("{DIR}/{k}.md"));
    let _ = std::fs::remove_file(format!("{DIR}/{k}.name"));
    let _ = std::fs::remove_dir_all(format!("{DIR}/{k}.img"));
    Ok(list())
}

/// Den gespeicherten Stand zum Veröffentlichen bereitlegen. `sha` ist die SHA-256 dessen, was der Nutzer gerade sieht.
pub fn stage(project: &str, sha: &str) -> Result<String, String> {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let name = name_of(project)?;
    let b = std::fs::read(format!("{DIR}/{}.md", key(&name))).map_err(|_| "Es gibt keinen Entwurf".to_string())?;
    if b.iter().all(|c| c.is_ascii_whitespace()) {
        return Err("Der Entwurf ist leer".into());
    }
    let b = full(DIR, &key(&name), &b);
    if b.len() > MAX {
        return Err("Text und Bilder sind zusammen zu groß (höchstens 8 MB)".into());
    }
    if to_hex(&sha256(&b)) != sha {
        return Err("Der Entwurf wurde woanders geändert".into());
    }
    let d = crate::upload_run::Dirs::default();
    let _ = std::fs::create_dir_all(&d.uploads);
    // Kopien früherer Veröffentlichungen aufräumen, der Inhalt liegt dann schon als Stream auf dem Node
    let log = format!("{DIR}/staged.txt");
    let mut old: Vec<String> = std::fs::read_to_string(&log).unwrap_or_default().lines().map(String::from).collect();
    old.retain(|f| {
        let keep = crate::ytsync::waiting(f);
        if !keep {
            let _ = std::fs::remove_file(format!("{}/{f}", d.uploads));
        }
        keep
    });
    let slug = crate::publish::slug(&name);
    let want = if slug.is_empty() { "README.md".to_string() } else { format!("README-{slug}.md") };
    let file = crate::upload_run::free_name(&d.uploads, &want);
    old.push(file.clone());
    write(&log, (old.join("\n") + "\n").as_bytes())?;
    write(&format!("{}/{file}", d.uploads), &b)?;
    Ok(format!("{{\"ok\":true,\"file\":{},\"size\":{},\"sha\":{}}}", q(&file), b.len(), q(sha)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bilder_ans_ende() {
        let d = std::env::temp_dir().join(format!("readme-img-{}", std::process::id()));
        let d = d.to_str().unwrap();
        let png = [&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A][..], b"abc"].concat();
        let n = put_img_at(d, "Mein Tool", &png).unwrap();
        assert!(img_ok(&n) && n.ends_with(".png") && put_img_at(d, "x", b"<svg/>").is_err());
        let k = key("Mein Tool");
        let t = format!("A ![x](bild:{n}) und ![y](bild:{n}) ![z](bild:../../wallet.json) ![w](bild:0123456789abcdef.png) ende\n\n");
        let f = String::from_utf8(full(d, &k, t.as_bytes())).unwrap();
        assert_eq!(f, format!("A ![x][{n}] und ![y][{n}] ![z](bild:../../wallet.json) ![w](bild:0123456789abcdef.png) ende\n\n[{n}]: data:image/png;base64,iVBORw0KGgphYmM=\n"));
        assert_eq!(full(d, &k, b"ohne\n"), b"ohne\n");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn entwurf_mehrfach_aendern() {
        let d = std::env::temp_dir().join(format!("readme-{}", std::process::id()));
        let d = d.to_str().unwrap();
        let _ = std::fs::remove_dir_all(d);
        let h = |t: &str| to_hex(&sha384(t.as_bytes()));
        let k = key("Mein Tool");
        let cur = || std::fs::read_to_string(format!("{d}/{k}.md")).unwrap();
        save_at(d, 1000, "Mein Tool", "", false, b"eins").unwrap();
        save_at(d, 1010, " mein  tool ", &h("eins"), false, b"zwei").unwrap();
        // Kurz danach keine weitere Fassung, außer sie wird verlangt
        save_at(d, 1020, "Mein Tool", &h("zwei"), false, b"drei").unwrap();
        assert_eq!((cur().as_str(), revs(d, &k).len()), ("drei", 1));
        save_at(d, 1020, "Mein Tool", &h("drei"), true, "vier ä".as_bytes()).unwrap();
        assert_eq!(revs(d, &k), vec![(1020, 4), (1010, 4)]);
        // Anderer Stand geladen: nichts überschreiben
        assert!(save_at(d, 2000, "Mein Tool", &h("eins"), false, b"x").is_err() && save_at(d, 2000, "Mein Tool", "", false, b"x").is_err());
        assert_eq!(cur(), "vier ä");
        assert!(save_at(d, 1, "\n", "", false, b"x").is_err() && save_at(d, 1, "b", "", false, &[0xff, 0xfe]).is_err());
        let mut t = "vier ä".to_string();
        for i in 0..40 {
            let n = format!("n{i}");
            save_at(d, 3000 + i, "Mein Tool", &h(&t), true, n.as_bytes()).unwrap();
            t = n;
        }
        assert_eq!(revs(d, &k).len(), KEEP);
        let _ = std::fs::remove_dir_all(d);
    }
}
