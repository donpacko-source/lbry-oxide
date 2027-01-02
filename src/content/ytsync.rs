//! Eigene YouTube-Videos aus dem Google-Export (Takeout) übernehmen. Der Browser liest die ZIP-Datei auf dem Gerät und schickt nur
//! die ausgewählten Videos in Stücken. Der Node bereitet sie vor und veröffentlicht sie der Reihe nach über das normale Veröffentlichen.
//! Das Wallet-Passwort liegt nur während eines Laufs im Speicher, nie auf der Platte. Ohne Lauf wird nichts ausgegeben.
//! Dieselbe Warteschlange veröffentlicht auch Software-Releases (siehe relbatch.rs, Kennung beginnt mit `rel-`) und ganze Ordner
//! (`ord-`): Ein Lauf bearbeitet immer nur eine Art.
//! Stand in `ytsync.tsv`, damit nach Neustart oder Abbruch weitergemacht werden kann.

use std::io::{Seek, SeekFrom, Write};
use std::sync::Mutex;
use std::time::Duration;

const FILE: &str = "ytsync.tsv";
pub const CHUNK_MAX: usize = 8 * 1024 * 1024;
const MAX_ITEMS: usize = 5000;
/// Nach einem unklaren Sendefehler so lange nicht erneut senden: bis dahin steht ein gesendeter Eintrag im Netz und fällt auf.
const UNCLEAR: u64 = 1800;
/// So lange auf bestätigtes Guthaben warten, danach anhalten.
const FUNDS_WAIT: u64 = 5400;
/// Ohne neue Arbeit (Seite geschlossen) endet der Lauf, damit das Passwort nicht liegen bleibt.
const IDLE_END: u64 = 1800;

#[derive(Clone, Default, Debug, PartialEq)]
struct Item {
    id: String,
    title: String,
    desc: String,
    tags: String,
    lang: String,
    file: String,
    size: u64,
    /// "neu" (Datei fehlt noch), "holen" (von GitHub laden), "da", "bereit", "fertig", "fehler"
    state: String,
    sd: String,
    thumb: String,
    claim: String,
    err: String,
    /// Zeit des letzten Sendeversuchs mit unklarem Ausgang, sonst 0
    tried: u64,
    cost: u64,
    w: u32,
    h: u32,
    dur: u32,
    /// Ursprüngliches YouTube-Datum, wenn es übernommen werden soll, sonst 0
    date: u64,
    /// Lizenz (Kürzel). Quelle bei GitHub (oder `LOCAL`) und die dort genannte SHA-256
    lic: String,
    url: String,
    sha: String,
}

struct Run {
    /// "yt", "rel" oder "ord"
    kind: &'static str,
    pw: String,
    channel: String,
    bid: String,
    base: String,
    limit: u64,
    spent: u64,
}

#[derive(Default)]
struct S {
    loaded: bool,
    items: Vec<Item>,
    run: Option<Run>,
    msg: String,
    stop: bool,
    /// Der Faden des letzten Laufs arbeitet noch
    busy: bool,
    last: u64,
}

static ST: Mutex<Option<S>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut S) -> T) -> T {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.get_or_insert_with(S::default);
    if !s.loaded {
        s.loaded = true;
        s.items = std::fs::read_to_string(FILE).unwrap_or_default().lines().filter_map(from_line).collect();
    }
    f(s)
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n").replace('\r', "")
}

fn unesc(s: &str) -> String {
    let (mut o, mut it) = (String::new(), s.chars());
    while let Some(c) = it.next() {
        match c {
            '\\' => match it.next() {
                Some('t') => o.push('\t'),
                Some('n') => o.push('\n'),
                Some(x) => o.push(x),
                None => {}
            },
            c => o.push(c),
        }
    }
    o
}

fn to_line(i: &Item) -> String {
    [
        i.id.clone(), esc(&i.title), esc(&i.desc), esc(&i.tags), esc(&i.lang), esc(&i.file), i.size.to_string(), i.state.clone(), i.sd.clone(),
        esc(&i.thumb), i.claim.clone(), esc(&i.err), i.tried.to_string(), i.cost.to_string(), i.w.to_string(), i.h.to_string(), i.dur.to_string(), i.date.to_string(),
        esc(&i.lic), esc(&i.url), i.sha.clone(),
    ]
    .join("\t")
}

fn from_line(l: &str) -> Option<Item> {
    let f: Vec<&str> = l.split('\t').collect();
    if !(17..=21).contains(&f.len()) || !id_ok(f[0]) {
        return None;
    }
    Some(Item {
        id: f[0].into(), title: unesc(f[1]), desc: unesc(f[2]), tags: unesc(f[3]), lang: unesc(f[4]), file: unesc(f[5]), size: f[6].parse().ok()?,
        state: f[7].into(), sd: f[8].into(), thumb: unesc(f[9]), claim: f[10].into(), err: unesc(f[11]), tried: f[12].parse().unwrap_or(0),
        cost: f[13].parse().unwrap_or(0), w: f[14].parse().unwrap_or(0), h: f[15].parse().unwrap_or(0), dur: f[16].parse().unwrap_or(0),
        date: f.get(17).and_then(|v| v.parse().ok()).unwrap_or(0),
        lic: f.get(18).map(|v| unesc(v)).unwrap_or_default(), url: f.get(19).map(|v| unesc(v)).unwrap_or_default(), sha: f.get(20).map(|v| v.to_string()).unwrap_or_default(),
    })
}

fn save(s: &S) -> Result<(), String> {
    let t: String = s.items.iter().map(|i| to_line(i) + "\n").collect();
    let tmp = format!("{FILE}.tmp");
    std::fs::write(&tmp, t).and_then(|_| std::fs::rename(&tmp, FILE)).map_err(|e| format!("Liste schreiben: {e}"))
}

/// Eintrag ändern und sofort speichern. Fehlt er (inzwischen entfernt), passiert nichts.
fn edit(id: &str, f: impl FnOnce(&mut Item)) -> Result<(), String> {
    with(|s| {
        if let Some(i) = s.items.iter_mut().find(|i| i.id == id) {
            f(i);
        }
        save(s)
    })
}

fn id_ok(id: &str) -> bool {
    (4..=40).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Steht in `url`, wenn eine Ordner-Datei schon auf dem Node lag: Sie gehört dem Nutzer und wird nie verändert oder gelöscht.
const LOCAL: &str = "lokal";

/// Art eines Eintrags aus seiner Kennung.
pub fn kind(id: &str) -> &'static str {
    if id.starts_with("rel-") {
        "rel"
    } else if id.starts_with("ord-") {
        "ord"
    } else {
        "yt"
    }
}

fn is_rel(id: &str) -> bool {
    kind(id) == "rel"
}

fn users_file(i: &Item) -> bool {
    i.url == LOCAL || (is_rel(&i.id) && i.url.is_empty())
}

/// Wartet noch ein Eintrag auf diese Datei?
pub fn waiting(file: &str) -> bool {
    with(|s| s.items.iter().any(|i| i.file == file && i.state != "fertig"))
}

fn path_of(file: &str) -> String {
    format!("{}/{file}", crate::upload_run::Dirs::default().uploads)
}

fn cut(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let t: String = s.chars().take(max - 1).collect();
    t + "…"
}

fn file_name(title: &str, id: &str, ext: &str) -> String {
    let short: String = crate::publish::slug(title).chars().take(40).collect();
    format!("{}-{id}.{ext}", short.trim_matches('-'))
}

/// Fortschritt des laufenden Downloads von GitHub: Kennung, Bytes
static PROG: Mutex<(String, u64)> = Mutex::new((String::new(), 0));

fn have(i: &Item) -> u64 {
    if i.state == "holen" {
        let p = PROG.lock().unwrap_or_else(|e| e.into_inner());
        return if p.0 == i.id { p.1 } else { 0 };
    }
    if i.state != "neu" {
        return i.size;
    }
    std::fs::metadata(path_of(&format!("{}.part", i.file))).map(|m| m.len()).unwrap_or(0)
}

/// Ursprüngliches Datum aus der Anfrage, 0 = keins oder unplausibel.
fn date_of(j: &crate::hub::Json) -> u64 {
    j.get("date").and_then(|x| x.as_f64()).filter(|v| *v >= 1_108_339_200.0 && *v <= crate::stats::now() as f64).unwrap_or(0.0) as u64
}

/// Video anmelden. Gibt zurück, wie viel davon schon da ist, damit der Browser dort weitermacht.
pub fn add(body: &str) -> Result<String, String> {
    let j = crate::hub::parse_json(body).map_err(|_| "Anfrage nicht lesbar".to_string())?;
    let g = |k: &str| j.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let id = g("id");
    if !id_ok(&id) || is_rel(&id) {
        return Err("Kennung ungültig".into());
    }
    let size = j.get("size").and_then(|x| x.as_f64()).filter(|v| *v >= 1.0 && *v < 9e15).ok_or("Die Datei ist leer")? as u64;
    if size > crate::upload_run::part_bytes().min(crate::upload_run::max_upload_bytes()) {
        return Err("Das Video ist zu groß für die Übernahme. Lade es einzeln unter „Hochladen“ hoch.".into());
    }
    let ext = g("ext").to_ascii_lowercase();
    if ext.is_empty() || ext.len() > 12 || !ext.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err("Dateiendung ungültig".into());
    }
    let title = cut(&g("title"), crate::publish::TITLE_MAX);
    if title.is_empty() {
        return Err("Titel fehlt".into());
    }
    let date = date_of(&j);
    let known = with(|s| s.items.iter().find(|i| i.id == id).cloned());
    if let Some(i) = known.as_ref().filter(|i| i.size == size || i.state != "neu") {
        // Das Häkchen fürs Datum gilt auch für schon angemeldete, noch nicht veröffentlichte Videos
        if i.state != "fertig" && i.date != date {
            edit(&id, |x| x.date = date)?;
        }
        return Ok(format!("{{\"ok\":true,\"state\":{},\"have\":{}}}", crate::stats::json_str(&i.state), have(i)));
    }
    let _ = std::fs::create_dir_all(crate::upload_run::Dirs::default().uploads);
    // Alles noch Fehlende muss passen, und beim Vorbereiten liegt ein Video kurz doppelt: als Datei und als Blobs
    let open: u64 = with(|s| s.items.iter().filter(|i| i.state == "neu" && i.id != id).map(|i| i.size - have(i).min(i.size)).sum());
    if crate::studio::free_space().map(|f| f < open + size * 2 + 500_000_000).unwrap_or(false) {
        return Err("Zu wenig freier Speicherplatz auf dem Node".into());
    }
    // Dateien aus einem Ordner behalten ihren Namen, er steht später im Eintrag
    let file = if kind(&id) == "ord" {
        let n = crate::upload_run::safe_upload_name(&g("name"))?;
        let dir = crate::upload_run::Dirs::default().uploads;
        if with(|s| s.items.iter().any(|i| i.file == n && i.id != id && i.state != "fertig")) {
            crate::upload_run::safe_upload_name(&format!("{}-{n}", &id[4..]))?
        } else {
            crate::upload_run::free_name(&dir, &n)
        }
    } else {
        file_name(&title, &id, &ext)
    };
    let lic = g("lic");
    if !lic_ok(&lic) {
        return Err("Lizenz ungültig".into());
    }
    let i = Item {
        file,
        lic,
        id: id.clone(),
        title,
        desc: cut(&g("desc"), crate::publish::DESC_MAX),
        tags: g("tags"),
        lang: Some(g("lang")).filter(|l| crate::publish::lang_num(l).is_some()).unwrap_or_default(),
        size,
        date,
        state: "neu".into(),
        ..Item::default()
    };
    with(|s| {
        s.items.retain(|x| x.id != id);
        if s.items.len() >= MAX_ITEMS {
            return Err("Die Liste ist voll".to_string());
        }
        s.items.push(i);
        s.last = crate::stats::now();
        save(s)
    })?;
    Ok("{\"ok\":true,\"state\":\"neu\",\"have\":0}".into())
}

fn lic_ok(l: &str) -> bool {
    l.len() <= 40 && l.bytes().all(|b| b.is_ascii_alphanumeric() || b"-.+".contains(&b))
}

/// Platzhalter in der Beschreibung, den `prepare` durch die echte SHA-256 der Datei ersetzt.
fn sha_mark() -> String {
    format!("SHA-256: {}", "0".repeat(64))
}

/// Dateien eines Software-Releases (`rel-`) oder Ordner-Dateien, die schon auf dem Node liegen (`ord-`), anmelden. Jede liegt entweder schon im Upload-Ordner (`file`) oder kommt von GitHub (`url`).
/// Alles oder nichts: Passt eine Datei nicht, wird keine angemeldet. `agent`: Die Anfrage kommt von einer KI mit dem Recht „Vorbereiten“.
pub fn add_release(body: &str, agent: bool) -> Result<(), String> {
    let j = crate::hub::parse_json(body).map_err(|_| "Anfrage nicht lesbar".to_string())?;
    let Some(crate::hub::Json::Arr(l)) = j.get("items") else { return Err("Anfrage nicht lesbar".into()) };
    let d = crate::upload_run::Dirs::default();
    let mut new: Vec<Item> = Vec::new();
    let mut load = 0u64;
    for x in l.iter().take(500) {
        let g = |k: &str| x.get(k).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        let (id, url, raw) = (g("id"), g("url"), g("file"));
        let ord = kind(&id) == "ord";
        if !id_ok(&id) || kind(&id) == "yt" || (ord && (agent || !url.is_empty())) {
            return Err("Kennung ungültig".into());
        }
        let name = crate::upload_run::safe_upload_name(&raw)?;
        let sha = g("sha").to_ascii_lowercase();
        if !sha.is_empty() && (sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit())) {
            return Err("Prüfsumme ungültig".into());
        }
        let lic = g("lic");
        if !lic_ok(&lic) {
            return Err("Lizenz ungültig".into());
        }
        let size = if url.is_empty() {
            std::fs::metadata(path_of(&name)).map_err(|_| format!("Datei nicht gefunden: {name}"))?.len()
        } else {
            crate::relbatch::url_ok(&url).then_some(()).ok_or("Adresse nicht erlaubt")?;
            x.get("size").and_then(|v| v.as_f64()).unwrap_or(0.0) as u64
        };
        if size == 0 || size > crate::upload_run::part_bytes().min(crate::upload_run::max_upload_bytes()) {
            return Err(format!("{name}: Größe nicht erlaubt"));
        }
        let (title, desc) = (g("title"), g("desc"));
        if title.is_empty() || title.chars().count() > crate::publish::TITLE_MAX || desc.chars().count() > crate::publish::DESC_MAX {
            return Err(format!("{name}: Titel fehlt oder Text zu lang"));
        }
        let taken = |n: &str| new.iter().any(|i| i.file == n) || with(|s| s.items.iter().any(|i| i.file == n && i.id != id && i.state != "fertig"));
        let file = if url.is_empty() {
            name
        } else {
            load += size;
            let n = crate::upload_run::free_name(&d.uploads, &name);
            if taken(&n) {
                return Err(format!("{n} ist schon in der Liste"));
            }
            n
        };
        let lang = Some(g("lang")).filter(|l| crate::publish::lang_num(l).is_some()).unwrap_or_default();
        let state = if url.is_empty() { "da" } else { "holen" }.into();
        new.push(Item { id, title, desc, tags: g("tags"), file, size, state, lic, lang, date: date_of(x), url: if ord { LOCAL.into() } else { url }, sha, ..Item::default() });
    }
    if new.is_empty() {
        return Err("Keine Datei ausgewählt".into());
    }
    if crate::studio::free_space().map(|f| f < load * 2 + 500_000_000).unwrap_or(false) {
        return Err("Zu wenig freier Speicherplatz auf dem Node".into());
    }
    let _ = std::fs::create_dir_all(&d.uploads);
    with(|s| {
        // Ein Lauf veröffentlicht mit dem Passwort des Menschen, was in der Liste steht. Dann kommt von einer KI nichts dazu
        if agent && (s.run.is_some() || s.busy) {
            return Err("Gerade läuft eine Veröffentlichung. Versuche es danach noch einmal.".to_string());
        }
        // Was schon in Arbeit oder fertig ist, bleibt unangetastet
        new.retain(|n| !s.items.iter().any(|i| i.id == n.id && (i.state == "bereit" || i.state == "fertig" || i.tried > 0)));
        s.items.retain(|i| !new.iter().any(|n| n.id == i.id));
        if s.items.len() + new.len() > MAX_ITEMS {
            return Err("Die Liste ist voll".to_string());
        }
        s.items.append(&mut new);
        s.last = crate::stats::now();
        save(s)
    })
}

/// Datei von GitHub holen. Erst unter einem Zwischennamen, umbenannt wird nach der Prüfung.
fn load(i: &Item) -> Result<(), String> {
    let part = path_of(&format!("{}.part", i.file));
    *PROG.lock().unwrap_or_else(|e| e.into_inner()) = (i.id.clone(), 0);
    let r = crate::ffsetup::fetch_url(&i.url, i.size, &i.sha, std::path::Path::new(&part), &mut |n| {
        PROG.lock().unwrap_or_else(|e| e.into_inner()).1 += n;
    });
    if let Err(e) = r {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    std::fs::rename(&part, path_of(&i.file)).map_err(|e| format!("Umbenennen: {e}"))?;
    edit(&i.id, |x| x.state = "da".into())
}

fn sha256_of(path: &str) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut f = std::fs::File::open(path).map_err(|e| format!("Datei lesen: {e}"))?;
    let (mut h, mut b) = (Sha256::new(), vec![0u8; 128 * 1024]);
    loop {
        match f.read(&mut b).map_err(|e| format!("Datei lesen: {e}"))? {
            0 => return Ok(hex::encode(h.finalize())),
            n => h.update(&b[..n]),
        }
    }
}

/// Stück einer Videodatei anhängen. Passt `off` nicht zum Stand, wird nichts geschrieben und der Stand gemeldet.
pub fn chunk(id: &str, off: u64, data: &[u8]) -> Result<String, String> {
    static ONE: Mutex<()> = Mutex::new(());
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let i = with(|s| {
        s.last = crate::stats::now();
        s.items.iter().find(|i| i.id == id).cloned()
    })
    .ok_or("Dieses Video ist nicht angemeldet")?;
    let mut now = have(&i);
    if i.state == "neu" && off == now {
        if now + data.len() as u64 > i.size {
            return Err("Mehr Daten als angekündigt".into());
        }
        let part = path_of(&format!("{}.part", i.file));
        let mut f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&part).map_err(|e| format!("Datei anlegen: {e}"))?;
        let r = f.seek(SeekFrom::Start(off)).and_then(|_| f.write_all(data));
        if let Err(e) = r {
            let _ = f.set_len(off);
            return Err(format!("Schreiben (Platte voll?): {e}"));
        }
        now += data.len() as u64;
        if now == i.size {
            f.sync_all().map_err(|e| format!("Schreiben: {e}"))?;
            drop(f);
            std::fs::rename(&part, path_of(&i.file)).map_err(|e| format!("Umbenennen: {e}"))?;
            edit(id, |x| x.state = "da".into())?;
        }
    }
    Ok(format!("{{\"ok\":true,\"have\":{now},\"size\":{}}}", i.size))
}

/// Lauf starten: Passwort sofort prüfen, dann im Hintergrund abarbeiten.
pub fn start(body: &str) -> Result<(), String> {
    let j = crate::hub::parse_json(body).map_err(|_| "Anfrage nicht lesbar".to_string())?;
    let g = |k: &str| j.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let kind = match g("kind").as_str() {
        "rel" => "rel",
        "ord" => "ord",
        _ => "yt",
    };
    let run = Run { kind, pw: g("pw"), channel: g("channel"), bid: g("bid"), base: g("base"), limit: crate::tx::parse_lbc(&g("limit"))?, spent: 0 };
    if with(|s| s.run.is_some() || s.busy) {
        return Err("Die Übernahme läuft schon".into());
    }
    if crate::wallet_run::parse_bid(&run.bid)? > run.limit {
        return Err("Der Höchstbetrag ist kleiner als der Einsatz für einen Eintrag".into());
    }
    crate::wallet_run::channel_rec(&run.channel)?;
    crate::vault::wipe_string(crate::wallet_run::check_password(&run.pw)?);
    with(|s| {
        if s.run.is_some() || s.busy {
            return Err("Die Übernahme läuft schon".to_string());
        }
        s.run = Some(run);
        s.busy = true;
        s.stop = false;
        s.msg.clear();
        s.last = crate::stats::now();
        Ok(())
    })?;
    crate::thr::spawn(|| {
        let _ = std::panic::catch_unwind(work);
        with(|s| s.busy = false);
        finish("");
    });
    Ok(())
}

/// Name und Seite zur Lizenz: die Kürzel des normalen Formulars (by, cc0, …) oder SPDX. Zu unbekannten Kürzeln gibt es keine Seite.
fn lic_of(l: &str) -> (String, String) {
    if let Some((n, u)) = crate::publish::license_info(l) {
        return (n.into(), u.into());
    }
    const KNOWN: [&str; 14] = ["MIT", "Apache-2.0", "GPL-2.0-only", "GPL-3.0-only", "GPL-3.0-or-later", "LGPL-3.0-only", "AGPL-3.0-only", "BSD-2-Clause", "BSD-3-Clause", "MPL-2.0", "ISC", "Unlicense", "Zlib", "0BSD"];
    (l.into(), if KNOWN.contains(&l) { format!("https://spdx.org/licenses/{l}.html") } else { String::new() })
}

/// Gebühr für ein Video: derselbe Bauweg wie beim Veröffentlichen, nur mit Platzhaltern für die noch unbekannten Hashes
/// und einer einzigen gedachten Münze (so ist es nach dem ersten Video auch, das Wechselgeld ist eine Münze).
fn fee_of(rate: u64, script: &[u8], i: &Item) -> Result<u64, String> {
    let coin = crate::tx::Coin { txid: "0".repeat(64), vout: 0, value: 100_000_000_000, script: script.to_vec(), chain: 0, index: 0 };
    let ctx = crate::hub::SpendContext { server: String::new(), coins: vec![coin], change_address: String::new(), change_script: script.to_vec(), rate, fee_source: "" };
    let (mt, _) = crate::publish::media_type(&i.file);
    let extra = crate::publish::Extra { languages: if i.lang.is_empty() { vec![] } else { vec![i.lang.clone()] }, width: 1920, height: 1080, duration: 600, license: lic_of(&i.lic).0, license_url: lic_of(&i.lic).1, ..Default::default() };
    let m = crate::publish::stream_message_ex(
        &crate::publish::Source { file_hash: &[1; 48], sd_hash: &[1; 48], file_name: &i.file, size: i.size, media_type: &mt },
        &crate::publish::Meta { title: &i.title, description: &i.desc, thumbnail_url: &i.thumb, tags: crate::publish::parse_tags(&i.tags) },
        crate::stats::now(),
        &extra,
    )?;
    let slug = crate::publish::slug(&i.title);
    crate::wallet_run::pub_draft(&ctx, if slug.is_empty() { "video" } else { &slug }, &m, crate::channel::MIN_BID).map(|d| d.fee)
}

/// Netzwerkgebühr je Video und das ausgebbare Guthaben. Sendet nichts und braucht kein Passwort.
pub fn cost(body: &str) -> Result<String, String> {
    let j = crate::hub::parse_json(body).map_err(|_| "Anfrage nicht lesbar".to_string())?;
    let base = j.get("base").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let Some(crate::hub::Json::Arr(l)) = j.get("items") else { return Err("Anfrage nicht lesbar".into()) };
    let ctx = crate::hub::spend_context(&crate::wallet_run::xpub_of_wallet()?)?;
    let mut fees = Vec::new();
    for x in l.iter().take(MAX_ITEMS) {
        let g = |k: &str| x.get(k).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        let id = g("id");
        if !id_ok(&id) {
            continue;
        }
        let title = cut(&g("title"), crate::publish::TITLE_MAX);
        let i = Item {
            file: file_name(&title, &id, &g("ext")),
            desc: cut(&g("desc"), crate::publish::DESC_MAX),
            tags: g("tags"),
            lic: g("lic"),
            lang: Some(g("lang")).filter(|l| crate::publish::lang_num(l).is_some()).unwrap_or_default(),
            size: x.get("size").and_then(|v| v.as_f64()).unwrap_or(1.0) as u64,
            thumb: if base.is_empty() || kind(&id) != "yt" { String::new() } else { format!("{base}/t/{}.jpg", "0".repeat(32)) },
            title,
            ..Item::default()
        };
        fees.push(format!("{}:{}", crate::stats::json_str(&id), fee_of(ctx.rate, &ctx.change_script, &i)?));
    }
    let have: u64 = ctx.coins.iter().map(|c| c.value).sum();
    Ok(format!("{{\"ok\":true,\"balance\":{have},\"fees\":{{{}}}}}", fees.join(",")))
}

fn finish(msg: &str) {
    with(|s| {
        if let Some(r) = s.run.take() {
            crate::vault::wipe_string(r.pw);
        }
        if !msg.is_empty() {
            s.msg = msg.to_string();
        }
    });
}

pub fn stop() {
    with(|s| s.stop = true);
}

/// Eintrag aus der Liste nehmen (samt noch nicht veröffentlichter Datei) oder erneut versuchen.
pub fn change(id: &str, retry: bool) -> Result<(), String> {
    let i = with(|s| s.items.iter().find(|i| i.id == id).cloned()).ok_or("Eintrag nicht gefunden")?;
    if retry {
        let st = if !i.sd.is_empty() { "bereit" } else if std::path::Path::new(&path_of(&i.file)).is_file() { "da" } else if users_file(&i) { "da" } else if !i.url.is_empty() { "holen" } else { "neu" };
        return edit(id, |x| {
            if x.state == "fehler" {
                x.state = st.into();
                x.err.clear();
            }
        });
    }
    if with(|s| s.busy) {
        return Err("Halte die Übernahme zuerst an".into());
    }
    if i.state != "fertig" {
        // Bei unklarem Ausgang bleiben die Blobs liegen, das Video könnte schon veröffentlicht sein
        if !i.sd.is_empty() && i.tried == 0 {
            let _ = crate::upload_run::discard(&i.sd);
        }
        // Eine Datei, die der Nutzer selbst hochgeladen hat, gehört ihm und bleibt liegen
        if !users_file(&i) {
            let _ = std::fs::remove_file(path_of(&i.file));
        }
        let _ = std::fs::remove_file(path_of(&format!("{}.part", i.file)));
    }
    with(|s| {
        s.items.retain(|x| x.id != id);
        save(s)
    })
}

/// Stand für die Oberfläche, immer nur eine Art. `other` = es läuft gerade eine andere.
pub fn json(k: &str) -> String {
    use crate::stats::json_str as q;
    with(|s| {
        let mine = s.run.as_ref().map(|r| r.kind == k).unwrap_or(true);
        let on = s.run.is_some() || s.busy;
        let items: Vec<String> = s
            .items
            .iter()
            .filter(|i| kind(&i.id) == k)
            .map(|i| format!("{{\"id\":{},\"title\":{},\"size\":{},\"have\":{},\"state\":{},\"claim\":{},\"err\":{},\"cost\":{}}}", q(&i.id), q(&i.title), i.size, have(i), q(&i.state), q(&i.claim), q(&i.err), i.cost))
            .collect();
        let (spent, limit) = s.run.as_ref().map(|r| (r.spent, r.limit)).unwrap_or((0, 0));
        format!("{{\"ok\":true,\"other\":{},\"on\":{},\"stopping\":{},\"msg\":{},\"spent\":{spent},\"limit\":{limit},\"items\":[{}]}}", on && !mine, on && mine, s.stop && s.busy, q(&s.msg), items.join(","))
    })
}

/// SD-Hashes aller Einträge der Warteschlangen, auch der fertigen.
pub fn sds() -> Vec<String> {
    with(|s| s.items.iter().filter(|i| i.sd.len() == 96).map(|i| i.sd.to_ascii_lowercase()).collect())
}

/// Stand je Warteschlange für die Übersicht: `{"yt":{"n":..,"done":..,"fail":..,"on":..,"msg":..},"ord":..,"rel":..}`
pub fn counts_json() -> String {
    with(|s| {
        let run = s.run.as_ref().map(|r| r.kind);
        let one = |k: &str| {
            let v: Vec<&Item> = s.items.iter().filter(|i| kind(&i.id) == k).collect();
            let c = |st: &str| v.iter().filter(|i| i.state == st).count();
            let on = run == Some(k);
            format!("\"{k}\":{{\"n\":{},\"done\":{},\"fail\":{},\"on\":{on},\"msg\":{}}}", v.len(), c("fertig"), c("fehler"), crate::stats::json_str(if on { &s.msg } else { "" }))
        };
        format!("{{{},{},{}}}", one("yt"), one("ord"), one("rel"))
    })
}

/// Läuft gerade ein Auftrag? Er veröffentlicht mit dem Wallet, das beim Start aktiv war.
pub fn running() -> bool {
    with(|s| s.run.is_some() || s.busy)
}

/// Art des laufenden Auftrags.
pub fn run_kind() -> &'static str {
    with(|s| s.run.as_ref().map(|r| r.kind).unwrap_or("yt"))
}

// ------------------------------------------------------------------ Abarbeiten

#[derive(Debug, PartialEq)]
enum Out {
    Done { claim: String, cost: u64 },
    /// später noch einmal: Grund, Sekunden, liegt nicht am Video (Guthaben, Server)
    Wait(String, u64, bool),
    Fail(String),
    Halt(String),
}

/// Das normale Veröffentlichen, für Tests austauschbar.
trait Chain {
    /// Einsatz und Gebühr
    fn preview(&self, i: &Item, name: &str) -> Result<(u64, u64), String>;
    fn create(&self, i: &Item, name: &str, bid: u64, fee: u64) -> Result<String, String>;
}

struct Real {
    pw: String,
    channel: String,
    bid: String,
}

impl Drop for Real {
    fn drop(&mut self) {
        crate::vault::wipe_string(std::mem::take(&mut self.pw));
    }
}

impl Real {
    fn req<T>(&self, i: &Item, name: &str, f: impl FnOnce(&crate::wallet_run::PubReq) -> T) -> T {
        let extra = crate::publish::Extra { languages: if i.lang.is_empty() { vec![] } else { vec![i.lang.clone()] }, width: i.w, height: i.h, duration: i.dur, license: lic_of(&i.lic).0, license_url: lic_of(&i.lic).1, ..Default::default() };
        f(&crate::wallet_run::PubReq { sd_hash: &i.sd, channel: &self.channel, name, title: &i.title, desc: &i.desc, thumb: &i.thumb, tags: &i.tags, bid: &self.bid, release: 0, original: i.date, extra })
    }
}

impl Chain for Real {
    fn preview(&self, i: &Item, name: &str) -> Result<(u64, u64), String> {
        let t = self.req(i, name, crate::wallet_run::publish_preview)?;
        let j = crate::hub::parse_json(&t).map_err(|_| "Vorschau nicht lesbar".to_string())?;
        let n = |k: &str| j.get(k).and_then(|x| x.as_f64()).map(|v| v as u64);
        n("bid").zip(n("fee")).ok_or("Vorschau nicht lesbar".into())
    }
    fn create(&self, i: &Item, name: &str, bid: u64, fee: u64) -> Result<String, String> {
        let t = self.req(i, name, |r| crate::wallet_run::publish_create(&self.pw, r, bid, fee))?;
        // Ab hier ist gesendet: eine unlesbare Antwort darf nicht wie ein Fehlschlag aussehen
        Ok(crate::hub::parse_json(&t).ok().and_then(|j| j.get("claim_id").and_then(|x| x.as_str()).map(|x| x.to_string())).unwrap_or_default())
    }
}

/// Vorübergehendes: warten statt aufgeben. Alles andere entscheidet der Aufrufer.
fn soft(e: &str) -> Option<Out> {
    if e.contains("Guthaben reicht nicht") {
        return Some(Out::Wait("Wartet auf bestätigtes Guthaben. Nach jedem Eintrag dauert das etwa 3 Minuten.".into(), 45, true));
    }
    if e.contains("kein Wallet-Server erreichbar") {
        return Some(Out::Wait("Der Wallet-Server antwortet nicht, neuer Versuch folgt".into(), 60, true));
    }
    if e.contains("Es läuft schon") {
        return Some(Out::Wait("Wartet auf eine andere Zahlung".into(), 10, false));
    }
    if e.contains("seit der Vorschau geändert") {
        return Some(Out::Wait("Gebühr hat sich geändert, neuer Versuch".into(), 5, false));
    }
    None
}

/// Ein Video veröffentlichen. `mark` hält vor dem Senden fest, dass gesendet wird (true), und nimmt es zurück (false).
fn publish(c: &dyn Chain, i: &Item, left: u64, now: u64, mark: &dyn Fn(bool) -> Result<(), String>) -> Out {
    if i.tried > 0 && now < i.tried + UNCLEAR {
        return Out::Wait("Prüft, ob der Eintrag schon gesendet wurde".into(), 60, false);
    }
    let base = crate::publish::slug(&i.title);
    let base = if base.is_empty() { "video".to_string() } else { base };
    let taken = "gibt es schon einen Eintrag";
    let mut name = base.clone();
    let mut p = c.preview(i, &name);
    if i.tried == 0 && matches!(&p, Err(e) if e.contains(taken)) {
        name = format!("{base}-{}", i.id);
        p = c.preview(i, &name);
    }
    let (bid, fee) = match p {
        Ok(x) => x,
        Err(e) if e.contains("schon veröffentlicht") => return Out::Done { claim: String::new(), cost: 0 },
        Err(e) if e.contains(taken) => return Out::Fail("Unter diesem Namen gibt es schon einen Eintrag. Vermutlich ist die Datei schon veröffentlicht, sieh unter „Meine Inhalte“ nach.".into()),
        Err(e) => return soft(&e).unwrap_or(Out::Wait(e, 60, false)),
    };
    let cost = bid + fee;
    if cost > left {
        return Out::Halt("Dein Höchstbetrag ist erreicht. Zum Weitermachen starte neu.".into());
    }
    if let Err(e) = mark(true) {
        return Out::Halt(e);
    }
    match c.create(i, &name, bid, fee) {
        Ok(claim) => Out::Done { claim, cost },
        Err(e) => {
            // Diese Fehler entstehen sicher vor dem Senden
            let o = if e.contains("Passwort") || e.contains("Fehlversuche") { Some(Out::Halt(e.clone())) } else if e.contains("Wallet-Server") { None } else { soft(&e) };
            match o {
                Some(o) => mark(false).map(|_| o).unwrap_or_else(Out::Halt),
                _ => Out::Fail(format!("Unklar, ob gesendet wurde: {e}. „Nochmal“ prüft das zuerst.")),
            }
        }
    }
}

/// Datei in Blobs verwandeln, Maße lesen, Vorschaubild holen.
fn prepare(i: &Item, base: &str) -> Result<(), String> {
    if !std::path::Path::new(&path_of(&i.file)).is_file() {
        if is_rel(&i.id) || users_file(i) {
            // Eine ältere Fassung kann genauso heißen: nie nach dem Namen suchen, sondern neu laden
            if users_file(i) {
                return Err("Die Datei liegt nicht mehr auf dem Node. Lade sie noch einmal hoch.".into());
            }
            return edit(&i.id, |x| x.state = "holen".into());
        }
        // Abbruch zwischen Vorbereiten und Speichern: der Stream steht schon in der Liste
        let sd = crate::upload_run::sd_by_name(&i.file).ok_or("Die Datei fehlt. Wähle den Export noch einmal aus.")?;
        return edit(&i.id, |x| { x.sd = sd; x.state = "bereit".into() });
    }
    let rel = is_rel(&i.id);
    let mut desc = i.desc.clone();
    if rel {
        let sum = sha256_of(&path_of(&i.file))?;
        if !i.sha.is_empty() && i.sha != sum {
            return Err("Prüfsumme stimmt nicht, die Datei wird nicht benutzt".into());
        }
        desc = desc.replace(&sha_mark(), &format!("SHA-256: {sum}"));
    }
    let own = users_file(i);
    let (w, h, dur) = if rel { (0, 0, 0) } else { crate::studio::tidy(&i.file, !own) };
    let thumb = if rel { String::new() } else { thumb(i, base).unwrap_or_default() };
    let sd = loop {
        match crate::upload_run::prepare(&i.file, !own) {
            Ok(()) => {}
            Err(e) if e.contains("Es läuft schon") => {
                std::thread::sleep(Duration::from_secs(3));
                continue;
            }
            Err(e) => return Err(e),
        }
        break loop {
            std::thread::sleep(Duration::from_millis(500));
            if let Some(r) = crate::upload_run::job_result(&i.file) {
                break r?;
            }
        };
    };
    edit(&i.id, |x| {
        x.sd = sd;
        x.desc = desc;
        x.thumb = thumb;
        (x.w, x.h, x.dur) = (w, h, dur);
        x.state = "bereit".into();
    })
}

/// Vorschaubild: das eigene Bild von YouTube, sonst ein Bild aus dem Video. Ohne öffentliche Adresse gibt es keins.
fn thumb(i: &Item, base: &str) -> Option<String> {
    let base = base.trim_end_matches('/');
    if !base.starts_with("http") {
        return None;
    }
    let yt = kind(&i.id) == "yt" && i.id.len() == 11;
    let web = ["maxresdefault", "hqdefault"].iter().filter(|_| yt).find_map(|n| {
        let (b, _) = crate::thumbs::get(&format!("https://i.ytimg.com/vi/{}/{n}.jpg", i.id)).ok()?;
        crate::pubthumb::store(&b).ok()
    });
    let name = web.or_else(|| crate::pubthumb::store(&crate::studio::still(&i.file).ok()?).ok())?;
    Some(format!("{base}/t/{name}"))
}

fn work() {
    let (mut since, mut next, mut tries): (u64, u64, std::collections::HashMap<String, u32>) = (0, 0, Default::default());
    loop {
        let now = crate::stats::now();
        let (stop, items, last) = with(|s| {
            let k = s.run.as_ref().map(|r| r.kind);
            (s.stop, s.items.iter().filter(|i| Some(kind(&i.id)) == k).cloned().collect::<Vec<_>>(), s.last)
        });
        if stop {
            return finish("Angehalten");
        }
        let Some((chan, base, left)) = with(|s| s.run.as_ref().map(|r| (Real { pw: r.pw.clone(), channel: r.channel.clone(), bid: r.bid.clone() }, r.base.clone(), r.limit.saturating_sub(r.spent)))) else { return };
        let ready = |i: &&Item| i.state == "bereit";
        let clear = |i: &Item| i.tried == 0 || now >= i.tried + UNCLEAR;
        if let Some(i) = items.iter().filter(ready).find(|i| clear(i)).or(items.iter().find(ready)).filter(|_| now >= next) {
            let o = publish(&chan, i, left, now, &|on| edit(&i.id, |x| x.tried = if on { now } else { 0 }));
            with(|s| s.last = crate::stats::now());
            match o {
                Out::Done { claim, cost } => {
                    (since, next) = (0, 0);
                    with(|s| {
                        if let Some(r) = s.run.as_mut() {
                            r.spent += cost;
                        }
                        s.msg.clear();
                    });
                    if let Err(e) = edit(&i.id, |x| { x.state = "fertig".into(); x.claim = claim; x.cost = cost; x.tried = 0; x.err.clear() }) {
                        return finish(&e);
                    }
                }
                Out::Wait(m, secs, funds) => {
                    next = now + secs;
                    if funds {
                        since = if since == 0 { now } else { since };
                        if now - since > FUNDS_WAIT {
                            return finish(&if m.contains("Guthaben") { "Das Guthaben reicht nicht für den nächsten Eintrag".to_string() } else { m });
                        }
                    } else if secs >= 60 && clear(i) {
                        // unbekannter Fehler (meist Netz): fünfmal versuchen, dann dieses Video überspringen
                        let n = tries.entry(i.id.clone()).or_insert(0);
                        *n += 1;
                        if *n >= 5 {
                            tries.remove(&i.id);
                            next = 0;
                            let _ = edit(&i.id, |x| { x.state = "fehler".into(); x.err = m.clone() });
                        }
                    }
                    with(|s| s.msg = m);
                }
                Out::Fail(m) => {
                    let _ = edit(&i.id, |x| { x.state = "fehler".into(); x.err = m });
                }
                Out::Halt(m) => return finish(&m),
            }
            continue;
        }
        if let Some(i) = items.iter().find(|i| i.state == "da") {
            if let Err(e) = prepare(i, &base) {
                let _ = edit(&i.id, |x| { x.state = "fehler".into(); x.err = e });
            }
            with(|s| s.last = crate::stats::now());
            continue;
        }
        if let Some(i) = items.iter().find(|i| i.state == "holen") {
            if let Err(e) = load(i) {
                let _ = edit(&i.id, |x| { x.state = "fehler".into(); x.err = e });
            }
            with(|s| s.last = crate::stats::now());
            continue;
        }
        if !items.iter().any(|i| i.state == "bereit") {
            // kurz warten, falls der Browser gleich das nächste Video anmeldet
            if !items.iter().any(|i| i.state == "neu") && now > last + 20 {
                return finish("Fertig");
            }
            if now > last + IDLE_END {
                return finish("Es kamen keine Daten mehr an. Wähle den Export noch einmal aus, dann geht es dort weiter.");
            }
        }
        drop(chan);
        std::thread::sleep(Duration::from_secs(2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Fake {
        pre: RefCell<Vec<Result<(u64, u64), String>>>,
        cre: Result<String, String>,
        names: RefCell<Vec<String>>,
        sent: RefCell<u32>,
    }
    impl Chain for Fake {
        fn preview(&self, _: &Item, n: &str) -> Result<(u64, u64), String> {
            self.names.borrow_mut().push(n.into());
            self.pre.borrow_mut().remove(0)
        }
        fn create(&self, _: &Item, _: &str, _: u64, _: u64) -> Result<String, String> {
            *self.sent.borrow_mut() += 1;
            self.cre.clone()
        }
    }
    fn fake(pre: Vec<Result<(u64, u64), String>>, cre: Result<String, String>) -> Fake {
        Fake { pre: RefCell::new(pre), cre, names: RefCell::new(vec![]), sent: RefCell::new(0) }
    }
    fn item() -> Item {
        Item { id: "abcDEF12345".into(), title: "Mein Video!".into(), ..Default::default() }
    }
    fn go(f: &Fake, i: &Item, left: u64) -> (Out, Vec<bool>) {
        let m = RefCell::new(vec![]);
        let o = publish(f, i, left, 1_000_000, &|b| { m.borrow_mut().push(b); Ok(()) });
        (o, m.into_inner())
    }
    const TAKEN: &str = "Unter @a gibt es schon einen Eintrag mit dem Namen x";

    #[test]
    fn zeile_hin_und_zurueck() {
        let i = Item { desc: "Zeile 1\nZeile\t2 \\n Ende".into(), size: 5, state: "neu".into(), file: "a.mp4".into(), tried: 7, dur: 9, date: 1_600_000_000, ..item() };
        assert_eq!(from_line(&to_line(&i)), Some(i.clone()));
        // Zeilen aus m51 haben noch kein Datum
        let spalten = |n: usize| to_line(&i).split('\t').take(n).collect::<Vec<_>>().join("\t");
        assert_eq!(from_line(&spalten(17)), Some(Item { date: 0, ..i.clone() }));
        // Zeilen bis m68 haben noch keine Angaben zu Releases
        assert_eq!(from_line(&spalten(18)), Some(i.clone()));
        let r = Item { id: "rel-abc1".into(), lic: "MIT".into(), url: "https://github.com/a/b/releases/download/v1/x".into(), sha: "ab".repeat(32), ..i };
        assert_eq!(from_line(&to_line(&r)), Some(r));
        assert_eq!(from_line("kaputt\t1"), None);
        assert!(!id_ok("../../x") && !id_ok("a b c d") && id_ok("dQw4w9WgXcQ"));
        assert_eq!(cut("äöü", 3), "äöü");
        assert_eq!(cut("äöüß", 3), "äö…");
    }

    #[test]
    fn veroeffentlicht_und_zaehlt_kosten() {
        let f = fake(vec![Ok((100, 7))], Ok("c1".into()));
        assert_eq!(go(&f, &item(), 107), (Out::Done { claim: "c1".into(), cost: 107 }, vec![true]));
        assert_eq!(*f.names.borrow(), ["mein-video"]);
    }

    #[test]
    fn gebuehr_waechst_mit_dem_text() {
        let script = [&[0x76, 0xa9, 0x14][..], &[7; 20], &[0x88, 0xac]].concat();
        let i = Item { file: "mein-video-abcDEF12345.mp4".into(), size: 5_000_000, ..item() };
        let kurz = fee_of(50, &script, &i).unwrap();
        let lang = fee_of(50, &script, &Item { desc: "x".repeat(1000), ..i.clone() }).unwrap();
        // 1000 Zeichen mehr kosten 1000 Byte mal Gebührensatz, dazu wenige Byte für die Längenangaben
        assert!((50_000..50_500).contains(&(lang - kurz)), "{kurz} {lang}");
        assert_eq!(fee_of(100, &script, &i).unwrap(), kurz * 2);
        assert!(fee_of(0, &script, &i).is_err());
    }

    #[test]
    fn hoechstbetrag_wird_nie_ueberschritten() {
        let f = fake(vec![Ok((100, 7))], Ok("c1".into()));
        assert!(matches!(go(&f, &item(), 106).0, Out::Halt(_)));
        assert_eq!(*f.sent.borrow(), 0);
    }

    #[test]
    fn belegter_name_bekommt_die_kennung() {
        let f = fake(vec![Err(TAKEN.into()), Ok((1, 1))], Ok("c".into()));
        assert!(matches!(go(&f, &item(), 9).0, Out::Done { .. }));
        assert_eq!(f.names.borrow()[1], "mein-video-abcDEF12345");
    }

    #[test]
    fn unklarer_ausgang_sendet_nie_doppelt() {
        // Sendefehler: bleibt markiert und wird nicht von selbst wiederholt
        let f = fake(vec![Ok((1, 1))], Err("Zeitüberschreitung".into()));
        let (o, m) = go(&f, &item(), 9);
        assert!(matches!(o, Out::Fail(_)) && m == [true]);
        // „Nochmal“ kurz danach wartet, ohne überhaupt zu fragen
        let f = fake(vec![], Ok("c".into()));
        assert!(matches!(go(&f, &Item { tried: 1_000_000 - 60, ..item() }, 9).0, Out::Wait(..)));
        // Später: Name belegt heißt, es kam doch an. Kein Ausweichen auf einen anderen Namen.
        let f = fake(vec![Err(TAKEN.into())], Ok("c".into()));
        assert!(matches!(go(&f, &Item { tried: 1, ..item() }, 9).0, Out::Fail(_)));
        assert_eq!(*f.sent.borrow(), 0);
    }

    #[test]
    fn vorlaeufige_fehler_warten_und_nehmen_die_marke_zurueck() {
        let f = fake(vec![Err("Guthaben reicht nicht (Betrag plus Gebühr)".into())], Ok("c".into()));
        assert!(matches!(go(&f, &item(), 9).0, Out::Wait(_, _, true)));
        let hub = "kein Wallet-Server erreichbar: x";
        assert!(matches!(go(&fake(vec![Err(hub.into())], Ok("c".into())), &item(), 9).0, Out::Wait(_, _, true)));
        // derselbe Fehler beim Senden ist unklar und bleibt markiert
        assert!(matches!(go(&fake(vec![Ok((1, 1))], Err(hub.into())), &item(), 9), (Out::Fail(_), m) if m == [true]));
        let f = fake(vec![Ok((1, 1))], Err("Es läuft schon eine Zahlung".into()));
        let (o, m) = go(&f, &item(), 9);
        assert!(matches!(o, Out::Wait(_, _, false)) && m == [true, false]);
        let f = fake(vec![Ok((1, 1))], Err("Passwort falsch. Nächster Versuch in 2 s möglich".into()));
        assert!(matches!(go(&f, &item(), 9), (Out::Halt(_), m) if m == [true, false]));
    }

    /// Ganzer Weg eines Releases ohne Geld: von einem lokalen Server laden, prüfen, vorbereiten. Wechselt das Arbeitsverzeichnis, darum
    /// `#[ignore]`: `cargo test --lib release_weg -- --ignored --test-threads=1`.
    #[test]
    #[ignore]
    fn release_weg() {
        use std::io::Read;
        let dir = std::env::temp_dir().join(format!("lbry-rel-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("uploads")).unwrap();
        std::env::set_current_dir(&dir).unwrap();
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
        std::env::set_var("LBRY_GITHUB_TEST", &base);
        let data: Vec<u8> = (0..3_000_000u32).map(|x| (x * 7 % 251) as u8).collect();
        let d2 = data.clone();
        std::thread::spawn(move || for s in l.incoming() {
            let mut s = s.unwrap();
            let _ = s.read(&mut [0u8; 4096]);
            let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", d2.len()).as_bytes());
            let _ = s.write_all(&d2);
        });
        let sum = hex::encode(<sha2::Sha256 as sha2::Digest>::digest(&data));
        std::fs::write("uploads/lokal.deb", &data).unwrap();
        let it = |id: &str, file: &str, url: &str, sha: &str| format!("{{\"id\":\"{id}\",\"file\":\"{file}\",\"url\":\"{url}\",\"sha\":\"{sha}\",\"size\":3000000,\"title\":\"T {id}\",\"desc\":\"x\\n{}\",\"lic\":\"MIT\"}}", sha_mark());
        let u = format!("{base}/a.zip");
        // Alles oder nichts: eine fremde Adresse verhindert die ganze Anmeldung
        assert!(add_release(&format!("{{\"items\":[{},{}]}}", it("rel-1", "a.zip", &u, &sum), it("rel-2", "b.zip", "https://evil.example/b.zip", "")), false).is_err());
        assert!(with(|s| s.items.is_empty()));
        add_release(&format!("{{\"items\":[{},{},{}]}}", it("rel-1", "a.zip", &u, &sum), it("rel-2", "../../b.zip", &format!("{base}/b.zip"), &"0".repeat(64)), it("rel-3", "lokal.deb", "", "")), false).unwrap();
        let get = |id: &str| with(|s| s.items.iter().find(|i| i.id == id).cloned().unwrap());
        assert_eq!((get("rel-1").state.as_str(), get("rel-2").file.as_str(), get("rel-3").state.as_str()), ("holen", "b.zip", "da"));
        load(&get("rel-1")).unwrap();
        assert!(load(&get("rel-2")).unwrap_err().contains("Prüfsumme"));
        assert!(!std::path::Path::new("uploads/b.zip").exists() && !std::path::Path::new("uploads/b.zip.part").exists());
        for id in ["rel-1", "rel-3"] {
            prepare(&get(id), "").unwrap();
            let i = get(id);
            assert!(i.state == "bereit" && i.desc.ends_with(&sum) && i.sd.len() == 96, "{i:?}");
            assert_eq!(crate::upload_run::find_prepared(&i.sd).unwrap().size, 3_000_000);
        }
        // Von GitHub Geladenes wird aufgeräumt, eigene Dateien bleiben liegen
        assert!(!std::path::Path::new("uploads/a.zip").exists() && std::path::Path::new("uploads/lokal.deb").exists());
        change("rel-3", false).unwrap();
        assert!(std::path::Path::new("uploads/lokal.deb").exists());
        assert!(json("yt").contains("\"items\":[]") && json("ord").contains("\"items\":[]") && json("rel").contains("rel-1"));
        // Ordner: eine Datei liegt schon auf dem Node, zwei gleichnamige kommen vom Gerät
        std::fs::write("uploads/Brief.pdf", b"brief").unwrap();
        assert!(add_release("{\"items\":[{\"id\":\"ord-x\",\"file\":\"Brief.pdf\",\"url\":\"https://github.com/a/b/releases/download/v/x\",\"title\":\"t\"}]}", false).is_err());
        add_release("{\"items\":[{\"id\":\"ord-lok\",\"file\":\"Brief.pdf\",\"title\":\"Brief\",\"lic\":\"by-sa\",\"lang\":\"de\",\"date\":1600000000}]}", false).unwrap();
        // Eine KI darf nur Software vorbereiten, und während eines Laufs kommt von ihr nichts dazu
        let one = it("rel-4", "lokal.deb", "", "");
        assert!(add_release("{\"items\":[{\"id\":\"ord-x\",\"file\":\"Brief.pdf\",\"title\":\"t\"}]}", true).is_err());
        with(|s| s.busy = true);
        assert!(add_release(&format!("{{\"items\":[{one}]}}"), true).unwrap_err().contains("läuft"));
        with(|s| s.busy = false);
        for (id, text) in [("ord-aaa1", "eins"), ("ord-bbb2", "zwei")] {
            add(&format!("{{\"id\":\"{id}\",\"name\":\"Notiz.markdown\",\"ext\":\"markdown\",\"size\":4,\"title\":\"Notiz\",\"lic\":\"cc0\"}}")).unwrap();
            chunk(id, 0, text.as_bytes()).unwrap();
        }
        assert_eq!((get("ord-aaa1").file.as_str(), get("ord-bbb2").file.as_str()), ("Notiz.markdown", "bbb2-Notiz.markdown"));
        for id in ["ord-lok", "ord-aaa1", "ord-bbb2"] {
            prepare(&get(id), "").unwrap();
            assert!(get(id).state == "bereit" && get(id).sd.len() == 96, "{:?}", get(id));
        }
        assert!(std::fs::read("uploads/Brief.pdf").unwrap() == b"brief" && !std::path::Path::new("uploads/Notiz.markdown").exists());
        assert_eq!((get("ord-lok").date, get("ord-lok").lang.as_str(), lic_of("by-sa").0.as_str(), lic_of("MIT").1.as_str()), (1_600_000_000, "de", "Creative Commons Attribution-ShareAlike 4.0 International", "https://spdx.org/licenses/MIT.html"));
        change("ord-lok", false).unwrap();
        assert!(std::path::Path::new("uploads/Brief.pdf").exists());
        let f = fake(vec![Ok((100, 7))], Ok("c9".into()));
        assert_eq!(go(&f, &get("rel-1"), 200).0, Out::Done { claim: "c9".into(), cost: 107 });
        let _ = std::fs::remove_dir_all(&dir);
    }
}
