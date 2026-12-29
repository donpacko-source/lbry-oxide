//! Feed: kurze signierte Beiträge von Kanälen (wie ein Kurznachrichtendienst), ohne Server.
//!
//! Dieses Modul ist der Kern ohne Netzwerk: Beitragsformat, Signatur wie bei Kommentaren
//! (`comments::sign_digest`, kompakt r||s mit dem Kanalschlüssel), Prüfung gegen den öffentlichen
//! Schlüssel des Kanals und ein Speicher je Kanal (eine Datei, nur anhängen). Die Verteilung
//! über iroh-gossip steht in `feed_net.rs`.
//!
//! Eine Zeile (Speicher und Netz sind gleich), JSON:
//!   {"v":1,"id":"<64 hex>","ch":"<40 hex>","name":"@kanal","ts":1760000000,"k":"post","ref":"","t":"Text","sig":"<128 hex>"}
//! Signiert werden die Daten "lbry-feed-v1\n<k>\n<ref>\n<t>", der Zeitstempel und die Kanal-ID gehen
//! wie bei Kommentaren in die Prüfsumme ein. `id` = sha256(Prüfsumme || Signatur) in Hex und wird beim Prüfen nachgerechnet.

use crate::claim::{from_hex, sha256, to_hex};
use crate::hub::{jstr, parse_json};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;

pub const TEXT_MAX_CHARS: usize = 1000;
/// Eine Gossip-Nachricht ist höchstens 4096 Byte groß; dazu bleibt Platz für Kopf und Signatur.
pub const TEXT_MAX_BYTES: usize = 3000;
pub const LINE_MAX: usize = 3900;
/// Höchstens so viele Beiträge je Kanal im Speicher (die ältesten fallen heraus).
pub const KEEP_PER_CHANNEL: usize = 2000;
pub const MAX_CHANNELS: usize = 500;
const FUTURE_SLACK: u64 = 600;
const MIN_TS: u64 = 1_577_836_800; // 2020-01-01

#[derive(Clone, Debug, PartialEq)]
pub struct Post {
    pub id: String,
    pub ch: String,
    pub name: String,
    pub ts: u64,
    pub kind: String,
    pub reference: String,
    pub text: String,
    pub sig: String,
    /// Bild (SHA-256 des Bildes in Hex), leer = kein Bild. Geht in die Signatur ein.
    pub img: String,
    /// Video (Claim-ID, 40 Hex), zu dem der Beitrag gehört (Diskussion zum Video); leer = keins. Geht in die Signatur ein.
    pub vid: String,
}

fn is_hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|c| c.is_ascii_hexdigit())
}

pub fn signed_data(kind: &str, reference: &str, text: &str, img: &str, vid: &str) -> Vec<u8> {
    // Ohne Bild und Video bleibt es beim bisherigen Format (alte Beiträge bleiben gültig)
    let mut s = format!("lbry-feed-v1\n{kind}\n{reference}\n{text}");
    if !img.is_empty() {
        s.push_str(&format!("\nimg:{img}"));
    }
    if !vid.is_empty() {
        s.push_str(&format!("\nvid:{vid}"));
    }
    s.into_bytes()
}

pub(crate) fn chash(ch: &str) -> Result<[u8; 20], String> {
    let mut h = from_hex(ch)?;
    h.reverse();
    h.try_into().map_err(|_| "Kanal-ID hat nicht 20 Byte".to_string())
}

fn digest_of(p: &Post) -> Result<[u8; 32], String> {
    Ok(crate::comments::sign_digest(&p.ts.to_string(), &chash(&p.ch)?, &signed_data(&p.kind, &p.reference, &p.text, &p.img, &p.vid)))
}

pub fn make_id(digest: &[u8; 32], sig: &[u8; 64]) -> String {
    let mut b = digest.to_vec();
    b.extend_from_slice(sig);
    to_hex(&sha256(&b))
}

pub fn topic_bytes(ch: &str) -> [u8; 32] {
    sha256(format!("lbry-feed-v1/{}", ch.to_ascii_lowercase()).as_bytes())
}

/// Form und Grenzen, ohne Signatur.
pub fn check_shape(p: &Post, now: u64) -> Result<(), String> {
    if !is_hex(&p.ch, 40) || !is_hex(&p.id, 64) || !is_hex(&p.sig, 128) {
        return Err("Beitrag: ID, Kanal oder Signatur hat falsche Länge".into());
    }
    if !p.name.starts_with('@') || p.name.chars().count() > 80 || p.name.chars().any(|c| c.is_control()) {
        return Err("Beitrag: Kanalname ungültig".into());
    }
    if p.ts < MIN_TS || p.ts > now + FUTURE_SLACK {
        return Err("Beitrag: Zeitstempel unglaubwürdig".into());
    }
    if !p.img.is_empty() && !is_hex(&p.img, 64) {
        return Err("Beitrag: Bild-Hash ungültig".into());
    }
    if !p.vid.is_empty() && (!is_hex(&p.vid, 40) || p.kind != "post") {
        return Err("Beitrag: Video-Bezug ungültig".into());
    }
    let needs_ref = p.kind != "post";
    match p.kind.as_str() {
        "post" | "reply" | "quote" => {
            let t = p.text.trim();
            if (t.is_empty() && p.img.is_empty()) || t != p.text {
                return Err("Beitrag: Text leer oder mit Leerzeichen am Rand".into());
            }
            if p.text.chars().count() > TEXT_MAX_CHARS || p.text.len() > TEXT_MAX_BYTES {
                return Err(format!("Beitrag zu lang (höchstens {TEXT_MAX_CHARS} Zeichen)"));
            }
            if p.text.chars().any(|c| c.is_control() && c != '\n') {
                return Err("Beitrag enthält Steuerzeichen".into());
            }
        }
        "repost" | "like" | "del" => {
            if !p.text.is_empty() || !p.img.is_empty() {
                return Err("Beitrag: diese Art hat keinen Text und kein Bild".into());
            }
        }
        _ => return Err("Beitrag: unbekannte Art".into()),
    }
    if needs_ref != !p.reference.is_empty() || (needs_ref && !is_hex(&p.reference, 64)) {
        return Err("Beitrag: Bezug (ref) passt nicht zur Art".into());
    }
    Ok(())
}

/// Prüft Form, Prüfsumme/ID und Signatur gegen den öffentlichen Schlüssel des Kanals.
pub fn verify(p: &Post, pubkey: &[u8; 33], now: u64) -> Result<(), String> {
    check_shape(p, now)?;
    let d = digest_of(p)?;
    let sig: [u8; 64] = from_hex(&p.sig)?.try_into().map_err(|_| "Signatur hat nicht 64 Byte".to_string())?;
    if make_id(&d, &sig) != p.id {
        return Err("Beitrag: ID passt nicht zum Inhalt".into());
    }
    if !crate::lbrykeys::ecdsa_verify_compact(pubkey, &d, &sig) {
        return Err("Beitrag: Signatur gehört nicht zu diesem Kanal".into());
    }
    Ok(())
}

pub fn to_line(p: &Post) -> String {
    format!(
        "{{\"v\":1,\"id\":{},\"ch\":{},\"name\":{},\"ts\":{},\"k\":{},\"ref\":{},\"t\":{},\"sig\":{}{}}}",
        jstr(&p.id),
        jstr(&p.ch),
        jstr(&p.name),
        p.ts,
        jstr(&p.kind),
        jstr(&p.reference),
        jstr(&p.text),
        jstr(&p.sig),
        format!(
            "{}{}",
            if p.img.is_empty() { String::new() } else { format!(",\"img\":{}", jstr(&p.img)) },
            if p.vid.is_empty() { String::new() } else { format!(",\"vid\":{}", jstr(&p.vid)) }
        )
    )
}

pub fn from_line(line: &str) -> Result<Post, String> {
    if line.len() > LINE_MAX {
        return Err("Beitrag zu groß".into());
    }
    let j = parse_json(line).map_err(|_| "Beitrag ist kein JSON".to_string())?;
    let s = |k: &str| j.get(k).and_then(|x| x.as_str()).map(|v| v.to_string()).ok_or_else(|| format!("Feld {k} fehlt"));
    if j.get("v").and_then(|x| x.as_f64()) != Some(1.0) {
        return Err("Beitrag: unbekannte Version".into());
    }
    let ts = j.get("ts").and_then(|x| x.as_f64()).ok_or("Feld ts fehlt")?;
    if !(0.0..4e9).contains(&ts) {
        return Err("Beitrag: Zeitstempel ungültig".into());
    }
    Ok(Post { id: s("id")?.to_ascii_lowercase(), ch: s("ch")?.to_ascii_lowercase(), name: s("name")?, ts: ts as u64, kind: s("k")?, reference: s("ref")?.to_ascii_lowercase(), text: s("t")?, sig: s("sig")?.to_ascii_lowercase(), img: j.get("img").and_then(|x| x.as_str()).unwrap_or("").to_ascii_lowercase(), vid: j.get("vid").and_then(|x| x.as_str()).unwrap_or("").to_ascii_lowercase() })
}

/// Baut aus einer fertigen Signatur (Daten wurden mit `signed_data` signiert) den Beitrag.
pub fn build(ch: &str, name: &str, ts: u64, kind: &str, reference: &str, text: &str, img: &str, vid: &str, sig_hex: &str) -> Result<Post, String> {
    let sig: [u8; 64] = from_hex(sig_hex)?.try_into().map_err(|_| "Signatur hat nicht 64 Byte".to_string())?;
    let mut p = Post { id: String::new(), ch: ch.to_ascii_lowercase(), name: name.to_string(), ts, kind: kind.to_string(), reference: reference.to_ascii_lowercase(), text: text.to_string(), sig: sig_hex.to_ascii_lowercase(), img: img.to_ascii_lowercase(), vid: vid.to_ascii_lowercase() };
    let d = digest_of(&p)?;
    p.id = make_id(&d, &sig);
    Ok(p)
}

/// Text bereinigen wie bei Kommentaren: Ränder weg, Steuerzeichen verboten.
pub fn clean_text(text: &str) -> Result<String, String> {
    let t = text.replace("\r\n", "\n");
    let t = t.trim();
    if t.chars().any(|c| c.is_control() && c != '\n') {
        return Err("Text enthält Steuerzeichen".into());
    }
    Ok(t.to_string())
}

/// Zeichen, die in einem Kanalnamen vorkommen. Alles andere beendet eine Erwähnung.
fn name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

/// Steht „@name“ im Text? Ganze Namen: „@nord“ steckt nicht in „@nordlicht“ und nicht in „post@nord“.
pub fn mentions(text: &str, name: &str) -> bool {
    mentioned(text).iter().any(|n| n == name)
}

/// Erwähnte Kanäle, klein geschrieben und ohne „@“, jeder einmal, in der Reihenfolge des Textes.
pub fn mentioned(text: &str) -> Vec<String> {
    let c: Vec<char> = text.chars().collect();
    let mut out: Vec<String> = Vec::new();
    for i in 0..c.len() {
        if c[i] != '@' || (i > 0 && name_char(c[i - 1])) {
            continue;
        }
        // Ein Punkt gehört nur mitten im Namen dazu, nicht am Satzende
        let end = (i + 1..c.len()).find(|&k| !(name_char(c[k]) || (c[k] == '.' && c.get(k + 1).is_some_and(|x| name_char(*x))))).unwrap_or(c.len());
        let n: String = c[i + 1..end].iter().collect::<String>().to_lowercase();
        if !n.is_empty() && n.chars().count() < 80 && !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

// ---------------------------------------------------------------- Speicher

pub struct Store {
    dir: PathBuf,
    by_ch: HashMap<String, Vec<Post>>,
    ids: HashSet<String>,
    loaded: bool,
}

#[derive(Debug, PartialEq)]
pub enum Added {
    New,
    Known,
}

impl Store {
    pub fn new(dir: impl Into<PathBuf>) -> Store {
        Store { dir: dir.into(), by_ch: HashMap::new(), ids: HashSet::new(), loaded: false }
    }

    fn file(&self, ch: &str) -> PathBuf {
        self.dir.join(format!("{ch}.log"))
    }

    fn load(&mut self) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        let Ok(rd) = std::fs::read_dir(&self.dir) else { return };
        for e in rd.flatten().take(MAX_CHANNELS) {
            let n = e.file_name().to_string_lossy().to_string();
            let Some(ch) = n.strip_suffix(".log") else { continue };
            if !is_hex(ch, 40) {
                continue;
            }
            let text = std::fs::read_to_string(e.path()).unwrap_or_default();
            for l in text.lines() {
                if let Ok(p) = from_line(l) {
                    if p.ch == ch {
                        self.insert(p);
                    }
                }
            }
        }
    }

    fn insert(&mut self, p: Post) -> bool {
        if !self.ids.insert(p.id.clone()) {
            return false;
        }
        if !self.by_ch.contains_key(&p.ch) && self.by_ch.len() >= MAX_CHANNELS {
            self.ids.remove(&p.id);
            return false;
        }
        let v = self.by_ch.entry(p.ch.clone()).or_default();
        let at = v.partition_point(|x| (x.ts, &x.id) <= (p.ts, &p.id));
        v.insert(at, p);
        while v.len() > KEEP_PER_CHANNEL {
            let old = v.remove(0);
            self.ids.remove(&old.id);
        }
        true
    }

    /// Bereits geprüften Beitrag aufnehmen und anhängen.
    pub fn add_verified(&mut self, p: Post) -> Added {
        self.load();
        if !self.by_ch.contains_key(&p.ch) && self.by_ch.len() >= MAX_CHANNELS {
            self.make_room();
        }
        let line = to_line(&p);
        let ch = p.ch.clone();
        if !self.insert(p) {
            return Added::Known;
        }
        let _ = std::fs::create_dir_all(&self.dir);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(self.file(&ch)) {
            use std::io::Write;
            let _ = writeln!(f, "{line}");
        }
        // Datei zu groß geworden: neu schreiben, nur was im Speicher ist
        if self.by_ch.get(&ch).map(|v| v.len()).unwrap_or(0) >= KEEP_PER_CHANNEL {
            if let Ok(m) = std::fs::metadata(self.file(&ch)) {
                if m.len() > (KEEP_PER_CHANNEL as u64) * 2 * 600 {
                    self.rewrite(&ch);
                }
            }
        }
        Added::New
    }

    /// Seit Antworten auch von Kanälen kommen, denen man nicht folgt, kann der Platz für Kanäle voll werden: Dann geht der, von dem am
    /// längsten nichts kam. Eigene und verfolgte Kanäle bleiben.
    fn make_room(&mut self) {
        let keep: HashSet<String> = crate::feed_net::wanted_channels().into_iter().collect();
        let old = self.by_ch.iter().filter(|(c, _)| !keep.contains(*c)).min_by_key(|(_, v)| v.last().map(|p| p.ts).unwrap_or(0)).map(|(c, _)| c.clone());
        if let Some(c) = old {
            for p in self.by_ch.remove(&c).unwrap_or_default() {
                self.ids.remove(&p.id);
            }
            let _ = std::fs::remove_file(self.file(&c));
        }
    }

    fn rewrite(&self, ch: &str) {
        let Some(v) = self.by_ch.get(ch) else { return };
        let mut s = String::new();
        for p in v {
            s.push_str(&to_line(p));
            s.push('\n');
        }
        let tmp = self.dir.join(format!("{ch}.tmp"));
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(&tmp, self.file(ch));
        }
    }

    pub fn knows(&mut self, id: &str) -> bool {
        self.load();
        self.ids.contains(id)
    }

    pub fn get(&mut self, id: &str) -> Option<Post> {
        self.load();
        self.by_ch.values().flat_map(|v| v.iter()).find(|p| p.id == id).cloned()
    }

    /// Themen, in die ein eigener Beitrag gehört: das des Kanals, und das des Kanals, auf dessen Beitrag er sich bezieht. Ohne das zweite
    /// erfährt nur von einer Antwort, wer dem Antwortenden folgt. Wird ein Beitrag gelöscht, geht das dorthin, wo er hingegangen ist.
    pub fn audience(&mut self, p: &Post) -> Vec<String> {
        let mut out = vec![p.ch.clone()];
        let about = if p.kind == "del" { self.get(&p.reference) } else { Some(p.clone()) };
        if let Some(b) = about {
            if !b.vid.is_empty() {
                out.push(format!("v:{}", b.vid));
            }
            if let Some(t) = self.get(&b.reference) {
                if !out.contains(&t.ch) {
                    out.push(t.ch);
                }
            }
        }
        out
    }

    /// Die letzten `n` Beiträge anderer, die diesen Kanal betreffen (Antworten, Reaktionen, Erwähnungen), älteste zuerst. Zum Nachreichen:
    /// Wer gerade nicht im Netz war, bekommt sie so von jedem, der dem Kanal folgt.
    pub fn concerning(&mut self, ch: &str, n: usize) -> Vec<Post> {
        self.load();
        let name = self.name_of(ch).unwrap_or_default();
        let gone: HashMap<&str, &Post> = self.by_ch.values().flat_map(|v| v.iter()).filter(|p| p.kind == "del").map(|p| (p.reference.as_str(), p)).collect();
        let own: HashSet<&str> = self.by_ch.get(ch).map(|v| v.iter().map(|p| p.id.as_str()).collect()).unwrap_or_default();
        let mut v: Vec<Post> = self
            .by_ch
            .iter()
            .filter(|(c, _)| c.as_str() != ch)
            .flat_map(|(_, v)| v.iter())
            .filter(|p| p.kind != "del" && (own.contains(p.reference.as_str()) || (!name.is_empty() && mentions(&p.text, &name))))
            .map(|p| gone.get(p.id.as_str()).filter(|d| d.ch == p.ch).map_or_else(|| p.clone(), |d| (*d).clone()))
            .collect();
        v.sort_by(|a, b| (a.ts, &a.id).cmp(&(b.ts, &b.id)));
        v.split_off(v.len().saturating_sub(n))
    }

    /// Welche dieser Beiträge hat ihr Verfasser inzwischen gelöscht?
    pub fn gone(&mut self, ids: &[String]) -> Vec<String> {
        self.load();
        let dels: HashSet<(&str, &str)> = self.by_ch.values().flat_map(|v| v.iter()).filter(|p| p.kind == "del").map(|p| (p.reference.as_str(), p.ch.as_str())).collect();
        let ids: HashSet<&str> = ids.iter().map(|i| i.as_str()).collect();
        self.by_ch.values().flat_map(|v| v.iter()).filter(|p| ids.contains(p.id.as_str()) && dels.contains(&(p.id.as_str(), p.ch.as_str()))).map(|p| p.id.clone()).collect()
    }

    /// Name eines Kanals aus seinem letzten Beitrag, ohne „@“.
    fn name_of(&self, ch: &str) -> Option<String> {
        self.by_ch.get(ch)?.last().map(|p| p.name.trim_start_matches('@').to_lowercase())
    }

    /// Bekannte Kanäle mit diesem Namen (ohne „@“).
    pub fn named(&mut self, name: &str) -> Vec<String> {
        self.load();
        self.by_ch.keys().filter(|c| self.name_of(c).as_deref() == Some(name)).cloned().collect()
    }

    /// Hinweise für die Glocke: Antworten, Likes, Weitergaben und Erwähnungen, die eigene Kanäle betreffen und nach `since` entstanden sind.
    /// Rückgabe: (Art, Beitrag, Bezugsbeitrag-Text). Eigene Beiträge, gelöschte und gesperrte Kanäle zählen nicht.
    pub fn notes(&mut self, mine: &[String], since: u64, limit: usize) -> Vec<(String, Post, String)> {
        self.load();
        let mine_names: Vec<String> = mine.iter().filter_map(|m| self.name_of(m)).filter(|n| !n.is_empty()).collect();
        let mut deleted: HashSet<String> = HashSet::new();
        for v in self.by_ch.values() {
            for p in v.iter().filter(|p| p.kind == "del") {
                deleted.insert(p.reference.clone());
            }
        }
        let by_id: HashMap<&str, &Post> = self.by_ch.values().flat_map(|v| v.iter()).map(|p| (p.id.as_str(), p)).collect();
        let mut out: Vec<(String, Post, String)> = Vec::new();
        for v in self.by_ch.values() {
            for p in v {
                if p.ts <= since || mine.contains(&p.ch) || deleted.contains(&p.id) || crate::modlist::is_blocked(&p.ch) {
                    continue;
                }
                if p.kind != "post" {
                    if let Some(t) = by_id.get(p.reference.as_str()).filter(|t| mine.contains(&t.ch)) {
                        out.push((p.kind.clone(), p.clone(), t.text.chars().take(80).collect()));
                        continue;
                    }
                }
                if mine_names.iter().any(|n| mentions(&p.text, n)) {
                    out.push(("mention".to_string(), p.clone(), String::new()));
                }
            }
        }
        out.sort_by(|a, b| (b.1.ts, &b.1.id).cmp(&(a.1.ts, &a.1.id)));
        out.truncate(limit);
        out
    }

    /// Wer hat auf einen Beitrag reagiert? Likes, Weitergaben, Zitate und Antworten, die dieser Node kennt (neueste zuerst).
    /// Gelöschte und gesperrte Kanäle zählen nicht; pro Kanal und Art nur einmal (außer Antworten).
    pub fn reacts(&mut self, id: &str, limit: usize) -> Vec<Post> {
        self.load();
        let mut deleted: HashSet<String> = HashSet::new();
        for v in self.by_ch.values() {
            for p in v.iter().filter(|p| p.kind == "del") {
                deleted.insert(p.reference.clone());
            }
        }
        let mut out: Vec<Post> = Vec::new();
        let mut seen: HashSet<(String, String)> = HashSet::new();
        let mut all: Vec<&Post> = self
            .by_ch
            .values()
            .flat_map(|v| v.iter())
            .filter(|p| p.reference == id && matches!(p.kind.as_str(), "like" | "repost" | "quote" | "reply"))
            .filter(|p| !deleted.contains(&p.id) && !crate::modlist::is_blocked(&p.ch))
            .collect();
        all.sort_by(|a, b| (b.ts, &b.id).cmp(&(a.ts, &a.id)));
        for p in all {
            if p.kind != "reply" && !seen.insert((p.kind.clone(), p.ch.clone())) {
                continue;
            }
            out.push(p.clone());
            if out.len() >= limit {
                break;
            }
        }
        out
    }

    /// Vorgänger-Kette einer Antwort: von der Wurzel bis zum direkten Elternbeitrag (ohne den Beitrag selbst), höchstens 12 Stufen.
    pub fn ancestors(&mut self, id: &str) -> Vec<Post> {
        self.load();
        let mut chain: Vec<Post> = Vec::new();
        let mut cur = match self.get(id) {
            Some(p) => p,
            None => return chain,
        };
        while cur.kind == "reply" && chain.len() < 12 {
            match self.get(&cur.reference) {
                Some(par) if par.kind != "del" && !crate::modlist::is_blocked(&par.ch) => {
                    chain.push(par.clone());
                    cur = par;
                }
                _ => break,
            }
        }
        chain.reverse();
        chain
    }

    /// Die letzten `n` Beiträge (alle Arten) eines Kanals, älteste zuerst. Zum Nachreichen an neue Nachbarn.
    pub fn recent(&mut self, ch: &str, n: usize) -> Vec<Post> {
        self.load();
        let v = self.by_ch.get(ch).map(|v| v.as_slice()).unwrap_or(&[]);
        v[v.len().saturating_sub(n)..].to_vec()
    }

    pub fn channels(&mut self) -> Vec<String> {
        self.load();
        self.by_ch.keys().cloned().collect()
    }

    /// Anzeige: sichtbare Beiträge (post/reply/quote/repost) der Kanäle, neueste zuerst, mit Zählern.
    /// `before` = nur ältere als diese Zeit (0 = alle). Gelöschte (Art "del" vom selben Kanal) fallen weg.
    pub fn timeline(&mut self, channels: &[String], limit: usize, before: u64, replies_of: &str, mine: &[String], query: &str) -> Vec<View> {
        self.timeline_v(channels, limit, before, replies_of, mine, query, "")
    }

    /// Letzte Beiträge zu einem Video (aus allen bekannten Kanälen), neueste zuerst.
    pub fn video_recent(&mut self, vid: &str, n: usize) -> Vec<Post> {
        self.load();
        let mut v: Vec<Post> = self.by_ch.values().flat_map(|l| l.iter()).filter(|p| p.kind == "post" && p.vid == vid).cloned().collect();
        v.sort_by(|a, b| (b.ts, &b.id).cmp(&(a.ts, &a.id)));
        v.truncate(n);
        v
    }

    /// Wie `timeline`; mit `vid` nur Beiträge zu diesem Video, aus allen bekannten Kanälen (nicht nur den verfolgten).
    pub fn timeline_v(&mut self, channels: &[String], limit: usize, before: u64, replies_of: &str, mine: &[String], query: &str, vid: &str) -> Vec<View> {
        self.views(channels, limit, before, replies_of, mine, query, vid, "")
    }

    /// Ein einzelner Beitrag, gleich welcher Art, mit seinen Zählern.
    pub fn one(&mut self, id: &str, mine: &[String]) -> Option<View> {
        let p = self.get(id).filter(|p| p.kind != "del" && p.kind != "like")?;
        self.views(&[p.ch], 1, 0, "", mine, "", "", id).pop()
    }

    #[allow(clippy::too_many_arguments)]
    fn views(&mut self, channels: &[String], limit: usize, before: u64, replies_of: &str, mine: &[String], query: &str, vid: &str, only: &str) -> Vec<View> {
        self.load();
        let channels: Vec<String> = if vid.is_empty() { channels.to_vec() } else { self.by_ch.keys().cloned().collect() };
        let channels: Vec<String> = channels.into_iter().filter(|c| !crate::modlist::is_blocked(c)).collect();
        let mut deleted: HashSet<&str> = HashSet::new();
        for v in self.by_ch.values() {
            for p in v.iter().filter(|p| p.kind == "del") {
                // gelöscht nur, wenn der Löschende der Absender des Ziels ist: Ziel muss im selben Kanal liegen
                if v.iter().any(|t| t.id == p.reference && t.ch == p.ch) {
                    deleted.insert(p.reference.as_str());
                }
            }
        }
        let mut liked_mine: HashSet<&str> = HashSet::new();
        let mut reposted_mine: HashSet<&str> = HashSet::new();
        let mut likes: HashMap<&str, HashSet<&str>> = HashMap::new();
        let mut replies: HashMap<&str, u32> = HashMap::new();
        let mut reposts: HashMap<&str, HashSet<&str>> = HashMap::new();
        for v in self.by_ch.values() {
            for p in v {
                if deleted.contains(p.id.as_str()) {
                    continue;
                }
                match p.kind.as_str() {
                    "like" => {
                        likes.entry(p.reference.as_str()).or_default().insert(p.ch.as_str());
                        if mine.contains(&p.ch) {
                            liked_mine.insert(p.reference.as_str());
                        }
                    }
                    "reply" => *replies.entry(p.reference.as_str()).or_default() += 1,
                    "repost" | "quote" => {
                        reposts.entry(p.reference.as_str()).or_default().insert(p.ch.as_str());
                        if mine.contains(&p.ch) {
                            reposted_mine.insert(p.reference.as_str());
                        }
                    }
                    _ => {}
                }
            }
        }
        let q = query.trim().to_lowercase();
        let by_id: HashMap<&str, &Post> = self.by_ch.values().flat_map(|v| v.iter()).map(|p| (p.id.as_str(), p)).collect();
        let mut out: Vec<View> = Vec::new();
        let want = |p: &Post| -> bool {
            if !only.is_empty() {
                p.id == only
            } else if !vid.is_empty() {
                p.kind == "post" && p.vid == vid
            } else if replies_of.is_empty() {
                p.kind != "reply" && p.kind != "like" && p.kind != "del"
            } else {
                p.kind == "reply" && p.reference == replies_of
            }
        };
        for ch in &channels {
            for p in self.by_ch.get(ch).map(|v| v.as_slice()).unwrap_or(&[]) {
                if !want(p) || deleted.contains(p.id.as_str()) || (before > 0 && p.ts >= before) || (p.kind == "post" && crate::modlist::parse_mod_text(&p.text).is_some()) {
                    continue;
                }
                if !q.is_empty() {
                    let tgt = by_id.get(p.reference.as_str()).filter(|_| p.kind == "repost" || p.kind == "quote");
                    let hit = p.text.to_lowercase().contains(&q) || p.name.to_lowercase().contains(&q) || tgt.map_or(false, |t| t.text.to_lowercase().contains(&q) || t.name.to_lowercase().contains(&q));
                    if !hit {
                        continue;
                    }
                }
                let target = if p.reference.is_empty() || deleted.contains(p.reference.as_str()) { None } else { by_id.get(p.reference.as_str()).map(|t| (*t).clone()) };
                out.push(View {
                    likes: likes.get(p.id.as_str()).map_or(0, |s| s.len() as u32),
                    replies: *replies.get(p.id.as_str()).unwrap_or(&0),
                    reposts: reposts.get(p.id.as_str()).map_or(0, |s| s.len() as u32),
                    views: views_of(&shown_id(p)),
                    liked_mine: liked_mine.contains(p.id.as_str()),
                    reposted_mine: reposted_mine.contains(p.id.as_str()),
                    mine: mine.contains(&p.ch),
                    target,
                    post: p.clone(),
                });
            }
        }
        out.sort_by(|a, b| (b.post.ts, &b.post.id).cmp(&(a.post.ts, &a.post.id)));
        out.truncate(limit);
        out
    }
}

#[derive(Clone, Debug)]
pub struct View {
    pub post: Post,
    pub likes: u32,
    pub replies: u32,
    pub reposts: u32,
    /// An wie viele Nachbarn dieser Node den Beitrag ausgeliefert hat.
    pub views: u32,
    pub liked_mine: bool,
    pub reposted_mine: bool,
    pub mine: bool,
    /// Beitrag, auf den sich Antwort, Weitergabe oder Zitat bezieht (falls bekannt).
    pub target: Option<Post>,
}

pub fn view_json(v: &View) -> String {
    let t = v.target.as_ref().map(to_line).unwrap_or_else(|| "null".to_string());
    format!(
        "{{\"post\":{},\"likes\":{},\"replies\":{},\"reposts\":{},\"views\":{},\"liked_mine\":{},\"reposted_mine\":{},\"mine\":{},\"target\":{}}}",
        to_line(&v.post),
        v.likes,
        v.replies,
        v.reposts,
        v.views,
        v.liked_mine,
        v.reposted_mine,
        v.mine,
        t
    )
}

// ---------------------------------------------------------------- Zustellzähler ("Abrufe")
// Zählt, an wie viele Nachbarn dieser Node einen Beitrag ausgeliefert hat (eigene Sendung und Nachreichen).
// Pro Lauf zählt jeder Nachbar einmal je Beitrag; der Stand liegt in feed/views.tsv.

struct Views {
    n: HashMap<String, u32>,
    seen: HashMap<String, HashSet<String>>,
    dirty: bool,
    loaded: bool,
}

static VIEWS: Mutex<Option<Views>> = Mutex::new(None);
const VIEWS_FILE: &str = "feed/views.tsv";
const VIEWS_MAX: usize = 20_000;

fn with_views<R>(f: impl FnOnce(&mut Views) -> R) -> R {
    let mut g = VIEWS.lock().unwrap_or_else(|e| e.into_inner());
    let v = g.get_or_insert_with(|| Views { n: HashMap::new(), seen: HashMap::new(), dirty: false, loaded: false });
    if !v.loaded {
        v.loaded = true;
        for l in std::fs::read_to_string(VIEWS_FILE).unwrap_or_default().lines() {
            let mut it = l.split('\t');
            if let (Some(id), Some(n)) = (it.next(), it.next().and_then(|x| x.parse::<u32>().ok())) {
                if is_hex(id, 64) {
                    v.n.insert(id.to_string(), n);
                }
            }
        }
    }
    f(v)
}

fn shown_id(p: &Post) -> String {
    p.id.clone()
}

pub fn views_of(id: &str) -> u32 {
    with_views(|v| v.n.get(id).copied().unwrap_or(0))
}

pub fn record_delivery(post_id: &str, neighbor: &str) {
    if !is_hex(post_id, 64) {
        return;
    }
    with_views(|v| {
        if v.seen.len() > 5000 {
            v.seen.clear();
        }
        if v.seen.entry(post_id.to_string()).or_default().insert(neighbor.to_string()) {
            if v.n.len() < VIEWS_MAX || v.n.contains_key(post_id) {
                *v.n.entry(post_id.to_string()).or_default() += 1;
                v.dirty = true;
            }
        }
    })
}

/// Stand auf die Platte schreiben, falls er sich geändert hat.
pub fn flush_views() {
    let text = with_views(|v| {
        if !v.dirty {
            return None;
        }
        v.dirty = false;
        let mut s = String::new();
        for (id, n) in &v.n {
            s.push_str(&format!("{id}\t{n}\n"));
        }
        Some(s)
    });
    if let Some(t) = text {
        let _ = std::fs::create_dir_all("feed");
        let tmp = "feed/views.tmp";
        if std::fs::write(tmp, t).is_ok() {
            let _ = std::fs::rename(tmp, VIEWS_FILE);
        }
    }
}

static STORE: Mutex<Option<Store>> = Mutex::new(None);

/// Der Speicher dieses Nodes (Ordner `feed/` im Arbeitsordner).
pub fn with_store<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    let mut g = STORE.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(|| Store::new("feed")))
}

static CHANGES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Zählt mit, sobald ein fremder Beitrag dazukommt. Wer auf Neues wartet, muss so nicht jedes Mal alles durchsehen.
pub fn changes() -> u64 {
    CHANGES.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---------------------------------------------------------------- Schlüssel des Kanals

static KEYS: Mutex<Option<HashMap<String, [u8; 33]>>> = Mutex::new(None);

/// Öffentlicher Schlüssel des Kanals aus dem Netz (einmal je Kanal, im Speicher gemerkt).
/// Prüft, dass der Name zur Kanal-ID passt und der Kanal bestätigt ist.
#[cfg(debug_assertions)]
pub(crate) fn debug_key() -> Option<(String, [u8; 32])> {
    let c = std::env::var("LBRY_FEED_TEST_CH").ok()?.to_ascii_lowercase();
    let k: [u8; 32] = from_hex(&std::env::var("LBRY_FEED_TEST_PRIV").ok()?).ok()?.try_into().ok()?;
    Some((c, k))
}

/// Eigener Testkanal und weitere aus `LBRY_FEED_TEST_KEYS` („Kanal:Schlüssel,Kanal:Schlüssel“), damit mehrere Test-Nodes einander prüfen können.
#[cfg(debug_assertions)]
fn debug_keys() -> Vec<(String, [u8; 32])> {
    let more = std::env::var("LBRY_FEED_TEST_KEYS").unwrap_or_default();
    let more = more.split(',').filter_map(|e| e.split_once(':')).filter_map(|(c, k)| Some((c.to_string(), from_hex(k).ok()?.try_into().ok()?)));
    debug_key().into_iter().chain(more).collect()
}

pub fn channel_pubkey(ch: &str, name: &str) -> Result<[u8; 33], String> {
    #[cfg(debug_assertions)]
    if let Some(k) = debug_keys().into_iter().find(|(c, _)| c == ch) {
        return crate::lbrykeys::public_from_private(&k.1);
    }
    let key = format!("{ch}{name}");
    if let Some(k) = KEYS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&key)) {
        return Ok(*k);
    }
    let a = crate::hub::resolve(&format!("{name}#{ch}"))?;
    let r = a.items.first().ok_or("Kanal im Netz nicht gefunden")?;
    if r.info.kind != "channel" || r.claim_id.to_ascii_lowercase() != ch || r.height == 0 {
        return Err("Kanal im Netz nicht bestätigt".into());
    }
    let pk: [u8; 33] = r.info.public_key.clone().ok_or("Kanal ohne Schlüssel")?.try_into().map_err(|_| "Kanalschlüssel hat falsche Länge".to_string())?;
    KEYS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(key, pk);
    Ok(pk)
}

/// Beitrag aus dem Netz annehmen: Form, Signatur, dann speichern. `Ok(true)` = neu.
pub fn accept_line(line: &str) -> Result<bool, String> {
    let p = from_line(line)?;
    check_shape(&p, now_secs())?;
    if with_store(|s| s.knows(&p.id)) {
        return Ok(false);
    }
    if crate::modlist::is_blocked(&p.ch) {
        return Ok(false);
    }
    let pk = channel_pubkey(&p.ch, &p.name)?;
    verify(&p, &pk, now_secs())?;
    let (ch, text, kind) = (p.ch.clone(), p.text.clone(), p.kind.clone());
    let new = with_store(|s| s.add_verified(p)) == Added::New;
    if new {
        CHANGES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    if new && kind == "post" {
        crate::modlist::apply_mod_post(&ch, &text);
    }
    Ok(new)
}

/// Eigenen Beitrag erstellen (signiert mit dem Kanal der Wallet), speichern und für das Netz zurückgeben.
pub fn create(channel: &str, kind: &str, reference: &str, text: &str, img: &str, vid: &str) -> Result<Post, String> {
    let text = clean_text(text)?;
    let reference = reference.trim().to_ascii_lowercase();
    let img = img.trim().to_ascii_lowercase();
    let vid = vid.trim().to_ascii_lowercase();
    if !vid.is_empty() && (!is_hex(&vid, 40) || kind != "post") {
        return Err("Video-Bezug ungültig (nur bei einem neuen Beitrag, 40 Hex-Zeichen)".into());
    }
    if !img.is_empty() && !is_hex(&img, 64) {
        return Err("Bild-Hash ungültig".into());
    }
    if !img.is_empty() && crate::feed_img::read(&img).is_none() {
        return Err("Das Bild liegt nicht auf diesem Node (bitte noch einmal hochladen)".into());
    }
    #[cfg(debug_assertions)]
    if let Some((c, k)) = debug_key() {
        // Nur in Entwicklungs-Builds: Tests mit festem Schlüssel statt Wallet (LBRY_FEED_TEST_CH / LBRY_FEED_TEST_PRIV)
        let ts = now_secs();
        let tmp = Post { vid: vid.clone(), id: String::new(), ch: c.clone(), name: format!("@test{}", &c[..4]), ts, kind: kind.into(), reference: reference.clone(), text: text.clone(), sig: String::new(), img: img.clone() };
        let sig = crate::lbrykeys::ecdsa_sign_compact(&k, &digest_of(&tmp)?)?;
        let p = build(&c, &format!("@test{}", &c[..4]), ts, kind, &reference, &text, &img, &vid, &to_hex(&sig))?;
        check_shape(&p, now_secs())?;
        with_store(|st| st.add_verified(p.clone()));
        return Ok(p);
    }
    let s = crate::wallet_run::sign_data(channel, &signed_data(kind, &reference, &text, &img, &vid))?;
    let ts: u64 = s.ts.parse().map_err(|_| "Zeit ungültig".to_string())?;
    let p = build(&s.channel_id, &s.channel_name, ts, kind, &reference, &text, &img, &vid, &s.signature)?;
    check_shape(&p, now_secs())?;
    with_store(|st| st.add_verified(p.clone()));
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lbrykeys::{ecdsa_sign_compact, public_from_private};

    const CH: &str = "0102030405060708090a0b0c0d0e0f1011121314";

    fn signed(kind: &str, reference: &str, text: &str, ts: u64, key: &[u8; 32]) -> Post {
        let mut p = Post { vid: String::new(), id: String::new(), ch: CH.into(), name: "@test".into(), ts, kind: kind.into(), reference: reference.into(), text: text.into(), sig: String::new(), img: String::new() };
        let d = digest_of(&p).unwrap();
        let sig = ecdsa_sign_compact(key, &d).unwrap();
        p.id = make_id(&d, &sig);
        p.sig = to_hex(&sig);
        p
    }

    fn tmpdir(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("feed-test-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    const NOW: u64 = 1_800_000_000;

    #[test]
    fn hinweise_fuer_die_glocke() {
        let k = [7u8; 32];
        let other = "aa".repeat(20);
        let mut st = Store::new(tmpdir("notes"));
        let mine = signed("post", "", "Mein Beitrag", NOW, &k);
        st.add_verified(mine.clone());
        let mut rep = signed("reply", &mine.id, "Gute Idee", NOW + 5, &k);
        rep.ch = other.clone();
        rep.name = "@fremd".into();
        st.add_verified(rep.clone());
        let mut lk = signed("like", &mine.id, "", NOW + 6, &k);
        lk.ch = other.clone();
        lk.name = "@fremd".into();
        st.add_verified(lk);
        let mut men = signed("post", "", "Hallo @test wie gehts", NOW + 7, &k);
        men.ch = other.clone();
        men.name = "@fremd".into();
        st.add_verified(men);
        let mut egal = signed("post", "", "Nichts besonderes", NOW + 8, &k);
        egal.ch = other.clone();
        st.add_verified(egal);
        let n = st.notes(&[CH.to_string()], NOW, 50);
        let arten: Vec<&str> = n.iter().map(|x| x.0.as_str()).collect();
        assert_eq!(arten, vec!["mention", "like", "reply"]);
        // nach dem Zeitpunkt der Antwort bleibt nur Rest
        assert_eq!(st.notes(&[CH.to_string()], NOW + 5, 50).len(), 2);
        // eigene Beiträge lösen nichts aus
        assert!(st.notes(&[other], NOW, 50).iter().all(|x| x.0 != "reply" || x.2.is_empty() == false));
    }

    #[test]
    fn erwaehnungen_sind_ganze_namen() {
        assert_eq!(mentioned("Hallo @Nord, frag @nord-licht. Und @a.b! @a.b."), vec!["nord", "nord-licht", "a.b"]);
        assert!(mentioned("post@nord.de und @ allein, @").is_empty());
        assert!(mentions("Hallo @nordlicht", "nordlicht") && !mentions("Hallo @nordlicht", "nord"));
        assert_eq!(mentioned("@über_uns"), vec!["über_uns"]);
    }

    #[test]
    fn antworten_gehen_auch_an_den_gemeinten() {
        let k = [7u8; 32];
        let fremd = "bb".repeat(20);
        let von = |kind: &str, r: &str, text: &str, ts: u64, ch: &str, name: &str| {
            let mut p = signed(kind, r, text, ts, &k);
            p.ch = ch.into();
            p.name = name.into();
            p.id = to_hex(&sha256(format!("{kind}{r}{text}{ts}{ch}").as_bytes()));
            p
        };
        let dir = tmpdir("audience");
        let mut st = Store::new(&dir);
        let mein = signed("post", "", "Mein Beitrag", NOW, &k);
        st.add_verified(mein.clone());
        let antwort = von("reply", &mein.id, "Gute Idee", NOW + 1, &fremd, "@fremd");
        st.add_verified(antwort.clone());
        // Antwort: in das Thema des Schreibers und in das des Gemeinten
        assert_eq!(st.audience(&antwort), vec![fremd.clone(), CH.to_string()]);
        // Der eigene Beitrag und eine Antwort auf sich selbst: nur einmal
        assert_eq!(st.audience(&mein), vec![CH.to_string()]);
        assert_eq!(st.audience(&signed("reply", &mein.id, "Nachtrag", NOW + 2, &k)), vec![CH.to_string()]);
        // Ein Beitrag zu einem Video geht auch in dessen Thema
        let mut zum_video = von("post", "", "Schön", NOW + 2, &fremd, "@fremd");
        zum_video.vid = "ab".repeat(20);
        assert_eq!(st.audience(&zum_video), vec![fremd.clone(), format!("v:{}", "ab".repeat(20))]);

        // Nachreichen an jemanden, der nicht im Netz war: was andere zum Kanal geschrieben haben, älteste zuerst
        st.add_verified(von("post", "", "Nichts besonderes", NOW + 3, &fremd, "@fremd"));
        let ruf = von("post", "", "Schaut bei @test vorbei", NOW + 4, &fremd, "@fremd");
        st.add_verified(ruf.clone());
        let ids = |v: Vec<Post>| v.into_iter().map(|p| p.id).collect::<Vec<_>>();
        assert_eq!(ids(st.concerning(CH, 20)), vec![antwort.id.clone(), ruf.id.clone()]);
        assert_eq!(ids(st.concerning(CH, 1)), vec![ruf.id.clone()]);
        // Gelöscht: Statt der Antwort kommt die Löschung, und sie geht dorthin, wo die Antwort war
        let weg = von("del", &antwort.id, "", NOW + 5, &fremd, "@fremd");
        st.add_verified(weg.clone());
        assert_eq!(st.audience(&weg), vec![fremd.clone(), CH.to_string()]);
        assert_eq!(ids(st.concerning(CH, 20)), vec![ruf.id.clone(), weg.id.clone()]);
        // Ein Fremder kann eine Antwort nicht löschen
        st.add_verified(von("del", &ruf.id, "", NOW + 6, &"cc".repeat(20), "@boese"));
        assert_eq!(ids(st.concerning(CH, 20)), vec![ruf.id, weg.id]);
        assert_eq!(st.named("test"), vec![CH.to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn volle_kanalliste_macht_platz() {
        let k = [7u8; 32];
        let dir = tmpdir("platz");
        let mut st = Store::new(&dir);
        for i in 0..MAX_CHANNELS + 3 {
            let mut p = signed("post", "", "x", NOW + ((i * 7) % 600) as u64, &k);
            p.ch = format!("{i:040x}");
            p.id = format!("{i:064x}");
            assert_eq!(st.add_verified(p), Added::New);
        }
        assert_eq!(st.channels().len(), MAX_CHANNELS);
        // Gegangen ist, von wem am längsten nichts kam, samt Datei
        assert!(!st.by_ch.contains_key(&format!("{:040x}", 0)) && !dir.join(format!("{:040x}.log", 0)).exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), MAX_CHANNELS);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wer_hat_reagiert() {
        let k = [7u8; 32];
        let a = "aa".repeat(20);
        let b = "bb".repeat(20);
        let mut st = Store::new(tmpdir("reacts"));
        let mine = signed("post", "", "Mein Beitrag", NOW, &k);
        st.add_verified(mine.clone());
        for (i, (kind, ch, nm)) in [("like", &a, "@a"), ("like", &a, "@a"), ("like", &b, "@b"), ("repost", &b, "@b"), ("reply", &a, "@a")].iter().enumerate() {
            let mut p = signed(kind, &mine.id, if *kind == "reply" { "Antwort" } else { "" }, NOW + 1 + i as u64, &k);
            p.ch = ch.to_string();
            p.name = nm.to_string();
            p.id = format!("{:064x}", 0x1000 + i);
            st.add_verified(p);
        }
        let r = st.reacts(&mine.id, 50);
        let arten: Vec<&str> = r.iter().map(|x| x.kind.as_str()).collect();
        // neueste zuerst; doppelter Like desselben Kanals zählt einmal
        assert_eq!(arten, vec!["reply", "repost", "like", "like"]);
        assert_eq!(st.reacts(&mine.id, 2).len(), 2);
        assert!(st.reacts(&"c".repeat(64), 50).is_empty());
    }

    #[test]
    fn signatur_pruefen() {
        let k = [7u8; 32];
        let pk = public_from_private(&k).unwrap();
        let p = signed("post", "", "Hallo Welt ü", NOW, &k);
        verify(&p, &pk, NOW).unwrap();
        // anderer Schlüssel
        let pk2 = public_from_private(&[8u8; 32]).unwrap();
        assert!(verify(&p, &pk2, NOW).is_err());
        // Text verändert -> ID passt nicht
        let mut q = p.clone();
        q.text = "Hallo Welt!".into();
        assert!(verify(&q, &pk, NOW).unwrap_err().contains("ID"));
        // Zeit verändert
        let mut q = p.clone();
        q.ts += 1;
        assert!(verify(&q, &pk, NOW).is_err());
        // Art verändert
        let mut q = p.clone();
        q.kind = "quote".into();
        q.reference = "a".repeat(64);
        assert!(verify(&q, &pk, NOW).is_err());
    }

    #[test]
    fn beitrag_zu_einem_video() {
        let k = [7u8; 32];
        let pk = public_from_private(&k).unwrap();
        let vid = "ab".repeat(20);
        let mut p = Post { vid: vid.clone(), id: String::new(), ch: CH.into(), name: "@test".into(), ts: NOW, kind: "post".into(), reference: String::new(), text: "Zum Video".into(), sig: String::new(), img: String::new() };
        let d = digest_of(&p).unwrap();
        let sig = ecdsa_sign_compact(&k, &d).unwrap();
        p.id = make_id(&d, &sig);
        p.sig = to_hex(&sig);
        verify(&p, &pk, NOW).unwrap();
        assert_eq!(from_line(&to_line(&p)).unwrap(), p);
        // Video-Bezug nachträglich ändern oder entfernen bricht die Signatur
        let mut q = p.clone();
        q.vid = "cd".repeat(20);
        assert!(verify(&q, &pk, NOW).is_err());
        q.vid = String::new();
        assert!(verify(&q, &pk, NOW).is_err());
        // nur 40 Hex und nur bei Art "post"
        let mut q = p.clone();
        q.vid = "xyz".into();
        assert!(check_shape(&q, NOW).is_err());
        // Anzeige: nur Beiträge zu diesem Video, auch aus nicht verfolgten Kanälen
        let dir = tmpdir("vid");
        let mut s = Store::new(&dir);
        s.add_verified(p.clone());
        let other = signed("post", "", "Ohne Video", NOW - 5, &k);
        s.add_verified(other);
        let v = s.timeline_v(&[], 10, 0, "", &[], "", &vid);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].post.text, "Zum Video");
        assert_eq!(s.video_recent(&vid, 5).len(), 1);
        assert_eq!(s.video_recent(&"cd".repeat(20), 5).len(), 0);
        // alte Zeilen ohne vid bleiben gültig
        assert!(!to_line(&signed("post", "", "alt", NOW, &k)).contains("vid"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn zeile_hin_und_zurueck() {
        let k = [7u8; 32];
        let p = signed("post", "", "Zeile \"mit\" Umbruch\nund ü", NOW, &k);
        let back = from_line(&to_line(&p)).unwrap();
        assert_eq!(back, p);
        assert!(from_line("{}").is_err());
        assert!(from_line("kein json").is_err());
        assert!(from_line(&"x".repeat(LINE_MAX + 1)).is_err());
    }

    #[test]
    fn grenzen() {
        let k = [7u8; 32];
        let ok = signed("post", "", &"a".repeat(TEXT_MAX_CHARS), NOW, &k);
        check_shape(&ok, NOW).unwrap();
        assert!(check_shape(&signed("post", "", &"a".repeat(TEXT_MAX_CHARS + 1), NOW, &k), NOW).is_err());
        assert!(check_shape(&signed("post", "", &"ü".repeat(TEXT_MAX_CHARS), NOW, &k), NOW).is_ok()); // 2000 Byte, unter der Grenze
    }

    #[test]
    fn grenzen_bytes_und_art() {
        let k = [7u8; 32];
        // 1000 Zeichen "😀" = 4000 Byte > 3000
        assert!(check_shape(&signed("post", "", &"😀".repeat(1000), NOW, &k), NOW).is_err());
        // Antwort braucht Bezug, Beitrag darf keinen haben
        assert!(check_shape(&signed("reply", "", "x", NOW, &k), NOW).is_err());
        assert!(check_shape(&signed("post", &"a".repeat(64), "x", NOW, &k), NOW).is_err());
        assert!(check_shape(&signed("reply", &"a".repeat(64), "x", NOW, &k), NOW).is_ok());
        // Like ohne Text
        assert!(check_shape(&signed("like", &"a".repeat(64), "x", NOW, &k), NOW).is_err());
        assert!(check_shape(&signed("like", &"a".repeat(64), "", NOW, &k), NOW).is_ok());
        // Zukunft und Steinzeit
        assert!(check_shape(&signed("post", "", "x", NOW + 10_000, &k), NOW).is_err());
        assert!(check_shape(&signed("post", "", "x", 5, &k), NOW).is_err());
        // Steuerzeichen
        assert!(check_shape(&signed("post", "", "a\u{0007}b", NOW, &k), NOW).is_err());
    }

    #[test]
    fn speicher_doppelte_und_neustart() {
        let d = tmpdir("a");
        let k = [7u8; 32];
        let a = signed("post", "", "eins", NOW - 20, &k);
        let b = signed("post", "", "zwei", NOW - 10, &k);
        {
            let mut s = Store::new(&d);
            assert_eq!(s.add_verified(b.clone()), Added::New);
            assert_eq!(s.add_verified(a.clone()), Added::New);
            assert_eq!(s.add_verified(a.clone()), Added::Known);
            let t = s.timeline(&[CH.to_string()], 10, 0, "", &[], "");
            assert_eq!(t.iter().map(|v| v.post.text.as_str()).collect::<Vec<_>>(), vec!["zwei", "eins"]);
        }
        let mut s2 = Store::new(&d);
        assert!(s2.knows(&a.id));
        assert_eq!(s2.timeline(&[CH.to_string()], 1, 0, "", &[], "").len(), 1);
        assert_eq!(s2.timeline(&[CH.to_string()], 10, NOW - 10, "", &[], "")[0].post.text, "eins");
        assert_eq!(s2.recent(CH, 1)[0].text, "zwei");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn zaehler_und_loeschen() {
        let d = tmpdir("b");
        let k = [7u8; 32];
        let mut s = Store::new(&d);
        let post = signed("post", "", "Haupt", NOW - 100, &k);
        let reply = signed("reply", &post.id, "Antwort", NOW - 90, &k);
        let like = signed("like", &post.id, "", NOW - 80, &k);
        let like2 = signed("like", &post.id, "", NOW - 70, &k); // selber Kanal: zählt einmal
        let rep = signed("repost", &post.id, "", NOW - 60, &k);
        for p in [&post, &reply, &like, &like2, &rep] {
            s.add_verified((*p).clone());
        }
        let t = s.timeline(&[CH.to_string()], 10, 0, "", &[], "");
        let v = t.iter().find(|v| v.post.id == post.id).unwrap();
        assert_eq!((v.likes, v.replies, v.reposts), (1, 1, 1));
        assert_eq!(s.timeline(&[CH.to_string()], 10, 0, &post.id, &[], "").len(), 1);
        // eigener Zustand und Bezug
        let t = s.timeline(&[CH.to_string()], 10, 0, "", &[CH.to_string()], "");
        let v = t.iter().find(|v| v.post.id == post.id).unwrap();
        assert!(v.liked_mine && v.reposted_mine && v.mine);
        let r = s.timeline(&[CH.to_string()], 10, 0, &post.id, &[], "");
        assert_eq!(r[0].target.as_ref().unwrap().id, post.id);
        assert!(!r[0].mine);
        // Löschen
        let del = signed("del", &post.id, "", NOW - 50, &k);
        s.add_verified(del);
        assert!(s.timeline(&[CH.to_string()], 10, 0, "", &[], "").iter().all(|v| v.post.id != post.id));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn suche_und_zustellzaehler() {
        let d = tmpdir("d");
        let k = [7u8; 32];
        let mut s = Store::new(&d);
        let a = signed("post", "", "Hallo #LBRY Welt", NOW - 20, &k);
        let b = signed("post", "", "Etwas anderes", NOW - 10, &k);
        s.add_verified(a.clone());
        s.add_verified(b.clone());
        let ch = [CH.to_string()];
        assert_eq!(s.timeline(&ch, 10, 0, "", &[], "#lbry").len(), 1);
        assert_eq!(s.timeline(&ch, 10, 0, "", &[], "ANDERES")[0].post.text, "Etwas anderes");
        assert_eq!(s.timeline(&ch, 10, 0, "", &[], "@test").len(), 2); // Kanalname
        assert_eq!(s.timeline(&ch, 10, 0, "", &[], "gibtsnicht").len(), 0);
        // Zähler: je Nachbar einmal
        record_delivery(&a.id, "n1");
        record_delivery(&a.id, "n1");
        record_delivery(&a.id, "n2");
        assert_eq!(views_of(&a.id), 2);
        assert_eq!(s.timeline(&ch, 10, 0, "", &[], "#lbry")[0].views, 2);
        assert_eq!(views_of(&b.id), 0);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn bild_im_beitrag() {
        let k = [7u8; 32];
        let pk = public_from_private(&k).unwrap();
        let mut p = Post { vid: String::new(), id: String::new(), ch: CH.into(), name: "@test".into(), ts: NOW, kind: "post".into(), reference: String::new(), text: "Mit Bild".into(), sig: String::new(), img: "ab".repeat(32) };
        let d = digest_of(&p).unwrap();
        let sig = ecdsa_sign_compact(&k, &d).unwrap();
        p.id = make_id(&d, &sig);
        p.sig = to_hex(&sig);
        verify(&p, &pk, NOW).unwrap();
        // Zeile hin und zurück
        assert_eq!(from_line(&to_line(&p)).unwrap(), p);
        // Bild austauschen -> Signatur passt nicht mehr
        let mut q = p.clone();
        q.img = "cd".repeat(32);
        assert!(verify(&q, &pk, NOW).is_err());
        // Bild entfernen -> auch ungültig
        let mut q = p.clone();
        q.img = String::new();
        assert!(verify(&q, &pk, NOW).is_err());
        // nur Bild, ohne Text, ist erlaubt; ohne beides nicht
        let mut o = p.clone();
        o.text = String::new();
        check_shape(&o, NOW).unwrap();
        o.img = String::new();
        assert!(check_shape(&o, NOW).is_err());
        // Like mit Bild ist verboten, kaputter Hash auch
        let mut l = signed("like", &"a".repeat(64), "", NOW, &k);
        l.img = "ab".repeat(32);
        assert!(check_shape(&l, NOW).is_err());
        let mut b = p.clone();
        b.img = "xyz".into();
        assert!(check_shape(&b, NOW).is_err());
        // Beiträge ohne Bild haben keine img-Angabe in der Zeile (altes Format)
        assert!(!to_line(&signed("post", "", "x", NOW, &k)).contains("img"));
    }

    #[test]
    fn grenze_je_kanal() {
        let d = tmpdir("c");
        let k = [7u8; 32];
        let mut s = Store::new(&d);
        for i in 0..(KEEP_PER_CHANNEL as u64 + 5) {
            s.add_verified(signed("post", "", &format!("n{i}"), NOW - 100_000 + i, &k));
        }
        let all = s.timeline(&[CH.to_string()], 100_000, 0, "", &[], "");
        assert_eq!(all.len(), KEEP_PER_CHANNEL);
        assert_eq!(all[0].post.text, format!("n{}", KEEP_PER_CHANNEL + 4));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn thema_ist_stabil() {
        assert_eq!(topic_bytes(CH), topic_bytes(&CH.to_ascii_uppercase()));
        assert_ne!(topic_bytes(CH), topic_bytes("ff0102030405060708090a0b0c0d0e0f10111213"));
    }
}

