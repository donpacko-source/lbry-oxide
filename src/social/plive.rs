//! Eigene Live-Streams über iroh (Stufe 1: ein Sender, direkte Zuschauer).
//!
//! Der Sender nimmt im Browser Kamera oder Bildschirm auf (MediaRecorder, WebM) und gibt die Aufnahme in Stücken
//! von etwa 2 Sekunden an seinen Node ab. Der Node hängt an jedes Stück eine Signatur mit einem Sitzungsschlüssel
//! (ed25519). Den Sitzungsschlüssel hat der Kanal beim Start einmal signiert (Wallet, `sign_data`); daran erkennt
//! jeder Zuschauer, dass der Stream zum Kanal gehört. Danach braucht jedes Stück keine Wallet mehr.
//!
//! Auffindbar: Der Start wird als Zeile `{"live":1,…}` im Gossip-Thema des Kanals angekündigt und alle 20 Sekunden
//! wiederholt; das Ende ist mit dem Sitzungsschlüssel signiert. Die Stücke liegen nur im Arbeitsspeicher (die
//! letzten 40). Zuschauer holen sie über das Protokoll `lbry-live/1` direkt beim Sender; der Sender bedient höchstens
//! `MAX_DIRECT` verschiedene Zuschauer gleichzeitig. Nichts wird auf die Platte geschrieben.

use crate::claim::{sha256, to_hex};
use iroh::{
    endpoint::Connection,
    protocol::{AcceptError, ProtocolHandler},
    Endpoint, EndpointId, SecretKey,
};
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::Duration;

pub const ALPN: &[u8] = b"lbry-live/1";
pub const MAX_CHUNK: usize = 2_000_000;
const KEEP_CHUNKS: usize = 160;
/// Verschiedene Zuschauer, die ein Sender gleichzeitig direkt bedient.
pub const MAX_DIRECT: usize = 5;
/// Stufe 2: Zuschauer reichen Stücke weiter. Tiefe 3 ist die letzte Ebene (sie bedient niemanden mehr).
pub const MAX_DEPTH: u8 = 3;
const MAX_RELAY_SLOTS: usize = 50;
const RELAY_TTL: u64 = 60;
const RELAY_BAD: u64 = 30;
const VIEWER_WINDOW: u64 = 20;
const ANNOUNCE_EVERY: u64 = 20;
const LIST_TTL: u64 = 75;
const IDLE_END: u64 = 30;
const TITLE_MAX: usize = 80;
const CLUSTER_ID: [u8; 4] = [0x1F, 0x43, 0xB6, 0x75];

struct Chunk {
    seq: u64,
    data: Vec<u8>,
    sig: [u8; 64],
}

struct Sess {
    id: String,
    ch: String,
    name: String,
    title: String,
    mime: String,
    node: String,
    ts: u64,
    csig: String,
    /// nur beim Sender
    secret: Option<SecretKey>,
    init: Option<(Vec<u8>, [u8; 64])>,
    chunks: VecDeque<Chunk>,
    /// Aufzeichnung (Dateiname in uploads/) und bisher geschriebene Bytes; nur beim Sender
    mature: bool,
    rec: Option<String>,
    rec_bytes: u64,
    rec_full: bool,
    latest: u64,
    last_chunk: u64,
    last_announce: u64,
    last_seen: u64,
    viewers: HashMap<String, u64>,
    /// Stufe 2: Tiefe dieses Nodes im Schwarm (Sender 0, Zuschauer vom Sender 1 …), gemeldete Weitergeber, Eltern, Sperrzeiten
    depth: u8,
    parent: Option<(String, u8)>,
    relays: HashMap<String, (u8, u8, u64)>,
    bad: HashMap<String, u64>,
    relay_sent: u64,
    /// Phase A: Überlastschutz (abgezogene Plätze, schnelle Sendungen in Folge) und Antwortzeiten der Eltern in ms
    pen: usize,
    fast: u32,
    rtt: HashMap<String, u32>,
}

static S: Mutex<Option<HashMap<String, Sess>>> = Mutex::new(None);
/// Beendete Sitzungen (Kennung, Zeitpunkt), damit alte Ankündigungen sie nicht wieder beleben.
static ENDED: Mutex<Vec<(String, u64)>> = Mutex::new(Vec::new());

fn with<R>(f: impl FnOnce(&mut HashMap<String, Sess>) -> R) -> R {
    let mut g = S.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(HashMap::new))
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn is_hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn mime_ok(m: &str) -> bool {
    (m.starts_with("video/webm") || m.starts_with("audio/webm")) && m.len() <= 80 && m.bytes().all(|b| b.is_ascii_alphanumeric() || b"/;=,.- ".contains(&b))
}

fn clean_title(t: &str) -> Result<String, String> {
    let t = t.trim();
    if t.is_empty() {
        return Err("Bitte einen Titel eingeben".into());
    }
    if t.chars().count() > TITLE_MAX {
        return Err(format!("Titel zu lang (höchstens {TITLE_MAX} Zeichen)"));
    }
    if t.chars().any(|c| c.is_control()) {
        return Err("Titel enthält Steuerzeichen".into());
    }
    Ok(t.to_string())
}

/// Was der Kanal beim Start signiert.
fn live_data(sess: &str, mime: &str, title: &str, mature: bool) -> Vec<u8> {
    // Nur bei „ab 18“ kommt eine Zeile dazu, so bleiben Signaturen ohne die Markierung unverändert.
    if mature {
        format!("lbry-live-v1\n{sess}\n{mime}\n{title}\nmature:1").into_bytes()
    } else {
        format!("lbry-live-v1\n{sess}\n{mime}\n{title}").into_bytes()
    }
}

fn end_msg(sess: &str) -> Vec<u8> {
    format!("lbry-live-end\n{sess}").into_bytes()
}

/// Was der Sitzungsschlüssel je Stück signiert: Kennung, Nummer und Hash der Bytes.
fn chunk_msg(sess: &str, seq: u64, data: &[u8]) -> Vec<u8> {
    let mut m = format!("lbry-live-chunk-v1\n{sess}\n{seq}\n").into_bytes();
    m.extend_from_slice(&sha256(data));
    m
}

fn verify_ed(sess: &str, msg: &[u8], sig: &[u8; 64]) -> bool {
    let Ok(pk) = sess.parse::<EndpointId>() else { return false };
    pk.verify(msg, &iroh::Signature::from_bytes(sig)).is_ok()
}

fn sig_arr(hex: &str) -> Option<[u8; 64]> {
    if !is_hex(hex, 128) {
        return None;
    }
    let mut out = [0u8; 64];
    for i in 0..64 {
        out[i] = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

fn announce_line(s: &Sess, end: Option<&str>) -> String {
    use crate::hub::jstr;
    let mut l = format!(
        "{{\"live\":1,\"sess\":{},\"ch\":{},\"name\":{},\"title\":{},\"mime\":{},\"node\":{},\"ts\":{},\"sig\":{}",
        jstr(&s.id),
        jstr(&s.ch),
        jstr(&s.name),
        jstr(&s.title),
        jstr(&s.mime),
        jstr(&s.node),
        s.ts,
        jstr(&s.csig)
    );
    if s.mature {
        l.push_str(",\"mature\":1");
    }
    // Wiederholte Ankündigungen müssen sich unterscheiden, sonst verwirft Gossip sie als Doppel und die Liste läuft ab.
    l.push_str(&format!(",\"n\":{}", now()));
    if let Some(e) = end {
        l.push_str(&format!(",\"end\":{}", jstr(e)));
    }
    l.push('}');
    l
}

// ------------------------------------------------------------------ Sender

/// Eine Sitzung für einen Kanal beginnen. `channel` ist der Kanalname der Wallet.
pub fn start(channel: &str, title: &str, mime: &str, record: bool, mature: bool) -> Result<String, String> {
    let title = clean_title(title)?;
    if !mime_ok(mime) {
        return Err("Format wird nicht unterstützt (nur WebM)".into());
    }
    let node = crate::feed_net::endpoint_id().ok_or("Der Feed läuft nicht (Einstellung „Feed“ einschalten)")?;
    let secret = SecretKey::generate();
    let id = secret.public().to_string();
    if !is_hex(&id, 64) {
        return Err("Sitzungsschlüssel hat unerwartetes Format".into());
    }
    let data = live_data(&id, mime, &title, mature);
    let (ts, ch, name, csig) = sign_start(channel, &data)?;
    let s = Sess {
        id: id.clone(),
        ch: ch.clone(),
        name,
        title,
        mime: mime.to_string(),
        node,
        ts,
        csig,
        secret: Some(secret),
        init: None,
        chunks: VecDeque::new(),
        mature: false,
        rec: None,
        rec_bytes: 0,
        rec_full: false,
        latest: 0,
        last_chunk: now(),
        last_announce: now(),
        last_seen: now(),
        viewers: HashMap::new(),
        depth: 0,
        parent: None,
        relays: HashMap::new(),
        bad: HashMap::new(),
        relay_sent: 0,
        pen: 0,
        fast: 0,
        rtt: HashMap::new(),
    };
    let mut s = s;
    s.mature = mature;
    if record {
        let d = crate::upload_run::Dirs::default();
        std::fs::create_dir_all(&d.uploads).map_err(|e| e.to_string())?;
        let name = crate::upload_run::free_name(&d.uploads, &format!("live-{}.webm", now()));
        std::fs::File::create(format!("{}/{name}", d.uploads)).map_err(|e| format!("Aufzeichnung nicht möglich: {e}"))?;
        s.rec = Some(name);
    }
    let line = announce_line(&s, None);
    with(|m| {
        if m.values().any(|x| x.secret.is_some() && x.ch == ch) {
            return Err("Für diesen Kanal läuft schon ein Live-Stream".to_string());
        }
        m.insert(id.clone(), s);
        Ok(())
    })?;
    crate::feed_net::publish(&ch, &line);
    Ok(id)
}

fn sign_start(channel: &str, data: &[u8]) -> Result<(u64, String, String, String), String> {
    #[cfg(debug_assertions)]
    if let Some((c, k)) = crate::feed::debug_key() {
        let ts = now();
        let d = crate::comments::sign_digest(&ts.to_string(), &crate::feed::chash(&c)?, data);
        let sig = crate::lbrykeys::ecdsa_sign_compact(&k, &d)?;
        return Ok((ts, c, "@testkanal".into(), to_hex(&sig)));
    }
    let s = crate::wallet_run::sign_data(channel, data)?;
    let ts: u64 = s.ts.parse().map_err(|_| "Zeit ungültig".to_string())?;
    Ok((ts, s.channel_id.to_ascii_lowercase(), s.channel_name, s.signature.to_ascii_lowercase()))
}

/// Ein Stück vom Browser entgegennehmen. Das erste enthält den Kopf der WebM-Datei; er wird als Stück 0
/// abgetrennt (Zuschauer brauchen ihn zuerst). Rückgabe: die höchste Stücknummer.
pub fn chunk(sess: &str, data: &[u8]) -> Result<u64, String> {
    if data.is_empty() || data.len() > MAX_CHUNK {
        return Err("Stück leer oder zu groß".into());
    }
    let (n, line) = with(|m| {
        let s = m.get_mut(sess).filter(|s| s.secret.is_some()).ok_or("Sitzung unbekannt oder beendet")?;
        let sk = s.secret.clone().ok_or("kein Schlüssel")?;
        let mut parts: Vec<&[u8]> = Vec::new();
        let mut rest = data;
        if s.init.is_none() {
            // Kopf bis zum ersten Cluster abtrennen
            match data.windows(4).position(|w| w == CLUSTER_ID) {
                Some(i) if i > 0 => {
                    let sig = sk.sign(&chunk_msg(sess, 0, &data[..i])).to_bytes();
                    s.init = Some((data[..i].to_vec(), sig));
                    rest = &data[i..];
                }
                _ => {
                    let sig = sk.sign(&chunk_msg(sess, 0, data)).to_bytes();
                    s.init = Some((data.to_vec(), sig));
                    rest = &[];
                }
            }
        }
        if let Some(name) = s.rec.clone() {
            if !s.rec_full {
                if s.rec_bytes + data.len() as u64 > crate::upload_run::max_upload_bytes() {
                    s.rec_full = true;
                } else {
                    use std::io::Write;
                    let path = format!("{}/{name}", crate::upload_run::Dirs::default().uploads);
                    match std::fs::OpenOptions::new().append(true).open(&path).and_then(|mut f| f.write_all(data)) {
                        Ok(()) => s.rec_bytes += data.len() as u64,
                        Err(_) => s.rec_full = true,
                    }
                }
            }
        }
        // Stücke sofort weitergeben (kleine Verzögerung). An jedem Cluster-Anfang wird geteilt, damit
        // Zuschauer dort einsteigen können; solche Stücke beginnen mit der Cluster-Kennung.
        let mut from = 0usize;
        let mut k = 1usize;
        while k + 4 <= rest.len() {
            if rest[k..k + 4] == CLUSTER_ID {
                parts.push(&rest[from..k]);
                from = k;
                k += 4;
            } else {
                k += 1;
            }
        }
        if from < rest.len() {
            parts.push(&rest[from..]);
        }
        for p in parts {
            s.latest += 1;
            let sig = sk.sign(&chunk_msg(sess, s.latest, p)).to_bytes();
            s.chunks.push_back(Chunk { seq: s.latest, data: p.to_vec(), sig });
            while s.chunks.len() > KEEP_CHUNKS {
                s.chunks.pop_front();
            }
        }
        s.last_chunk = now();
        let line = if now().saturating_sub(s.last_announce) >= ANNOUNCE_EVERY {
            s.last_announce = now();
            Some((s.ch.clone(), announce_line(s, None)))
        } else {
            None
        };
        Ok::<_, String>((s.latest, line))
    })?;
    if let Some((ch, l)) = line {
        crate::feed_net::publish(&ch, &l);
    }
    Ok(n)
}

/// Sitzung beenden und das Ende ankündigen (mit dem Sitzungsschlüssel signiert).
pub fn stop(sess: &str) -> Result<Option<(String, u64)>, String> {
    let (ch, line, rec) = with(|m| {
        let s = m.remove(sess).filter(|s| s.secret.is_some()).ok_or("Sitzung unbekannt oder beendet")?;
        let sig = s.secret.as_ref().map(|k| to_hex(&k.sign(&end_msg(sess)).to_bytes())).unwrap_or_default();
        Ok::<_, String>((s.ch.clone(), announce_line(&s, Some(&sig)), s.rec.clone().map(|n| (n, s.rec_bytes))))
    })?;
    mark_ended(sess);
    crate::feed_net::publish(&ch, &line);
    Ok(rec.and_then(|(n, b)| finish_rec(&n, b)))
}

/// Aufnahme nach dem Ende: leer → löschen; sonst mit ffmpeg (falls da) die Längenangabe und den Index ergänzen.
fn finish_rec(name: &str, bytes: u64) -> Option<(String, u64)> {
    let dir = crate::upload_run::Dirs::default().uploads;
    let path = format!("{dir}/{name}");
    if bytes < 10_000 {
        let _ = std::fs::remove_file(&path);
        return None;
    }
    let tmp = format!("{dir}/.{name}.fix.webm");
    let ok = crate::prog::command("ffmpeg")
        .args(["-v", "error", "-y", "-i", &path, "-c", "copy", "-f", "webm", &tmp])
        .stdin(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let size = if ok && std::fs::metadata(&tmp).map(|m| m.len() > 0).unwrap_or(false) && std::fs::rename(&tmp, &path).is_ok() {
        std::fs::metadata(&path).map(|m| m.len()).unwrap_or(bytes)
    } else {
        let _ = std::fs::remove_file(&tmp);
        bytes
    };
    Some((name.to_string(), size))
}

/// Stand der Aufzeichnung (Bytes, Platte voll/Grenze erreicht); nur beim Sender.
pub fn rec_info(sess: &str) -> Option<(u64, bool)> {
    with(|m| m.get(sess).filter(|s| s.rec.is_some()).map(|s| (s.rec_bytes, s.rec_full)))
}

fn mark_ended(sess: &str) {
    let mut e = ENDED.lock().unwrap_or_else(|e| e.into_inner());
    let t = now();
    e.retain(|x| t.saturating_sub(x.1) < 3600);
    e.push((sess.to_string(), t));
}

fn was_ended(sess: &str) -> bool {
    ENDED.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|x| x.0 == sess)
}

// ------------------------------------------------------------------ Empfang der Ankündigung

/// Ankündigung aus dem Gossip prüfen und merken. `Ok(true)` bei neuer Sitzung.
pub fn accept_announce(line: &str) -> Result<bool, String> {
    helper_poke();
    let j = crate::hub::parse_json(line)?;
    let gs = |k: &str| j.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let (sess, ch, name, title, mime, node, csig) = (gs("sess"), gs("ch").to_ascii_lowercase(), gs("name"), gs("title"), gs("mime"), gs("node"), gs("sig").to_ascii_lowercase());
    let ts = j.get("ts").and_then(|x| x.as_f64()).unwrap_or(0.0) as u64;
    if !is_hex(&sess, 64) || !is_hex(&ch, 40) || !is_hex(&node, 64) || !mime_ok(&mime) || name.is_empty() || name.len() > 100 {
        return Err("Live: Ankündigung unvollständig".into());
    }
    clean_title(&title)?;
    let t = now();
    if ts > t + 600 || t.saturating_sub(ts) > 12 * 3600 {
        return Err("Live: Ankündigung außerhalb der Zeit".into());
    }
    if let Some(e) = j.get("end").and_then(|x| x.as_str()) {
        // Ende: nur gültig mit der Signatur des Sitzungsschlüssels
        let sig = sig_arr(&e.to_ascii_lowercase()).ok_or("Live: Endesignatur ungültig")?;
        if !verify_ed(&sess, &end_msg(&sess), &sig) {
            return Err("Live: Endesignatur gehört nicht zur Sitzung".into());
        }
        let had = with(|m| m.remove(&sess).is_some());
        mark_ended(&sess);
        return Ok(had);
    }
    if was_ended(&sess) {
        return Ok(false);
    }
    // Eigene Sitzung nicht noch einmal als fremde führen
    if with(|m| m.get(&sess).map(|s| s.secret.is_some()).unwrap_or(false)) {
        return Ok(false);
    }
    if let Some(known) = with(|m| {
        m.get_mut(&sess).map(|s| {
            s.last_seen = t;
        })
    }) {
        let _ = known;
        return Ok(false);
    }
    if crate::modlist::is_blocked(&ch) {
        return Ok(false);
    }
    let mature = j.get("mature").and_then(|x| x.as_f64()).unwrap_or(0.0) as u64 == 1;
    // Neu: Kanal-Signatur über Sitzungsschlüssel, Format und Titel prüfen
    let pk = crate::feed::channel_pubkey(&ch, &name)?;
    let d = crate::comments::sign_digest(&ts.to_string(), &crate::feed::chash(&ch)?, &live_data(&sess, &mime, &title, mature));
    let sig = sig_arr(&csig).ok_or("Live: Signatur ungültig")?;
    if !crate::lbrykeys::ecdsa_verify_compact(&pk, &d, &sig) {
        return Err("Live: Signatur gehört nicht zu diesem Kanal".into());
    }
    let s = Sess {
        id: sess.clone(),
        ch,
        name,
        title,
        mime,
        node,
        ts,
        csig,
        secret: None,
        init: None,
        chunks: VecDeque::new(),
        mature,
        rec: None,
        rec_bytes: 0,
        rec_full: false,
        latest: 0,
        last_chunk: 0,
        last_announce: 0,
        last_seen: t,
        viewers: HashMap::new(),
        depth: 0,
        parent: None,
        relays: HashMap::new(),
        bad: HashMap::new(),
        relay_sent: 0,
        pen: 0,
        fast: 0,
        rtt: HashMap::new(),
    };
    with(|m| m.insert(sess, s));
    Ok(true)
}

fn expire() {
    prune_rooms();
    let t = now();
    let ended: Vec<(String, String, String)> = with(|m| {
        let mut gone = Vec::new();
        m.retain(|id, s| {
            let dead = if s.secret.is_some() { t.saturating_sub(s.last_chunk) > IDLE_END } else { t.saturating_sub(s.last_seen) > LIST_TTL };
            if dead && s.secret.is_some() {
                gone.push((id.clone(), s.ch.clone(), announce_line(s, None)));
            }
            !dead
        });
        gone
    });
    for (id, _, _) in ended {
        mark_ended(&id);
    }
}

// ------------------------------------------------------------------ Liste für die Oberfläche

/// Hat der Sender einen Kanal, den wir verfolgen (Abos, Feed-Kanäle, eigene)?
fn followed_set() -> std::collections::HashSet<String> {
    crate::feed_net::wanted_channels().into_iter().collect()
}

/// Alle laufenden Streams eines gesperrten Kanals sofort entfernen (nicht die eigenen).
pub fn purge_channel(ch: &str) {
    with(|m| m.retain(|_, s| s.secret.is_some() || s.ch != ch));
}

pub fn list_json() -> String {
    expire();
    let t = now();
    let fol = followed_set();
    let watching: HashMap<String, usize> = rooms(|r| r.iter().map(|(k, v)| (k.clone(), v.pres.values().filter(|x| t.saturating_sub(**x) <= PRES_TTL).count())).collect());
    let items: Vec<String> = with(|m| {
        let mut v: Vec<&Sess> = m.values().collect();
        v.sort_by(|a, b| b.ts.cmp(&a.ts));
        v.iter()
            .filter(|s| s.secret.is_some() || !crate::modlist::is_blocked(&s.ch))
            .map(|s| {
                format!(
                    "{{\"sess\":{},\"ch\":{},\"name\":{},\"title\":{},\"mime\":{},\"node\":{},\"mine\":{},\"follow\":{},\"mature\":{},\"watching\":{},\"age\":{},\"viewers\":{}}}",
                    crate::hub::jstr(&s.id),
                    crate::hub::jstr(&s.ch),
                    crate::hub::jstr(&s.name),
                    crate::hub::jstr(&s.title),
                    crate::hub::jstr(&s.mime),
                    crate::hub::jstr(&s.node),
                    s.secret.is_some(),
                    s.secret.is_some() || fol.contains(&s.ch),
                    s.mature,
                    watching.get(&s.id).copied().unwrap_or(0),
                    t.saturating_sub(s.ts),
                    s.viewers.values().filter(|x| t.saturating_sub(**x) <= VIEWER_WINDOW).count()
                )
            })
            .collect()
    });
    format!("{{\"ok\":true,\"max_direct\":{},\"items\":[{}]}}", direct_cap(), items.join(","))
}

/// Sendet dieser Node gerade selbst?
pub fn on_air() -> bool {
    with(|m| m.values().any(|s| s.secret.is_some()))
}

/// Laufende Streams verfolgter Kanäle, ohne die eigenen: Sitzung, Kanal, Name, Titel und seit wie vielen Sekunden.
pub fn following() -> Vec<(String, String, String, String, u64)> {
    expire();
    let (t, fol) = (now(), followed_set());
    with(|m| m.values().filter(|s| s.secret.is_none() && fol.contains(&s.ch) && !crate::modlist::is_blocked(&s.ch)).map(|s| (s.id.clone(), s.ch.clone(), s.name.clone(), s.title.clone(), t.saturating_sub(s.ts))).collect())
}

/// Ist die Sitzung bekannt? (eigene Sitzung oder angekündigte fremde)
/// Fester Raum für den Welt-Chat: gleiche Regeln wie der Live-Chat (Kanal-Signatur, Sperrliste, Zeitfenster),
/// aber ohne Stream und mit einer längeren Pause je Kanal. Die Kennung ist fest und nur der Name des Raums.
pub fn world_sess() -> String {
    to_hex(&sha256(b"lbry-welt-chat-v1"))
}

fn chat_room(sess: &str) -> bool {
    known(sess).is_some() || sess == world_sess()
}

pub fn known(sess: &str) -> Option<(bool, String)> {
    with(|m| m.get(sess).map(|s| (s.secret.is_some(), s.node.clone())))
}

// ------------------------------------------------------------------ Zugriff auf Stücke

fn local_chunk(sess: &str, seq: u64) -> Option<(Vec<u8>, [u8; 64])> {
    with(|m| {
        let s = m.get(sess)?;
        if seq == 0 {
            return s.init.clone();
        }
        s.chunks.iter().find(|c| c.seq == seq).map(|c| (c.data.clone(), c.sig))
    })
}

fn local_latest(sess: &str) -> Option<(u64, bool)> {
    with(|m| m.get(sess).map(|s| (s.latest, s.init.is_some())))
}

/// Letzter Einstiegspunkt: das neueste Stück, das mit einem Cluster beginnt (0 = noch keiner).
fn local_join(sess: &str) -> u64 {
    with(|m| m.get(sess).and_then(|s| s.chunks.iter().rev().find(|c| c.data.starts_with(&CLUSTER_ID)).map(|c| c.seq)).unwrap_or(0))
}

/// Direkte Zuschauer beim Sender (Einstellung `live_direct`, Standard 5).
fn direct_cap() -> usize {
    if let Some(n) = auto_slots() {
        return n.clamp(1, 100);
    }
    crate::settings::get("live_direct").and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(MAX_DIRECT).clamp(1, 100)
}

/// Plätze, die dieser Node als Weitergeber anbietet (Einstellung `live_relay`, 0 = aus, Standard 2).
fn relay_slots() -> usize {
    if let Some(n) = auto_slots() {
        return n.min(MAX_RELAY_SLOTS);
    }
    crate::settings::get("live_relay").and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(2).min(MAX_RELAY_SLOTS)
}

/// Darf dieser Zuschauer bedient werden? Der Sender bedient höchstens MAX_DIRECT verschiedene in den letzten Sekunden.
/// Ein Zuschauer-Node gibt nur weiter, wenn er Stücke hat, nicht auf der letzten Ebene sitzt und Plätze erlaubt sind.
fn admit(sess: &str, peer: &str) -> bool {
    admit_with(sess, peer, relay_slots())
}

fn admit_with(sess: &str, peer: &str, slots: usize) -> bool {
    let t = now();
    with(|m| {
        let Some(s) = m.get_mut(sess) else { return false };
        let cap = if s.secret.is_some() {
            direct_cap().saturating_sub(s.pen).max(1)
        } else if s.latest == 0 || s.depth == 0 || s.depth >= MAX_DEPTH {
            0
        } else {
            slots.saturating_sub(s.pen).max(1)
        };
        if cap == 0 {
            return false;
        }
        s.viewers.retain(|_, x| t.saturating_sub(*x) <= VIEWER_WINDOW);
        if s.viewers.contains_key(peer) || s.viewers.len() < cap {
            s.viewers.insert(peer.to_string(), t);
            true
        } else {
            false
        }
    })
}

#[derive(Debug, Clone)]
pub struct LiveProto;

impl ProtocolHandler for LiveProto {
    async fn accept(&self, conn: Connection) -> Result<(), AcceptError> {
        let peer = conn.remote_id().to_string();
        for _ in 0..400 {
            let Ok((mut send, mut recv)) = conn.accept_bi().await else { break };
            let Ok(req) = recv.read_to_end(160).await else { break };
            let req = String::from_utf8_lossy(&req).to_string();
            let mut it = req.split_whitespace();
            let (cmd, sess) = (it.next().unwrap_or(""), it.next().unwrap_or("").to_string());
            let out: Vec<u8> = if !is_hex(&sess, 64) || local_latest(&sess).is_none() {
                vec![0]
            } else if !admit(&sess, &peer) {
                vec![2]
            } else if cmd == "INFO" {
                let (latest, init) = local_latest(&sess).unwrap_or((0, false));
                let join = local_join(&sess);
                let mut o = vec![1];
                o.extend_from_slice(format!("{{\"latest\":{latest},\"init\":{init},\"join\":{join}}}").as_bytes());
                o
            } else if cmd == "SEG" {
                let q = it.next().and_then(|x| x.parse::<u64>().ok());
                // Das nächste Stück wird erwartet: kurz warten statt „nicht da“ zu antworten (Zuschauer holen sofort nach)
                if let Some(q) = q {
                    for _ in 0..40 {
                        let l = local_latest(&sess).map(|x| x.0).unwrap_or(0);
                        if local_chunk(&sess, q).is_some() || q > l + 2 || q == 0 {
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(40)).await;
                    }
                }
                match q.and_then(|q| local_chunk(&sess, q)) {
                    Some((d, sig)) => {
                        let mut o = vec![1];
                        o.extend_from_slice(&sig);
                        o.extend_from_slice(&d);
                        o
                    }
                    None => vec![0],
                }
            } else {
                vec![0]
            };
            let t0 = std::time::Instant::now();
            let _ = send.write_all(&out).await;
            let _ = send.finish();
            if cmd == "SEG" && out.len() > 1000 {
                note_send(&sess, t0.elapsed().as_millis() as u64);
                passive_add(now(), out.len());
            }
        }
        Ok(())
    }
}

enum Remote<T> {
    Ok(T),
    None,
    Full,
    Err(String),
}

/// Offene Verbindungen zu Sendern, damit nicht für jedes Stück neu verbunden wird.
static CONNS: Mutex<Vec<(EndpointId, Connection)>> = Mutex::new(Vec::new());

fn cached_conn(node: &EndpointId) -> Option<Connection> {
    let mut g = CONNS.lock().unwrap_or_else(|e| e.into_inner());
    g.retain(|(_, c)| c.close_reason().is_none());
    g.iter().find(|(n, _)| n == node).map(|(_, c)| c.clone())
}

fn drop_conn(node: &EndpointId) {
    let mut g = CONNS.lock().unwrap_or_else(|e| e.into_inner());
    g.retain(|(n, _)| n != node);
}

async fn ask(ep: &Endpoint, node: EndpointId, req: String, max: usize) -> Remote<Vec<u8>> {
    ask_t(ep, node, req, max, 8, 15).await
}

async fn ask_t(ep: &Endpoint, node: EndpointId, req: String, max: usize, connect_s: u64, read_s: u64) -> Remote<Vec<u8>> {
    let mut r = None;
    for attempt in 0..2 {
        let conn = match cached_conn(&node) {
            Some(c) => c,
            None => match tokio::time::timeout(Duration::from_secs(connect_s), ep.connect(node, ALPN)).await {
                Ok(Ok(c)) => {
                    let mut g = CONNS.lock().unwrap_or_else(|e| e.into_inner());
                    g.retain(|(n, _)| n != &node);
                    g.push((node, c.clone()));
                    c
                }
                _ => return Remote::Err("Sender nicht erreichbar".into()),
            },
        };
        let req2 = req.clone();
        let one = async {
            let (mut send, mut recv) = conn.open_bi().await.ok()?;
            send.write_all(req2.as_bytes()).await.ok()?;
            send.finish().ok()?;
            tokio::time::timeout(Duration::from_secs(read_s), recv.read_to_end(max)).await.ok()?.ok()
        }
        .await;
        if one.is_some() || attempt == 1 {
            r = one;
            break;
        }
        // alte Verbindung kaputt: verwerfen und einmal neu verbinden
        drop_conn(&node);
    }
    match r {
        Some(d) if d.first() == Some(&1) => Remote::Ok(d[1..].to_vec()),
        Some(d) if d.first() == Some(&2) => Remote::Full,
        Some(_) => Remote::None,
        None => Remote::Err("Keine Antwort vom Sender".into()),
    }
}

/// Überlastschutz: Dauert das Abschicken eines Stücks zu lange (mehr als ein Stück-Takt), werden Plätze abgezogen;
/// geht es lange schnell, kommen sie nach und nach zurück. So bedient ein Node nur, was sein Upload hergibt.
const SLOW_MS: u64 = 1500;
const FAST_MS: u64 = 400;

fn note_send(sess: &str, ms: u64) {
    with(|m| {
        if let Some(s) = m.get_mut(sess) {
            let cap = if s.secret.is_some() { direct_cap() } else { relay_slots() };
            if ms >= SLOW_MS {
                s.fast = 0;
                if s.pen + 1 < cap {
                    s.pen += 1;
                }
            } else if ms <= FAST_MS {
                s.fast += 1;
                if s.fast >= 15 && s.pen > 0 {
                    s.pen -= 1;
                    s.fast = 0;
                }
            }
        }
    });
}

/// Wen fragen wir? Zuerst der bisherige Weitergeber, dann der Sender, dann gemeldete Weitergeber (flache zuerst).
/// Gesperrte (kürzlich fehlgeschlagene) kommen nicht vor; der Sender steht immer in der Liste.
fn parents(sess: &str, me: &str) -> Vec<(String, u8)> {
    let t = now();
    with(|m| {
        let Some(s) = m.get(sess) else { return vec![] };
        let ok = |n: &str| s.bad.get(n).map(|u| *u <= t).unwrap_or(true);
        let mut v: Vec<(String, u8)> = Vec::new();
        if let Some((p, d)) = &s.parent {
            if ok(p) && p != me {
                v.push((p.clone(), *d));
            }
        }
        if ok(&s.node) && !v.iter().any(|x| x.0 == s.node) {
            v.push((s.node.clone(), 0));
        }
        let bucket = |n: &String| s.rtt.get(n).copied().unwrap_or(400) / 150;
        let mut rl: Vec<(&String, &(u8, u8, u64))> = s
            .relays
            .iter()
            .filter(|(n, (d, f, ts))| *f > 0 && *d >= 1 && *d < MAX_DEPTH && t.saturating_sub(*ts) <= RELAY_TTL && ok(n) && n.as_str() != me && !v.iter().any(|x| &x.0 == *n))
            .collect();
        // flache zuerst, dann nach Antwortzeit (schnelle zuerst), dann mehr freie Plätze
        rl.sort_by(|a, b| (a.1 .0, bucket(a.0), std::cmp::Reverse(a.1 .1), a.0).cmp(&(b.1 .0, bucket(b.0), std::cmp::Reverse(b.1 .1), b.0)));
        // Gleichwertige reihum, damit nicht alle Neuen beim selben anklopfen
        let mut i = 0;
        while i < rl.len() {
            let key = (rl[i].1 .0, bucket(rl[i].0));
            let j = rl[i..].iter().position(|x| (x.1 .0, bucket(x.0)) != key).map(|k| i + k).unwrap_or(rl.len());
            let k = (t as usize) % (j - i);
            rl[i..j].rotate_left(k);
            i = j;
        }
        for (n, (d, _, _)) in rl.into_iter().take(4) {
            v.push((n.clone(), *d));
        }
        if v.is_empty() {
            v.push((s.node.clone(), 0));
        }
        v
    })
}

fn mark_bad(sess: &str, node: &str, secs: u64) {
    let t = now();
    with(|m| {
        if let Some(s) = m.get_mut(sess) {
            s.bad.retain(|_, u| *u > t);
            s.bad.insert(node.to_string(), t + secs);
            if s.parent.as_ref().map(|p| p.0 == node).unwrap_or(false) {
                s.parent = None;
            }
        }
    });
}

fn note_rtt(sess: &str, node: &str, ms: u32) {
    with(|m| {
        if let Some(s) = m.get_mut(sess) {
            let e = s.rtt.entry(node.to_string()).or_insert(ms);
            *e = (*e * 3 + ms) / 4;
            if s.rtt.len() > 64 {
                s.rtt.clear();
            }
        }
    });
}

fn set_parent(sess: &str, node: &str, depth: u8, is_sender: bool) {
    with(|m| {
        if let Some(s) = m.get_mut(sess) {
            s.depth = depth.saturating_add(1);
            s.parent = if is_sender { None } else { Some((node.to_string(), depth)) };
        }
    });
}

enum Got {
    Data(Vec<u8>, bool),
    None,
    Full,
    Err(String),
}

/// Anfrage an Eltern der Reihe nach. `check` prüft die Antwort (Signatur); ein Weitergeber mit falscher Antwort wird gesperrt,
/// beim Sender gilt sie als Fehler.
fn fetch(sess: &str, req: String, max: usize, check: &dyn Fn(&[u8]) -> Result<(), String>) -> Got {
    let Some((ep, handle)) = crate::feed_net::endpoint_and_handle() else { return Got::Err("Feed läuft nicht".into()) };
    let me = ep.id().to_string();
    let Some((_, sender)) = known(sess) else { return Got::Err("Live-Stream unbekannt oder beendet".into()) };
    let (mut full, mut none, mut last) = (false, false, String::new());
    for (node, depth) in parents(sess, &me) {
        let Ok(id) = node.parse::<EndpointId>() else { continue };
        let is_sender = node == sender;
        let (ct, rt) = if is_sender { (8, 15) } else { (4, 8) };
        let (ep2, rq) = (ep.clone(), req.clone());
        let t0 = std::time::Instant::now();
        match handle.block_on(async move { ask_t(&ep2, id, rq, max, ct, rt).await }) {
            Remote::Ok(d) => match check(&d) {
                Ok(()) => {
                    note_rtt(sess, &node, t0.elapsed().as_millis() as u32);
                    set_parent(sess, &node, depth, is_sender);
                    return Got::Data(d, is_sender);
                }
                Err(e) if is_sender => return Got::Err(e),
                Err(e) => {
                    mark_bad(sess, &node, 300);
                    last = e;
                }
            },
            Remote::None if is_sender => return Got::None,
            Remote::None => none = true,
            Remote::Full => full = true,
            Remote::Err(e) => {
                mark_bad(sess, &node, RELAY_BAD);
                last = e;
            }
        }
    }
    if none {
        Got::None
    } else if full {
        Got::Full
    } else {
        Got::Err(if last.is_empty() { "Sender nicht erreichbar".into() } else { last })
    }
}

const FULL_MSG: &str = "Voll: Der Sender ist ausgelastet und kein Zuschauer hat gerade Platz zum Weitergeben";

/// Neueste Stücknummer: lokal oder beim Sender (oder einem Weitergeber) erfragt.
pub fn info(sess: &str) -> Result<(u64, bool, String, u64), String> {
    let (mine, _) = known(sess).ok_or("Live-Stream unbekannt oder beendet")?;
    if mine {
        let (l, i) = local_latest(sess).unwrap_or((0, false));
        return Ok((l, i, "lokal".into(), local_join(sess)));
    }
    match fetch(sess, format!("INFO {sess}"), 200, &|_| Ok(())) {
        Got::Data(d, is_sender) => {
            let j = crate::hub::parse_json(&String::from_utf8_lossy(&d))?;
            let l = j.get("latest").and_then(|x| x.as_f64()).unwrap_or(0.0) as u64;
            let i = matches!(j.get("init"), Some(crate::hub::Json::Bool(true)));
            let jn = j.get("join").and_then(|x| x.as_f64()).unwrap_or(0.0) as u64;
            Ok((l, i, if is_sender { "sender" } else { "weitergeber" }.into(), jn))
        }
        Got::Full => Err(FULL_MSG.into()),
        Got::None => Err("Stream beim Sender nicht mehr vorhanden".into()),
        Got::Err(e) => Err(e),
    }
}

/// Wie `segment`, wartet aber beim eigenen Stream bis zu `ms` Millisekunden auf ein Stück, das gleich kommt.
pub fn segment_wait(sess: &str, seq: u64, ms: u64) -> Result<Option<Vec<u8>>, String> {
    let t = std::time::Instant::now();
    loop {
        let r = segment(sess, seq)?;
        if r.is_some() || t.elapsed().as_millis() as u64 >= ms {
            return Ok(r);
        }
        match known(sess) {
            Some((true, _)) => {}
            _ => return Ok(r),
        }
        std::thread::sleep(Duration::from_millis(40));
    }
}

/// Ein Stück holen (Nummer 0 = Kopf). Fremde Stücke werden gegen den Sitzungsschlüssel geprüft.
pub fn segment(sess: &str, seq: u64) -> Result<Option<Vec<u8>>, String> {
    if let Some((d, _)) = local_chunk(sess, seq) {
        return Ok(Some(d));
    }
    let (mine, _) = known(sess).ok_or("Live-Stream unbekannt oder beendet")?;
    if mine {
        return Ok(None);
    }
    let check = |d: &[u8]| -> Result<(), String> {
        if d.len() < 64 {
            return Err("Antwort zu kurz".into());
        }
        let sig: [u8; 64] = d[..64].try_into().map_err(|_| "Signatur".to_string())?;
        let data = &d[64..];
        if data.is_empty() || data.len() > MAX_CHUNK || !verify_ed(sess, &chunk_msg(sess, seq, data), &sig) {
            return Err("Stück hat keine gültige Signatur und wird verworfen".into());
        }
        Ok(())
    };
    match fetch(sess, format!("SEG {sess} {seq}"), MAX_CHUNK + 100, &check) {
        Got::Data(d, _) => {
            let sig: [u8; 64] = d[..64].try_into().map_err(|_| "Signatur".to_string())?;
            let data = d[64..].to_vec();
            // im Arbeitsspeicher merken und von hier an andere Zuschauer weitergeben (Stufe 2)
            with(|m| {
                if let Some(s) = m.get_mut(sess) {
                    if seq == 0 {
                        s.init = Some((data.clone(), sig));
                    } else if !s.chunks.iter().any(|c| c.seq == seq) {
                        s.chunks.push_back(Chunk { seq, data: data.clone(), sig });
                        s.chunks.make_contiguous().sort_by_key(|c| c.seq);
                        while s.chunks.len() > KEEP_CHUNKS {
                            s.chunks.pop_front();
                        }
                    }
                    s.latest = s.latest.max(seq);
                }
            });
            Ok(Some(data))
        }
        Got::None => Ok(None),
        Got::Full => Err(FULL_MSG.into()),
        Got::Err(e) => Err(e),
    }
}

/// Meldung eines Weitergebers im Raum-Thema: `{"lr":1,"sess","node","depth","free","ts"}`.
/// Die Stücke selbst sind signiert; falsche Angaben kosten höchstens einen Fehlversuch.
pub fn accept_relay(line: &str) -> Result<bool, String> {
    let j = crate::hub::parse_json(line)?;
    let gs = |k: &str| j.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let gn = |k: &str| j.get(k).and_then(|x| x.as_f64()).unwrap_or(-1.0);
    let (sess, node) = (gs("sess"), gs("node").to_ascii_lowercase());
    let (depth, free, ts) = (gn("depth"), gn("free"), gn("ts"));
    if !is_hex(&sess, 64) || !is_hex(&node, 64) || depth < 1.0 || depth >= MAX_DEPTH as f64 || free < 0.0 || free > MAX_RELAY_SLOTS as f64 || ts < 0.0 {
        return Err("Weitergeber: Meldung unvollständig".into());
    }
    let t = now();
    let ts = ts as u64;
    if ts > t + 120 || t.saturating_sub(ts) > 120 {
        return Ok(false);
    }
    Ok(with(|m| {
        let Some(s) = m.get_mut(&sess).filter(|s| s.secret.is_none()) else { return false };
        s.relays.retain(|_, (_, _, x)| t.saturating_sub(*x) <= RELAY_TTL);
        if s.relays.len() >= 64 && !s.relays.contains_key(&node) {
            return false;
        }
        s.relays.insert(node, (depth as u8, free as u8, t));
        true
    }))
}

/// Eigene Weitergeber-Meldung (höchstens alle PRES_EVERY Sekunden), nur wenn dieser Node wirklich bedienen würde.
fn relay_line(sess: &str) -> Option<String> {
    let slots = relay_slots();
    if slots == 0 {
        return None;
    }
    let t = now();
    let (depth, free) = with(|m| {
        let s = m.get_mut(sess)?;
        if s.secret.is_some() || s.latest == 0 || s.depth == 0 || s.depth >= MAX_DEPTH || t.saturating_sub(s.relay_sent) < PRES_EVERY {
            return None;
        }
        s.viewers.retain(|_, x| t.saturating_sub(*x) <= VIEWER_WINDOW);
        s.relay_sent = t;
        Some((s.depth, slots.saturating_sub(s.viewers.len())))
    })?;
    let (ep, _) = crate::feed_net::endpoint_and_handle()?;
    Some(format!(
        "{{\"lr\":1,\"sess\":{},\"node\":{},\"depth\":{},\"free\":{},\"ts\":{},\"n\":{}}}",
        crate::hub::jstr(sess),
        crate::hub::jstr(&ep.id().to_string()),
        depth,
        free,
        t,
        t
    ))
}

// ------------------------------------------------------------------ Leitungsmessung
/// Eigenes Protokoll für den Upload-Test: Der Messende schickt höchstens 6 s lang Daten, die Gegenseite zählt und antwortet.
pub const SPEED_ALPN: &[u8] = b"lbry-speed/1";
const SPEED_MAX: usize = 16_000_000;
const SPEED_SECS: u64 = 6;
const SPEED_STALE: u64 = 7 * 86400;

static SPEED_SERVED: Mutex<(Vec<(String, u64)>, usize)> = Mutex::new((Vec::new(), 0));

/// Darf diese Gegenstelle jetzt messen? Je Gegenstelle höchstens alle 20 s, insgesamt höchstens 2 gleichzeitig.
fn speed_admit(peer: &str, t: u64) -> bool {
    let mut g = SPEED_SERVED.lock().unwrap_or_else(|e| e.into_inner());
    g.0.retain(|(_, x)| t.saturating_sub(*x) < 20);
    if g.1 >= 2 || g.0.iter().any(|(p, _)| p == peer) {
        return false;
    }
    g.0.push((peer.to_string(), t));
    g.1 += 1;
    true
}

fn speed_done() {
    let mut g = SPEED_SERVED.lock().unwrap_or_else(|e| e.into_inner());
    g.1 = g.1.saturating_sub(1);
}

#[derive(Debug, Clone)]
pub struct SpeedProto;

impl ProtocolHandler for SpeedProto {
    async fn accept(&self, conn: Connection) -> Result<(), AcceptError> {
        let peer = conn.remote_id().to_string();
        let Ok((mut send, mut recv)) = conn.accept_bi().await else { return Ok(()) };
        if crate::settings::get("speed_serve").as_deref() == Some("0") || !speed_admit(&peer, now()) {
            let _ = send.write_all(b"BUSY").await;
            let _ = send.finish();
            let _ = tokio::time::timeout(Duration::from_secs(3), conn.closed()).await;
            return Ok(());
        }
        let got = tokio::time::timeout(Duration::from_secs(40), recv.read_to_end(SPEED_MAX)).await;
        speed_done();
        let n = match got {
            Ok(Ok(d)) => d.len(),
            _ => 0,
        };
        let _ = send.write_all(format!("OK {n}").as_bytes()).await;
        let _ = send.finish();
        let _ = tokio::time::timeout(Duration::from_secs(5), conn.closed()).await;
        Ok(())
    }
}

/// Wer kommt als Gegenstelle in Frage? Eingetragene Messpartner-ID, Brücke, dann Sender und Weitergeber laufender Streams.
fn speed_candidates(hint: Option<&str>) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let mut add = |x: String| {
        let x = x.trim().to_ascii_lowercase();
        if is_hex(&x, 64) && !v.contains(&x) {
            v.push(x);
        }
    };
    if let Some(h) = hint {
        add(h.to_string());
    }
    for k in ["speed_peer", "bridge_id"] {
        if let Some(x) = crate::settings::get(k) {
            add(x);
        }
    }
    with(|m| {
        for s in m.values() {
            if s.secret.is_none() {
                add(s.node.clone());
                for n in s.relays.keys() {
                    add(n.clone());
                }
            }
        }
    });
    v.truncate(5);
    v
}

/// Upload zu einem anderen Node messen. Dauert bis etwa 15 s und schickt höchstens 12 MB.
/// Gibt Mbit/s zurück und merkt sich das Ergebnis.
pub fn measure_upload(hint: Option<&str>) -> Result<f64, String> {
    let Some((ep, handle)) = crate::feed_net::endpoint_and_handle() else { return Err("Der Feed läuft nicht (Einstellung „Feed“ einschalten)".into()) };
    let me = ep.id().to_string();
    let cands: Vec<String> = speed_candidates(hint).into_iter().filter(|x| *x != me).collect();
    if cands.is_empty() {
        return Err("Kein Messpartner bekannt. Trage die ID eines anderen Nodes (zum Beispiel deines VPS) bei „Messpartner“ ein.".into());
    }
    let mut last = String::from("Messpartner nicht erreichbar");
    for c in cands {
        let Ok(id) = c.parse::<EndpointId>() else { continue };
        let ep2 = ep.clone();
        match handle.block_on(async move { speed_once(&ep2, id).await }) {
            Ok(mbit) => {
                let _ = crate::settings::set_many(&[("up_measured".to_string(), format!("{mbit:.2}")), ("up_ts".to_string(), now().to_string())]);
                return Ok(mbit);
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}

async fn speed_once(ep: &Endpoint, id: EndpointId) -> Result<f64, String> {
    let conn = tokio::time::timeout(Duration::from_secs(8), ep.connect(id, SPEED_ALPN))
        .await
        .map_err(|_| "Messpartner nicht erreichbar".to_string())?
        .map_err(|_| "Messpartner nicht erreichbar (spricht er unsere neue Version?)".to_string())?;
    let (mut send, mut recv) = conn.open_bi().await.map_err(|_| "Verbindung abgebrochen".to_string())?;
    let block = vec![0x5Au8; 65536];
    let t0 = std::time::Instant::now();
    let mut total: usize = 0;
    while total < 12_000_000 && t0.elapsed().as_secs() < SPEED_SECS {
        match tokio::time::timeout(Duration::from_secs(10), send.write_all(&block)).await {
            Ok(Ok(())) => total += block.len(),
            _ => break,
        }
    }
    let _ = send.finish();
    let rep = tokio::time::timeout(Duration::from_secs(40), recv.read_to_end(64)).await;
    let secs = t0.elapsed().as_secs_f64();
    let rep = match rep {
        Ok(Ok(r)) => String::from_utf8_lossy(&r).to_string(),
        _ => return Err("Keine Antwort vom Messpartner".into()),
    };
    conn.close(0u32.into(), b"done");
    if rep.starts_with("BUSY") {
        return Err("Der Messpartner ist gerade beschäftigt oder hat Messungen ausgeschaltet".into());
    }
    let got: usize = rep.strip_prefix("OK ").and_then(|x| x.trim().parse().ok()).unwrap_or(0);
    if got < 200_000 || secs <= 0.1 {
        return Err("Zu wenig Daten angekommen, bitte noch einmal messen".into());
    }
    Ok(got as f64 * 8.0 / secs / 1_000_000.0)
}

/// Laufende Messung: Wie viel hat dieser Node in einem 10-s-Fenster tatsächlich an Zuschauer geliefert?
/// Das ist nur eine Untergrenze der Leitung (mehr war nie gefragt), keine Messung des Maximums.
static PASSIVE: Mutex<(u64, u64, f64, u64)> = Mutex::new((0, 0, 0.0, 0));

fn passive_add(t: u64, bytes: usize) {
    let mut g = PASSIVE.lock().unwrap_or_else(|e| e.into_inner());
    if g.0 == 0 {
        g.0 = t;
    }
    g.1 += bytes as u64;
    if t.saturating_sub(g.0) >= 10 {
        let mbit = g.1 as f64 * 8.0 / (t - g.0) as f64 / 1_000_000.0;
        // alter Höchstwert verfällt nach 7 Tagen
        if mbit >= g.2 || t.saturating_sub(g.3) > SPEED_STALE {
            g.2 = mbit;
            g.3 = t;
        }
        g.0 = t;
        g.1 = 0;
    }
}

fn passive_peak() -> f64 {
    PASSIVE.lock().unwrap_or_else(|e| e.into_inner()).2
}

/// (Upload in Mbit/s, Quelle). Von Hand schlägt Messung, Messung (höchstens 7 Tage alt) schlägt „geliefert“.
fn effective_up(manual: f64, measured: f64, measured_ts: u64, passive: f64, t: u64) -> (f64, &'static str) {
    if manual > 0.0 {
        (manual, "manual")
    } else if measured > 0.0 && t.saturating_sub(measured_ts) <= SPEED_STALE {
        (measured, "measured")
    } else if passive > 0.0 {
        (passive, "delivered")
    } else {
        (0.0, "unknown")
    }
}

fn setting_f(k: &str) -> f64 {
    crate::settings::get(k).and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(0.0)
}

fn up_share() -> f64 {
    crate::settings::get("up_share").and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(60.0).clamp(10.0, 95.0)
}

/// Nutzbarer Upload für Streams in Mbit/s und woher der Wert kommt.
fn usable_up() -> (f64, f64, &'static str) {
    let t = now();
    // Messung gegen einen anderen Node, sonst der bestehende Leitungstest (Cloudflare, Knopf in den Einstellungen)
    let (mut m, mut mts) = (setting_f("up_measured"), setting_f("up_ts") as u64);
    let (lk, lat) = (setting_f("line_up_kbit"), setting_f("line_at") as u64);
    if (m <= 0.0 || t.saturating_sub(mts) > SPEED_STALE) && lk > 0.0 && lat > 0 {
        m = lk / 1000.0;
        mts = lat;
    }
    let (up, src) = effective_up(setting_f("up_manual"), m, mts, passive_peak(), t);
    (up, up * up_share() / 100.0, src)
}

/// So viele Zuschauer trägt `usable` Mbit/s bei dieser Bitrate.
fn viewers_for(usable: f64, bitrate: f64) -> usize {
    if usable <= 0.0 || bitrate <= 0.0 {
        0
    } else {
        (usable / bitrate).floor() as usize
    }
}

/// Automatik (`up_auto` = 1): Plätze folgen der Leitung, gerechnet mit 1 Mbit/s je Zuschauer.
fn auto_slots() -> Option<usize> {
    if crate::settings::get("up_auto").as_deref() != Some("1") {
        return None;
    }
    let (_, usable, src) = usable_up();
    if src == "unknown" {
        return None;
    }
    Some(viewers_for(usable, 1.0))
}

pub fn capacity_json() -> String {
    let t = now();
    let (up, usable, src) = usable_up();
    let mut measured = setting_f("up_measured");
    let mut mts = setting_f("up_ts") as u64;
    if measured <= 0.0 && setting_f("line_up_kbit") > 0.0 {
        measured = setting_f("line_up_kbit") / 1000.0;
        mts = setting_f("line_at") as u64;
    }
    let age = if mts > 0 { t.saturating_sub(mts) } else { 0 };
    let tiers: Vec<String> = [("sparsam", 0.5f64), ("normal", 1.0), ("hoch", 2.0)]
        .iter()
        .map(|(n, b)| format!("{{\"name\":\"{n}\",\"mbit\":{b},\"viewers\":{}}}", viewers_for(usable, *b)))
        .collect();
    let rec = viewers_for(usable, 1.0);
    format!(
        "{{\"ok\":true,\"up\":{up:.2},\"usable\":{usable:.2},\"source\":\"{src}\",\"measured\":{measured:.2},\"measured_age\":{age},\"delivered\":{:.2},\"share\":{:.0},\"auto\":{},\"tiers\":[{}],\"recommend_direct\":{},\"recommend_relay\":{},\"partners\":{}}}",
        passive_peak(),
        up_share(),
        crate::settings::get("up_auto").as_deref() == Some("1"),
        tiers.join(","),
        rec.clamp(1, 100),
        rec.min(MAX_RELAY_SLOTS),
        speed_candidates(None).len()
    )
}

// ------------------------------------------------------------------ Helfer-Modus
/// Einstellung `live_helper`: so viele fremde Streams holt dieser Node von sich aus und reicht sie weiter (0 = aus),
/// auch ohne dass jemand zuschaut. Braucht Plätze zum Weitergeben (`live_relay` > 0).
fn helper_wanted() -> usize {
    crate::settings::get("live_helper").and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(0).min(3)
}

/// Welche Streams hilft der Node gerade? Bisherige bleiben, solange sie laufen; neue kommen nach (neueste zuerst).
/// Eigene, ab-18-markierte und gesperrte Kanäle zählen nie.
fn helper_select(prev: &[String], n: usize) -> Vec<String> {
    let t = now();
    let cands: Vec<String> = with(|m| {
        let mut v: Vec<(&String, &Sess)> = m
            .iter()
            .filter(|(_, s)| s.secret.is_none() && !s.mature && t.saturating_sub(s.last_seen) <= LIST_TTL && !crate::modlist::is_blocked(&s.ch))
            .collect();
        v.sort_by(|a, b| (std::cmp::Reverse(a.1.last_seen), a.0).cmp(&(std::cmp::Reverse(b.1.last_seen), b.0)));
        v.into_iter().map(|(k, _)| k.clone()).collect()
    });
    let mut out: Vec<String> = prev.iter().filter(|x| cands.contains(x)).cloned().collect();
    for c in cands {
        if out.len() >= n {
            break;
        }
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out.truncate(n);
    out
}

fn helper_step(sess: &str) {
    if !crate::feed_net::open_live(sess) {
        return;
    }
    let Some((has_init, mine_latest)) = with(|m| m.get(sess).map(|s| (s.init.is_some(), s.latest))) else { return };
    if !has_init {
        let _ = segment(sess, 0);
    }
    let Ok((latest, init, _, join)) = info(sess) else { return };
    if !init || latest == 0 {
        return;
    }
    let mut seq = if mine_latest == 0 { latest.saturating_sub(1).max(join.max(1)) } else { mine_latest + 1 };
    let mut n = 0;
    while seq <= latest && n < 3 {
        match segment(sess, seq) {
            Ok(Some(_)) => {}
            _ => break,
        }
        seq += 1;
        n += 1;
    }
    if let Some(l) = relay_line(sess) {
        crate::feed_net::publish(&format!("l:{sess}"), &l);
    }
}

static HELPER: std::sync::Once = std::sync::Once::new();

/// Startet (einmal) den Hintergrund-Helfer. Wird beim ersten Eintreffen einer Stream-Meldung aufgerufen.
pub fn helper_poke() {
    HELPER.call_once(|| {
        let _ = std::thread::Builder::new().name("live-helper".into()).spawn(|| {
            let mut mine: Vec<String> = Vec::new();
            loop {
                std::thread::sleep(Duration::from_secs(2));
                let n = helper_wanted();
                if n == 0 || relay_slots() == 0 || crate::feed_net::endpoint_and_handle().is_none() {
                    mine.clear();
                    continue;
                }
                mine = helper_select(&mine, n);
                for sess in mine.clone() {
                    helper_step(&sess);
                }
            }
        });
    });
}

/// Tiefe dieses Nodes im Schwarm (0 = Sender oder noch keine Verbindung).
pub fn depth_of(sess: &str) -> u8 {
    with(|m| m.get(sess).map(|s| s.depth).unwrap_or(0))
}

// ------------------------------------------------------------------ Chat und Zuschauerzahl

/// Pro Stream ein Raum im Arbeitsspeicher (Gossip-Thema "l:<Sitzung>"): die letzten Chat-Zeilen und anonyme Anwesenheit.
/// Nichts davon wird gespeichert oder in die Chain geschrieben.
const CHAT_KEEP: usize = 200;
const CHAT_MAX: usize = 200;
const PRES_TTL: u64 = 45;
const PRES_EVERY: u64 = 15;
const MAX_ROOMS: usize = 8;
const MAX_PRES: usize = 5000;

#[derive(Clone)]
struct ChatMsg {
    seq: u64,
    ch: String,
    name: String,
    text: String,
    ts: u64,
}

#[derive(Default)]
struct Room {
    msgs: VecDeque<ChatMsg>,
    next: u64,
    /// anonyme Kennungen der Zuschauer (zufällig, je Gerät und Stream) und Zeit der letzten Meldung
    pres: HashMap<String, u64>,
    /// letzte Zeile je Kanal (Tempo-Grenze) und gesehene Signaturen
    last: HashMap<String, u64>,
    seen: VecDeque<String>,
    /// eigene Kennung und wann sie zuletzt gesendet wurde
    my_tok: String,
    my_sent: u64,
}

static ROOMS: Mutex<Option<HashMap<String, Room>>> = Mutex::new(None);

fn rooms<R>(f: impl FnOnce(&mut HashMap<String, Room>) -> R) -> R {
    let mut g = ROOMS.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(HashMap::new))
}

fn chat_data(sess: &str, text: &str) -> Vec<u8> {
    format!("lbry-live-chat-v1\n{sess}\n{text}").into_bytes()
}

fn clean_chat(t: &str) -> Result<String, String> {
    let t = t.trim();
    if t.is_empty() {
        return Err("Nachricht ist leer".into());
    }
    if t.chars().count() > CHAT_MAX {
        return Err(format!("Nachricht zu lang (höchstens {CHAT_MAX} Zeichen)"));
    }
    if t.chars().any(|c| c.is_control()) {
        return Err("Nachricht enthält Steuerzeichen".into());
    }
    Ok(t.to_string())
}

fn rand_tok() -> String {
    to_hex(&sha256(format!("{:?}{}", std::time::Instant::now(), SecretKey::generate().public()).as_bytes()))[..16].to_string()
}

fn add_msg(sess: &str, m: ChatMsg, sig: &str) -> bool {
    rooms(|r| {
        if !r.contains_key(sess) && r.len() >= MAX_ROOMS {
            return false;
        }
        let room = r.entry(sess.to_string()).or_default();
        if room.seen.iter().any(|x| x == sig) {
            return false;
        }
        let gap = if sess == world_sess() { 4 } else { 1 }; // Welt-Chat: höchstens eine Zeile je 4 s und Kanal
        if let Some(t) = room.last.get(&m.ch) {
            if m.ts < *t + gap && m.ts + gap > *t {
                return false; // höchstens eine Zeile pro Sekunde (Welt-Chat: 4 s) und Kanal
            }
        }
        room.last.insert(m.ch.clone(), m.ts);
        room.seen.push_back(sig.to_string());
        if room.seen.len() > 400 {
            room.seen.pop_front();
        }
        room.next += 1;
        let seq = room.next;
        room.msgs.push_back(ChatMsg { seq, ..m });
        while room.msgs.len() > CHAT_KEEP {
            room.msgs.pop_front();
        }
        true
    })
}

/// Chat-Zeile aus dem Gossip prüfen (Kanal-Signatur) und in den Raum legen.
pub fn accept_chat(line: &str) -> Result<bool, String> {
    let j = crate::hub::parse_json(line)?;
    let gs = |k: &str| j.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let (sess, ch, name, text, sig) = (gs("sess"), gs("ch").to_ascii_lowercase(), gs("name"), gs("t"), gs("sig").to_ascii_lowercase());
    let ts = j.get("ts").and_then(|x| x.as_f64()).unwrap_or(0.0) as u64;
    if !is_hex(&sess, 64) || !is_hex(&ch, 40) || name.is_empty() || name.len() > 100 {
        return Err("Chat: Zeile unvollständig".into());
    }
    let text = clean_chat(&text)?;
    let t = now();
    if ts > t + 300 || t.saturating_sub(ts) > 300 {
        return Err("Chat: Zeile außerhalb der Zeit".into());
    }
    if crate::modlist::is_blocked(&ch) || !chat_room(&sess) {
        return Ok(false);
    }
    let pk = crate::feed::channel_pubkey(&ch, &name)?;
    let d = crate::comments::sign_digest(&ts.to_string(), &crate::feed::chash(&ch)?, &chat_data(&sess, &text));
    let s = sig_arr(&sig).ok_or("Chat: Signatur ungültig")?;
    if !crate::lbrykeys::ecdsa_verify_compact(&pk, &d, &s) {
        return Err("Chat: Signatur gehört nicht zu diesem Kanal".into());
    }
    Ok(add_msg(&sess, ChatMsg { seq: 0, ch, name, text, ts }, &sig))
}

/// Anwesenheit (anonym, unsigniert): nur zum Zählen.
pub fn accept_presence(line: &str) -> Result<bool, String> {
    let j = crate::hub::parse_json(line)?;
    let gs = |k: &str| j.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let (sess, tok) = (gs("sess"), gs("tok"));
    let ts = j.get("ts").and_then(|x| x.as_f64()).unwrap_or(0.0) as u64;
    if !is_hex(&sess, 64) || !is_hex(&tok, 16) {
        return Err("Anwesenheit: unvollständig".into());
    }
    let t = now();
    if ts > t + 120 || t.saturating_sub(ts) > 120 || !chat_room(&sess) {
        return Ok(false);
    }
    rooms(|r| {
        if !r.contains_key(&sess) && r.len() >= MAX_ROOMS {
            return false;
        }
        let room = r.entry(sess).or_default();
        room.pres.retain(|_, x| t.saturating_sub(*x) <= PRES_TTL);
        if room.pres.len() >= MAX_PRES && !room.pres.contains_key(&tok) {
            return false;
        }
        room.pres.insert(tok, t);
        true
    });
    Ok(false)
}

/// Chat-Zeile senden: mit dem Kanal der Wallet signieren, lokal anzeigen, ins Thema geben.
pub fn chat_send(sess: &str, channel: &str, text: &str) -> Result<(), String> {
    if !chat_room(sess) {
        return Err("Live-Stream unbekannt oder beendet".into());
    }
    let text = clean_chat(text)?;
    if !crate::feed_net::open_live(sess) {
        return Err("Der Feed läuft nicht (Einstellung „Feed“ einschalten)".into());
    }
    let (ts, ch, name, sig) = sign_start(channel, &chat_data(sess, &text))?;
    if crate::modlist::is_blocked(&ch) {
        return Err("Dieser Kanal ist bei dir gesperrt".into());
    }
    let line = format!(
        "{{\"lc\":1,\"sess\":{},\"ch\":{},\"name\":{},\"t\":{},\"ts\":{},\"sig\":{}}}",
        crate::hub::jstr(sess),
        crate::hub::jstr(&ch),
        crate::hub::jstr(&name),
        crate::hub::jstr(&text),
        ts,
        crate::hub::jstr(&sig)
    );
    let fresh = add_msg(sess, ChatMsg { seq: 0, ch, name, text, ts }, &sig);
    if !fresh && sess == world_sess() {
        return Err("Bitte ein paar Sekunden warten".into());
    }
    crate::feed_net::publish(&format!("l:{sess}"), &line);
    Ok(())
}

/// Raum lesen: neue Zeilen seit `after` und die Zahl der Zuschauer. Wer liest (und nicht sendet), meldet sich dabei anonym an.
pub fn room_json(sess: &str, after: u64) -> Result<String, String> {
    if !chat_room(sess) {
        return Err("Live-Stream unbekannt oder beendet".into());
    }
    let mine = known(sess).map(|x| x.0).unwrap_or(false);
    if !crate::feed_net::open_live(sess) {
        return Err("Der Feed läuft nicht (Einstellung „Feed“ einschalten)".into());
    }
    let t = now();
    let mut presence: Option<String> = None;
    let out = rooms(|r| {
        let room = r.entry(sess.to_string()).or_default();
        if !mine {
            if room.my_tok.is_empty() {
                room.my_tok = rand_tok();
            }
            if t.saturating_sub(room.my_sent) >= PRES_EVERY {
                room.my_sent = t;
                room.pres.insert(room.my_tok.clone(), t);
                presence = Some(format!("{{\"lp\":1,\"sess\":{},\"tok\":{},\"ts\":{}}}", crate::hub::jstr(sess), crate::hub::jstr(&room.my_tok), t));
            }
        }
        room.pres.retain(|_, x| t.saturating_sub(*x) <= PRES_TTL);
        let msgs: Vec<String> = room
            .msgs
            .iter()
            .filter(|m| m.seq > after && !crate::modlist::is_blocked(&m.ch))
            .map(|m| format!("{{\"seq\":{},\"ch\":{},\"name\":{},\"t\":{},\"ts\":{}}}", m.seq, crate::hub::jstr(&m.ch), crate::hub::jstr(&m.name), crate::hub::jstr(&m.text), m.ts))
            .collect();
        format!("{{\"ok\":true,\"last\":{},\"watching\":{},\"msgs\":[{}]}}", room.next, room.pres.len(), msgs.join(","))
    });
    if let Some(l) = presence {
        crate::feed_net::publish(&format!("l:{sess}"), &l);
    }
    if !mine {
        if let Some(l) = relay_line(sess) {
            crate::feed_net::publish(&format!("l:{sess}"), &l);
        }
    }
    Ok(out)
}

/// Räume beendeter Streams entfernen.
fn prune_rooms() {
    let alive: std::collections::HashSet<String> = with(|m| m.keys().cloned().collect());
    rooms(|r| r.retain(|k, _| alive.contains(k)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titel_und_format() {
        assert!(clean_title("  ").is_err());
        assert!(clean_title(&"x".repeat(81)).is_err());
        assert!(clean_title("a\nb").is_err());
        assert_eq!(clean_title(" Hallo ").unwrap(), "Hallo");
        assert!(mime_ok("video/webm;codecs=vp8,opus"));
        assert!(mime_ok("video/webm"));
        assert!(!mime_ok("text/html"));
        assert!(!mime_ok("video/webm<script>"));
    }

    #[test]
    fn stuecke_signiert_und_geprueft() {
        let sk = SecretKey::generate();
        let id = sk.public().to_string();
        let data = b"hallo stueck".to_vec();
        let sig = sk.sign(&chunk_msg(&id, 3, &data)).to_bytes();
        assert!(verify_ed(&id, &chunk_msg(&id, 3, &data), &sig));
        // andere Nummer, andere Daten oder anderer Schlüssel: ungültig
        assert!(!verify_ed(&id, &chunk_msg(&id, 4, &data), &sig));
        assert!(!verify_ed(&id, &chunk_msg(&id, 3, b"anderes"), &sig));
        let other = SecretKey::generate().public().to_string();
        assert!(!verify_ed(&other, &chunk_msg(&id, 3, &data), &sig));
        assert!(sig_arr(&to_hex(&sig)).is_some());
        assert!(sig_arr("zz").is_none());
    }

    #[test]
    fn zuschauergrenze() {
        let id = "ab".repeat(32);
        with(|m| {
            m.insert(
                id.clone(),
                Sess {
                    id: id.clone(),
                    ch: "c".into(),
                    name: "@n".into(),
                    title: "t".into(),
                    mime: "video/webm".into(),
                    node: "n".into(),
                    ts: now(),
                    csig: String::new(),
                    secret: Some(SecretKey::generate()),
                    init: None,
                    chunks: VecDeque::new(),
                    mature: false,
                    rec: None,
                    rec_bytes: 0,
                    rec_full: false,
                    latest: 0,
                    last_chunk: now(),
                    last_announce: now(),
                    last_seen: now(),
                    viewers: HashMap::new(),
                    depth: 0,
                    parent: None,
                    relays: HashMap::new(),
                    bad: HashMap::new(),
                    relay_sent: 0,
                    pen: 0,
                    fast: 0,
                    rtt: HashMap::new(),
                },
            );
        });
        for i in 0..MAX_DIRECT {
            assert!(admit(&id, &format!("p{i}")));
        }
        assert!(!admit(&id, "zu-viel"));
        // schon bekannte Zuschauer bleiben zugelassen
        assert!(admit(&id, "p0"));
        with(|m| m.remove(&id));
    }

    #[test]
    fn kopf_wird_abgetrennt() {
        let sk = SecretKey::generate();
        let id = sk.public().to_string();
        with(|m| {
            m.insert(
                id.clone(),
                Sess {
                    id: id.clone(),
                    ch: "c".into(),
                    name: "@n".into(),
                    title: "t".into(),
                    mime: "video/webm".into(),
                    node: "n".into(),
                    ts: now(),
                    csig: String::new(),
                    secret: Some(sk),
                    init: None,
                    chunks: VecDeque::new(),
                    mature: false,
                    rec: None,
                    rec_bytes: 0,
                    rec_full: false,
                    latest: 0,
                    last_chunk: now(),
                    last_announce: now(),
                    last_seen: now(),
                    viewers: HashMap::new(),
                    depth: 0,
                    parent: None,
                    relays: HashMap::new(),
                    bad: HashMap::new(),
                    relay_sent: 0,
                    pen: 0,
                    fast: 0,
                    rtt: HashMap::new(),
                },
            );
        });
        let mut first = vec![0x1A, 0x45, 0xDF, 0xA3, 1, 2, 3];
        first.extend_from_slice(&CLUSTER_ID);
        first.extend_from_slice(&[9, 9, 9]);
        assert_eq!(chunk(&id, &first).unwrap(), 1);
        let (init, _) = local_chunk(&id, 0).unwrap();
        assert_eq!(init, vec![0x1A, 0x45, 0xDF, 0xA3, 1, 2, 3]);
        let mut second = vec![5, 5];
        second.extend_from_slice(&CLUSTER_ID);
        second.push(8);
        assert_eq!(chunk(&id, &second).unwrap(), 3);
        let (c1, _) = local_chunk(&id, 1).unwrap();
        assert_eq!(&c1[..4], &CLUSTER_ID);
        let (c2, _) = local_chunk(&id, 2).unwrap();
        assert_eq!(c2, vec![5, 5]);
        let (c3, _) = local_chunk(&id, 3).unwrap();
        assert_eq!(&c3[..4], &CLUSTER_ID);
        assert_eq!(local_join(&id), 3);
        assert!(chunk("unbekannt", &[1]).is_err());
        assert!(chunk(&id, &vec![0; MAX_CHUNK + 1]).is_err());
        with(|m| m.remove(&id));
    }

    #[test]
    fn welt_raum_hat_feste_kennung_und_laengere_pause() {
        let w = world_sess();
        assert_eq!(w.len(), 64);
        assert!(w.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(chat_room(&w));
        assert!(!chat_room(&"ab".repeat(32)));
        let m = |ts: u64| ChatMsg { seq: 0, ch: "c".repeat(40), name: "@x".into(), text: "hi".into(), ts };
        assert!(add_msg(&w, m(1000), "s1"));
        assert!(!add_msg(&w, m(1002), "s2"), "zu schnell im Welt-Chat");
        assert!(add_msg(&w, m(1006), "s3"));
        let n = "cd".repeat(32);
        assert!(add_msg(&n, m(1000), "t1"));
        assert!(add_msg(&n, m(1002), "t2"), "normaler Raum: eine Sekunde reicht");
    }

    #[test]
    fn chat_regeln() {
        assert!(clean_chat("  ").is_err());
        assert!(clean_chat(&"a".repeat(CHAT_MAX + 1)).is_err());
        assert!(clean_chat("a\nb").is_err());
        assert_eq!(clean_chat(" hallo ").unwrap(), "hallo");
        let s = "ab".repeat(32);
        let m = |ts| ChatMsg { seq: 0, ch: "11".repeat(20), name: "@x".into(), text: "t".into(), ts };
        assert!(add_msg(&s, m(1000), "sig1"));
        assert!(!add_msg(&s, m(1005), "sig1"), "Doppel");
        assert!(!add_msg(&s, m(1000), "sig2"), "höchstens eine Zeile pro Sekunde");
        assert!(add_msg(&s, m(1002), "sig3"));
        rooms(|r| r.remove(&s));
    }

    fn mk_sess(id: &str, sender: bool, node: &str) -> Sess {
        Sess {
            id: id.into(),
            ch: "c".into(),
            name: "@n".into(),
            title: "t".into(),
            mime: "video/webm".into(),
            node: node.into(),
            ts: now(),
            csig: String::new(),
            secret: if sender { Some(SecretKey::generate()) } else { None },
            init: None,
            chunks: VecDeque::new(),
            mature: false,
            rec: None,
            rec_bytes: 0,
            rec_full: false,
            latest: 0,
            last_chunk: now(),
            last_announce: now(),
            last_seen: now(),
            viewers: HashMap::new(),
            depth: 0,
            parent: None,
            relays: HashMap::new(),
            bad: HashMap::new(),
            relay_sent: 0,
            pen: 0,
            fast: 0,
            rtt: HashMap::new(),
        }
    }

    #[test]
    fn weitergabe_grenzen() {
        let id = "c1".repeat(32);
        let mut s = mk_sess(&id, false, &"aa".repeat(32));
        s.latest = 10;
        s.depth = 1;
        with(|m| m.insert(id.clone(), s));
        // zwei Plätze: der dritte verschiedene Zuschauer bekommt „voll“, ein bekannter bleibt drin
        assert!(admit_with(&id, "p1", 2));
        assert!(admit_with(&id, "p2", 2));
        assert!(!admit_with(&id, "p3", 2));
        assert!(admit_with(&id, "p1", 2));
        // aus
        assert!(!admit_with(&id, "p9", 0));
        // letzte Ebene und fehlende Stücke bedienen niemanden
        with(|m| m.get_mut(&id).unwrap().viewers.clear());
        with(|m| m.get_mut(&id).unwrap().depth = MAX_DEPTH);
        assert!(!admit_with(&id, "p1", 2));
        with(|m| {
            let s = m.get_mut(&id).unwrap();
            s.depth = 1;
            s.latest = 0;
        });
        assert!(!admit_with(&id, "p1", 2));
        // wer noch gar nicht vom Schwarm gehört hat (Tiefe 0, kein Sender) bedient auch niemanden
        with(|m| {
            let s = m.get_mut(&id).unwrap();
            s.latest = 5;
            s.depth = 0;
        });
        assert!(!admit_with(&id, "p1", 2));
        with(|m| m.remove(&id));
    }

    #[test]
    fn eltern_reihenfolge_und_sperre() {
        let id = "c2".repeat(32);
        let (sender, r1, r2, r3, me) = ("aa".repeat(32), "b1".repeat(32), "b2".repeat(32), "b3".repeat(32), "ee".repeat(32));
        let mut s = mk_sess(&id, false, &sender);
        let t = now();
        s.relays.insert(r1.clone(), (2, 1, t));
        s.relays.insert(r2.clone(), (1, 2, t));
        s.relays.insert(r3.clone(), (3, 3, t)); // Tiefe 3 bedient niemanden
        s.relays.insert(me.clone(), (1, 3, t)); // sich selbst nie fragen
        with(|m| m.insert(id.clone(), s));
        let names = |v: Vec<(String, u8)>| v.into_iter().map(|x| x.0).collect::<Vec<_>>();
        // Sender zuerst, dann flache Weitergeber vor tieferen
        let l = names(parents(&id, &me));
        assert_eq!(l[0], sender);
        assert!(l.contains(&r1) && l.contains(&r2));
        assert!(!l.contains(&r3) && !l.contains(&me));
        assert!(l.iter().position(|x| *x == r2) < l.iter().position(|x| *x == r1));
        // Sender fällt aus: gesperrt, Weitergeber bleiben
        mark_bad(&id, &sender, 30);
        let l = names(parents(&id, &me));
        assert!(!l.contains(&sender) && l.contains(&r2));
        // sticky: ein funktionierender Weitergeber steht ab jetzt vorn, die Tiefe des Kindes ist Elterntiefe + 1
        set_parent(&id, &r1, 2, false);
        assert_eq!(names(parents(&id, &me))[0], r1);
        assert_eq!(with(|m| m.get(&id).unwrap().depth), 3);
        // fällt er aus, wird er gesperrt und der Eltern-Merker gelöscht
        mark_bad(&id, &r1, 30);
        assert!(!names(parents(&id, &me)).contains(&r1));
        assert!(with(|m| m.get(&id).unwrap().parent.is_none()));
        // alle gesperrt: der Sender steht trotzdem in der Liste
        mark_bad(&id, &r2, 30);
        assert_eq!(names(parents(&id, &me)), vec![sender.clone()]);
        // vom Sender selbst geholt: Tiefe 1, kein Weitergeber als Eltern
        set_parent(&id, &sender, 0, true);
        assert_eq!(with(|m| m.get(&id).unwrap().depth), 1);
        assert!(with(|m| m.get(&id).unwrap().parent.is_none()));
        with(|m| m.remove(&id));
    }

    #[test]
    fn weitergeber_meldung_pruefen() {
        let id = "c3".repeat(32);
        let node = "d4".repeat(32);
        with(|m| m.insert(id.clone(), mk_sess(&id, false, &"aa".repeat(32))));
        let line = |depth: i32, free: i32, ts: u64| format!("{{\"lr\":1,\"sess\":\"{id}\",\"node\":\"{node}\",\"depth\":{depth},\"free\":{free},\"ts\":{ts},\"n\":1}}");
        assert_eq!(accept_relay(&line(1, 2, now())), Ok(true));
        assert_eq!(with(|m| m.get(&id).unwrap().relays.get(&node).copied().map(|x| (x.0, x.1))), Some((1, 2)));
        // unmögliche Werte und alte Meldungen werden nicht übernommen
        assert!(accept_relay(&line(0, 2, now())).is_err());
        assert!(accept_relay(&line(MAX_DEPTH as i32, 2, now())).is_err());
        assert!(accept_relay(&line(1, 51, now())).is_err());
        assert_eq!(accept_relay(&line(1, 9, now())), Ok(true));
        assert_eq!(accept_relay(&line(1, 2, now() - 1000)), Ok(false));
        // unbekannte Sitzung und eigener Sender-Stream: nichts merken
        let other = "c4".repeat(32);
        assert_eq!(accept_relay(&line(1, 2, now()).replace(&id, &other)), Ok(false));
        with(|m| m.remove(&id));
    }

    #[test]
    fn ueberlastschutz_zieht_plaetze_ab() {
        let id = "c5".repeat(32);
        let mut s = mk_sess(&id, true, "n");
        s.latest = 5;
        with(|m| m.insert(id.clone(), s));
        let cap = direct_cap();
        assert!(cap >= 2);
        // zwei langsame Sendungen: zwei Plätze weniger
        note_send(&id, SLOW_MS + 1);
        note_send(&id, SLOW_MS + 1);
        assert_eq!(with(|m| m.get(&id).unwrap().pen), 2);
        for i in 0..cap - 2 {
            assert!(admit(&id, &format!("a{i}")));
        }
        assert!(!admit(&id, "zu-viel"));
        // niemals unter einen Platz
        for _ in 0..200 {
            note_send(&id, SLOW_MS + 1);
        }
        assert_eq!(with(|m| m.get(&id).unwrap().pen), cap - 1);
        // lange schnell: Plätze kommen einzeln zurück
        for _ in 0..15 {
            note_send(&id, 10);
        }
        assert_eq!(with(|m| m.get(&id).unwrap().pen), cap - 2);
        // mittlere Zeiten ändern nichts
        for _ in 0..50 {
            note_send(&id, 800);
        }
        assert_eq!(with(|m| m.get(&id).unwrap().pen), cap - 2);
        with(|m| m.remove(&id));
    }

    #[test]
    fn schnelle_weitergeber_zuerst() {
        let id = "c6".repeat(32);
        let (sender, r1, r2, me) = ("aa".repeat(32), "b1".repeat(32), "b2".repeat(32), "ee".repeat(32));
        let mut s = mk_sess(&id, false, &sender);
        let t = now();
        s.relays.insert(r1.clone(), (1, 2, t));
        s.relays.insert(r2.clone(), (1, 2, t));
        with(|m| m.insert(id.clone(), s));
        note_rtt(&id, &r1, 900);
        note_rtt(&id, &r2, 60);
        for _ in 0..4 {
            let l: Vec<String> = parents(&id, &me).into_iter().map(|x| x.0).collect();
            assert_eq!(l, vec![sender.clone(), r2.clone(), r1.clone()]);
        }
        // Mittelwert glättet einen einzelnen Ausreißer
        note_rtt(&id, &r2, 900);
        assert!(with(|m| m.get(&id).unwrap().rtt[&r2]) < 400);
        with(|m| m.remove(&id));
    }

    #[test]
    fn helfer_waehlt_laufende_fremde_streams() {
        let (a, b, c, d) = ("e1".repeat(32), "e2".repeat(32), "e3".repeat(32), "e4".repeat(32));
        let t = now();
        for (id, sender, mature, seen) in [(&a, false, false, t - 50), (&b, false, false, t - 5), (&c, false, true, t), (&d, true, false, t)] {
            let mut s = mk_sess(id, sender, &"aa".repeat(32));
            s.mature = mature;
            s.last_seen = seen;
            with(|m| m.insert(id.clone(), s));
        }
        // neueste zuerst, ab 18 und eigene nie
        assert_eq!(helper_select(&[], 1), vec![b.clone()]);
        assert_eq!(helper_select(&[], 3), vec![b.clone(), a.clone()]);
        // Bisherige bleiben, auch wenn ein neuerer auftaucht
        assert_eq!(helper_select(&[a.clone()], 1), vec![a.clone()]);
        // beendete Streams werden ersetzt
        with(|m| m.remove(&a));
        assert_eq!(helper_select(&[a.clone()], 1), vec![b.clone()]);
        for id in [&a, &b, &c, &d] {
            with(|m| m.remove(id));
        }
    }

    #[test]
    fn leitung_quelle_und_zuschauer() {
        let t = 1_000_000;
        // von Hand schlägt alles, frische Messung schlägt „geliefert“, alte Messung gilt nicht mehr
        assert_eq!(effective_up(5.0, 12.0, t - 10, 3.0, t), (5.0, "manual"));
        assert_eq!(effective_up(0.0, 12.0, t - 10, 3.0, t), (12.0, "measured"));
        assert_eq!(effective_up(0.0, 12.0, t - SPEED_STALE - 1, 3.0, t), (3.0, "delivered"));
        assert_eq!(effective_up(0.0, 0.0, 0, 0.0, t), (0.0, "unknown"));
        // 7 Mbit/s nutzbar: Stufen und Rundung nach unten
        assert_eq!(viewers_for(7.0, 0.5), 14);
        assert_eq!(viewers_for(7.0, 1.0), 7);
        assert_eq!(viewers_for(7.0, 2.0), 3);
        assert_eq!(viewers_for(0.0, 1.0), 0);
        assert_eq!(viewers_for(0.4, 1.0), 0);
    }

    #[test]
    fn messpartner_begrenzung() {
        let (a, b, c) = ("a".repeat(64), "b".repeat(64), "c".repeat(64));
        let t = 5_000_000_000;
        assert!(speed_admit(&a, t));
        // dieselbe Gegenstelle gleich wieder: nein; zwei gleichzeitig: ja, dritte: nein
        assert!(!speed_admit(&a, t + 1));
        assert!(speed_admit(&b, t + 1));
        assert!(!speed_admit(&c, t + 2));
        speed_done();
        speed_done();
        // nach 20 s darf dieselbe Gegenstelle wieder
        assert!(speed_admit(&a, t + 30));
        speed_done();
    }

    #[test]
    fn laufende_messung_ist_untergrenze() {
        let t0 = 7_000_000_000;
        {
            let mut g = PASSIVE.lock().unwrap();
            *g = (0, 0, 0.0, 0);
        }
        // 2,5 MB in 10 s = 2 Mbit/s
        passive_add(t0, 0);
        passive_add(t0 + 5, 1_250_000);
        passive_add(t0 + 10, 1_250_000);
        assert!((passive_peak() - 2.0).abs() < 0.01, "{}", passive_peak());
        // ein ruhigeres Fenster senkt den Höchstwert nicht
        passive_add(t0 + 20, 100_000);
        assert!((passive_peak() - 2.0).abs() < 0.01);
    }

    #[test]
    fn leistungs_json_ist_gueltig() {
        let j = crate::hub::parse_json(&capacity_json()).expect("gültiges JSON");
        assert!(matches!(j.get("ok"), Some(crate::hub::Json::Bool(true))));
        assert!(j.get("tiers").is_some() && j.get("usable").is_some() && j.get("source").is_some());
    }
}
