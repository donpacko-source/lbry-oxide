//! Kern der Iroh-Brücke ohne Netzwerk: Nachrichtenformat und Register der Seeder.
//! Bewusst ohne iroh-Abhängigkeit, damit es sich überall testen lässt (`rustc --test`).
//! Die iroh-Anbindung (bridge_iroh.rs) ruft nur diese Funktionen auf.

use std::collections::{HashMap, HashSet};

pub const ALPN: &[u8] = b"lbry-node/bridge/0";
pub const HASH_HEX: usize = 96; // SHA-384 als Hex
pub const MAX_LINE: usize = 64 * 1024; // eine Nachricht, ohne Blob-Daten
pub const MAX_HASHES_PER_MSG: usize = 500;
/// Kennwort in HELLO: der Seeder meldet nur noch SD- und Head-Blob vollständiger Videos (VID) und beantwortet HAS.
pub const FEATURE_VID: &str = "vid1";
/// Antwort auf VID, wenn die Obergrenze erreicht ist. Kein Fehler: der Seeder bleibt verbunden.
pub const FULL: &str = "voll";

/// Hash als 48 rohe Bytes: im Speicher ein Bruchteil der Textform.
pub type H48 = [u8; 48];

pub fn h48(s: &str) -> Option<H48> {
    if !is_hash(s) {
        return None;
    }
    let v = |c: u8| if c <= b'9' { c - b'0' } else { c - b'a' + 10 };
    let b = s.as_bytes();
    let mut o = [0u8; 48];
    for (i, x) in o.iter_mut().enumerate() {
        *x = v(b[2 * i]) << 4 | v(b[2 * i + 1]);
    }
    Some(o)
}

pub fn hex(h: &H48) -> String {
    h.iter().map(|b| format!("{b:02x}")).collect()
}

/// Anfragen, je eine pro QUIC-Stream (eine Zeile Text, danach ggf. Daten).
#[derive(Debug, PartialEq, Clone)]
pub enum Req {
    /// Seeder -> Brücke: "Ich habe diese SD-Hashes (Streams)."
    Have(Vec<String>),
    /// Seeder -> Brücke: "Diese SD-Hashes habe ich nicht mehr."
    Gone(Vec<String>),
    /// Seeder -> Brücke: "Von meinen Hashes sind diese SD- oder Head-Blobs." Nur diese kündigt die Brücke
    /// im alten DHT an (wie das alte SDK). Wer nie ANN sendet (alter Seeder), wird komplett angekündigt.
    Ann(Vec<String>),
    /// Seeder -> Brücke, gleich nach dem Verbinden: "Ich kann das." Eine ältere Brücke antwortet mit NO,
    /// dann meldet der Seeder wie früher jeden Blob einzeln.
    Hello(String),
    /// Seeder -> Brücke: "Diese Videos habe ich vollständig", je Video SD-Hash und Head-Hash.
    Vid(Vec<(String, String)>),
    /// Brücke -> Seeder: "Hast du diesen Blob?" Nur, wenn die Brücke das Video zu einem Blob nicht kennt.
    Has(String),
    /// iroh-Node -> Brücke: "Wer hat diesen Hash wirklich?"
    Who(String),
    /// Brücke -> Seeder: "Gib mir diesen Blob."
    Get(String),
    /// Lebenszeichen (beide Richtungen). Antwort: Ok.
    Ping,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Resp {
    Ok,
    /// Antwort auf Who: Endpunkt-IDs (Hex) der Seeder, die verbunden sind.
    Peers(Vec<String>),
    /// Antwort auf Get: es folgen genau `len` Bytes.
    Blob(u64),
    No(String),
}

pub fn is_hash(s: &str) -> bool {
    s.len() == HASH_HEX && s.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn hashes(rest: &str) -> Result<Vec<String>, String> {
    let v: Vec<String> = rest.split_whitespace().map(|s| s.to_string()).collect();
    if v.is_empty() || v.len() > MAX_HASHES_PER_MSG {
        return Err("falsche Anzahl Hashes".into());
    }
    if let Some(bad) = v.iter().find(|h| !is_hash(h)) {
        return Err(format!("kein Hash: {}", bad.chars().take(12).collect::<String>()));
    }
    Ok(v)
}

pub fn parse_req(line: &str) -> Result<Req, String> {
    if line.len() > MAX_LINE {
        return Err("Zeile zu lang".into());
    }
    let line = line.trim_end_matches(['\r', '\n']);
    let (cmd, rest) = line.split_once(' ').unwrap_or((line, ""));
    match cmd {
        "HAVE" => Ok(Req::Have(hashes(rest)?)),
        "GONE" => Ok(Req::Gone(hashes(rest)?)),
        "ANN" => Ok(Req::Ann(hashes(rest)?)),
        "PING" => Ok(Req::Ping),
        "HELLO" => {
            let w = rest.trim();
            if w.is_empty() || w.len() > 40 || !w.bytes().all(|b| b.is_ascii_alphanumeric()) {
                return Err("HELLO ungültig".into());
            }
            Ok(Req::Hello(w.to_string()))
        }
        "VID" => {
            let v = hashes(rest)?;
            if v.len() % 2 != 0 {
                return Err("VID: Hashes nicht paarweise".into());
            }
            Ok(Req::Vid(v.chunks(2).map(|c| (c[0].clone(), c[1].clone())).collect()))
        }
        "WHO" | "GET" | "HAS" => {
            let h = rest.trim();
            if !is_hash(h) {
                return Err("kein Hash".into());
            }
            let h = h.to_string();
            Ok(match cmd {
                "WHO" => Req::Who(h),
                "HAS" => Req::Has(h),
                _ => Req::Get(h),
            })
        }
        _ => Err("unbekannter Befehl".into()),
    }
}

pub fn encode_req(r: &Req) -> String {
    match r {
        Req::Have(v) => format!("HAVE {}\n", v.join(" ")),
        Req::Gone(v) => format!("GONE {}\n", v.join(" ")),
        Req::Ann(v) => format!("ANN {}\n", v.join(" ")),
        Req::Hello(w) => format!("HELLO {w}\n"),
        Req::Vid(v) => format!("VID {}\n", v.iter().map(|(a, b)| format!("{a} {b}")).collect::<Vec<_>>().join(" ")),
        Req::Has(h) => format!("HAS {h}\n"),
        Req::Who(h) => format!("WHO {h}\n"),
        Req::Get(h) => format!("GET {h}\n"),
        Req::Ping => "PING\n".to_string(),
    }
}

pub fn encode_resp(r: &Resp) -> String {
    match r {
        Resp::Ok => "OK\n".into(),
        Resp::Peers(v) => format!("PEERS {}\n", v.join(" ")),
        Resp::Blob(n) => format!("BLOB {n}\n"),
        Resp::No(why) => format!("NO {}\n", why.replace(['\n', '\r'], " ")),
    }
}

pub fn parse_resp(line: &str) -> Result<Resp, String> {
    let line = line.trim_end_matches(['\r', '\n']);
    let (cmd, rest) = line.split_once(' ').unwrap_or((line, ""));
    match cmd {
        "OK" => Ok(Resp::Ok),
        "PEERS" => Ok(Resp::Peers(rest.split_whitespace().map(|s| s.to_string()).collect())),
        "BLOB" => rest.trim().parse::<u64>().map(Resp::Blob).map_err(|_| "Länge ungültig".to_string()),
        "NO" => Ok(Resp::No(rest.to_string())),
        _ => Err("unbekannte Antwort".into()),
    }
}

/// Grenzen gegen Missbrauch (Konzept, Punkt 6).
#[derive(Clone, Debug)]
pub struct Limits {
    pub max_seeders: usize,
    /// Einträge je Seeder: bei alten Seedern jeder Blob, bei neuen zwei je Video (SD und Head).
    pub max_hashes_per_seeder: usize,
    /// Einträge aller Seeder zusammen (rund 100 Byte Arbeitsspeicher je Eintrag).
    pub max_total: usize,
    /// Fehlversuche (falscher Hash, Zeitüberschreitung), nach denen ein Seeder gesperrt wird.
    pub max_strikes: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { max_seeders: 256, max_hashes_per_seeder: 1_000_000, max_total: 2_000_000, max_strikes: 5 }
    }
}

/// Eigene Regeln für einen einzelnen Seeder. Leer (`None`) heißt: es gilt die Voreinstellung der Brücke.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Policy {
    pub name: String,
    /// Höchstzahl Hashes dieses Seeders.
    pub cap_hashes: Option<usize>,
    /// Bandbreite, mit der die Brücke von diesem Seeder holen darf (kbit/s, 0 = unbegrenzt).
    pub bw_kbit: Option<u32>,
    pub blocked: bool,
    /// Eigenes Gerät des Betreibers (nur für die Anzeige, ändert keine Rechte).
    pub home: bool,
}

#[derive(Default)]
struct Seeder {
    /// Nur alte Seeder: jeder gemeldete Blob.
    hashes: HashSet<H48>,
    /// SD-/Head-Hashes (nur diese werden angekündigt, wenn `ann_aware`).
    ann: HashSet<H48>,
    ann_aware: bool,
    /// Neuer Seeder: meldet Videos statt Blobs.
    compact: bool,
    /// SD -> Head und umgekehrt
    vids: HashMap<H48, H48>,
    heads: HashMap<H48, H48>,
    strikes: u32,
}

impl Seeder {
    fn size(&self) -> usize {
        self.hashes.len() + 2 * self.vids.len()
    }
    fn has(&self, h: &H48) -> bool {
        self.hashes.contains(h) || self.vids.contains_key(h) || self.heads.contains_key(h)
    }
}

/// Zeile für die Anzeige.
#[derive(Clone, Debug, PartialEq)]
pub struct SeederInfo {
    pub id: String,
    pub connected: bool,
    pub hashes: usize,
    /// Zahl der Videos; `None` bei alten Seedern, die einzelne Blobs melden.
    pub videos: Option<usize>,
    pub strikes: u32,
    pub policy: Policy,
}

/// Wer ist verbunden und was hat er. Verbindung weg = Eintrag weg (nur ankündigen, solange verbunden).
#[derive(Default)]
pub struct Registry {
    lim: Limits,
    seeders: HashMap<String, Seeder>, // Schlüssel: Endpunkt-ID (Hex)
    banned: HashSet<String>,
    policies: HashMap<String, Policy>,
}

impl Registry {
    pub fn new(lim: Limits) -> Registry {
        Registry { lim, ..Default::default() }
    }

    /// Grenzen im Betrieb ändern. Wer schon verbunden ist, bleibt; nur neue Verbindungen und neue Hashes werden geprüft.
    pub fn set_limits(&mut self, lim: Limits) {
        self.lim = lim;
    }

    /// Regeln je Seeder ersetzen. Wird jemand gesperrt, fliegt er sofort raus; die Sperre bleibt nur,
    /// solange die Regel besteht (die automatische Sperrliste ist davon getrennt).
    pub fn set_policies(&mut self, p: HashMap<String, Policy>) {
        for (id, pol) in &p {
            if pol.blocked {
                self.seeders.remove(id);
            }
        }
        self.policies = p;
    }

    pub fn policy(&self, id: &str) -> Policy {
        self.policies.get(id).cloned().unwrap_or_default()
    }

    fn cap_of(&self, id: &str) -> usize {
        self.policies.get(id).and_then(|p| p.cap_hashes).unwrap_or(self.lim.max_hashes_per_seeder)
    }

    /// Alle bekannten Seeder (verbunden oder mit eigener Regel), sortiert nach ID.
    pub fn list(&self) -> Vec<SeederInfo> {
        let mut ids: Vec<&String> = self.seeders.keys().chain(self.policies.keys()).collect();
        ids.sort();
        ids.dedup();
        ids.into_iter()
            .map(|id| {
                let s = self.seeders.get(id);
                SeederInfo {
                    id: id.clone(),
                    connected: s.is_some(),
                    hashes: s.map(|x| x.size()).unwrap_or(0),
                    videos: s.filter(|x| x.compact).map(|x| x.vids.len()),
                    strikes: s.map(|x| x.strikes).unwrap_or(0),
                    policy: self.policy(id),
                }
            })
            .collect()
    }

    /// Neue Verbindung. Falsch, wenn gesperrt oder die Brücke voll ist.
    pub fn connect(&mut self, id: &str) -> Result<(), String> {
        if self.banned.contains(id) || self.policies.get(id).map(|p| p.blocked).unwrap_or(false) {
            return Err("gesperrt".into());
        }
        if !self.seeders.contains_key(id) && self.seeders.len() >= self.lim.max_seeders {
            return Err("Brücke voll".into());
        }
        self.seeders.entry(id.to_string()).or_default();
        Ok(())
    }

    pub fn seeder_count(&self) -> usize {
        self.seeders.len()
    }

    pub fn disconnect(&mut self, id: &str) {
        self.seeders.remove(id);
    }

    /// Freie Einträge für diesen Seeder: eigene Grenze und die Grenze aller zusammen.
    fn room(&self, id: &str) -> usize {
        let own = self.seeders.get(id).map(|s| s.size()).unwrap_or(0);
        let all: usize = self.seeders.values().map(|s| s.size()).sum();
        self.cap_of(id).saturating_sub(own).min(self.lim.max_total.saturating_sub(all))
    }

    pub fn have(&mut self, id: &str, hs: &[String]) -> Result<usize, String> {
        let mut room = self.room(id);
        let s = self.seeders.get_mut(id).ok_or("nicht verbunden")?;
        let mut added = 0;
        for h in hs.iter().filter_map(|h| h48(h)) {
            // Ist die Grenze erreicht, werden die übrigen Hashes ohne Fehler übergangen. Ein Fehler würde den Seeder
            // jedes Mal trennen und alles neu melden lassen (Endlosschleife bei Seedern mit sehr vielen Blobs).
            if room == 0 {
                break;
            }
            if s.hashes.insert(h) {
                added += 1;
                room -= 1;
            }
        }
        Ok(added)
    }

    pub fn gone(&mut self, id: &str, hs: &[String]) {
        if let Some(s) = self.seeders.get_mut(id) {
            for h in hs.iter().filter_map(|h| h48(h)) {
                s.hashes.remove(&h);
                s.ann.remove(&h);
                if let Some(hd) = s.vids.remove(&h) {
                    if s.heads.get(&hd) == Some(&h) {
                        s.heads.remove(&hd);
                    }
                }
            }
        }
    }

    /// Der Seeder meldet Videos statt Blobs.
    pub fn hello(&mut self, id: &str) -> Result<(), String> {
        self.seeders.get_mut(id).ok_or("nicht verbunden")?.compact = true;
        Ok(())
    }

    /// Vollständige Videos (SD, Head). Rückgabe: neu gemerkte und ob die Grenze erreicht ist.
    pub fn vid(&mut self, id: &str, v: &[(String, String)]) -> Result<(usize, bool), String> {
        let mut room = self.room(id);
        let s = self.seeders.get_mut(id).ok_or("nicht verbunden")?;
        if !s.compact {
            return Err("erst HELLO".into());
        }
        let mut added = 0;
        for (sd, head) in v.iter().filter_map(|(a, b)| Some((h48(a)?, h48(b)?))) {
            if s.vids.contains_key(&sd) {
                continue;
            }
            if room < 2 {
                return Ok((added, true));
            }
            s.vids.insert(sd, head);
            s.heads.insert(head, sd);
            added += 1;
            room -= 2;
        }
        Ok((added, false))
    }

    /// Seeder meldet, welche seiner Hashes SD/Head sind. Ab dem ersten ANN gilt er als "ann_aware".
    /// Gibt die Zahl neu gemerkter Hashes zurück (Grenze wie bei `have`).
    pub fn ann(&mut self, id: &str, hs: &[String]) -> Result<usize, String> {
        let cap = self.cap_of(id);
        let s = self.seeders.get_mut(id).ok_or("nicht verbunden")?;
        s.ann_aware = true;
        let mut added = 0;
        for h in hs.iter().filter_map(|h| h48(h)) {
            if s.ann.len() >= cap {
                break;
            }
            if s.ann.insert(h) {
                added += 1;
            }
        }
        Ok(added)
    }

    /// Endpunkt-IDs aller verbundenen Seeder, die diesen Hash gemeldet haben (sortiert, damit das Ergebnis fest ist).
    pub fn who(&self, hash: &str) -> Vec<String> {
        let Some(h) = h48(hash) else { return Vec::new() };
        let mut v: Vec<String> = self.seeders.iter().filter(|(_, s)| s.has(&h)).map(|(id, _)| id.clone()).collect();
        v.sort();
        v
    }

    /// Was ein Seeder anbietet: SD-Hash je Datei, in fester Reihenfolge. `None`: Er ist nicht verbunden oder meldet nur einzelne Blobs.
    pub fn items_of(&self, id: &str) -> Option<Vec<String>> {
        let s = self.seeders.get(id).filter(|s| s.compact)?;
        let mut v: Vec<&H48> = s.vids.keys().collect();
        v.sort_unstable();
        Some(v.into_iter().map(hex).collect())
    }

    /// Ist das der erste Blob eines gemeldeten Videos? Dann dessen SD-Hash.
    pub fn sd_of_head(&self, hash: &str) -> Option<String> {
        let h = h48(hash)?;
        self.seeders.values().find_map(|s| s.heads.get(&h)).map(hex)
    }

    /// Verbundene Seeder, die HAS verstehen.
    pub fn compact_ids(&self) -> Vec<String> {
        self.seeders.iter().filter(|(_, s)| s.compact && !s.vids.is_empty()).map(|(id, _)| id.clone()).collect()
    }

    /// Alle Hashes, die die Brücke gerade ankündigen darf: zuerst SD-Blobs (danach suchen alte Clients), dann die übrigen.
    pub fn announceable(&self) -> (Vec<H48>, Vec<H48>) {
        let (mut sd, mut rest) = (Vec::new(), Vec::new());
        for s in self.seeders.values() {
            sd.extend(s.vids.keys().copied());
            rest.extend(s.vids.values().copied());
            if s.ann_aware {
                rest.extend(s.ann.iter().filter(|h| s.hashes.contains(*h)).copied());
            } else {
                rest.extend(s.hashes.iter().copied());
            }
        }
        for v in [&mut sd, &mut rest] {
            v.sort_unstable();
            v.dedup();
        }
        (sd, rest)
    }

    /// Für die Anzeige: Videos neuer Seeder und einzelne Blobs alter Seeder (Mehrfaches wird mehrfach gezählt).
    pub fn counts(&self) -> (usize, usize) {
        self.seeders.values().fold((0, 0), |(v, h), s| (v + s.vids.len(), h + s.hashes.len()))
    }

    /// Sperre von außen setzen (z. B. beim Start aus der Sperrdatei).
    pub fn ban(&mut self, id: &str) {
        self.seeders.remove(id);
        self.banned.insert(id.to_string());
    }

    /// Ein erfolgreicher Abruf setzt die Fehlpunkte zurück: wer liefert, darf nicht wegen alter Fehler fliegen.
    pub fn clear_strikes(&mut self, id: &str) {
        if let Some(s) = self.seeders.get_mut(id) {
            s.strikes = 0;
        }
    }

    /// Ein Seeder hat Mist geliefert (falscher Hash, kein Blob). Gibt true zurück, wenn er jetzt gesperrt ist.
    pub fn strike(&mut self, id: &str) -> bool {
        let over = match self.seeders.get_mut(id) {
            Some(s) => {
                s.strikes += 1;
                s.strikes >= self.lim.max_strikes
            }
            None => false,
        };
        if over {
            self.seeders.remove(id);
            self.banned.insert(id.to_string());
        }
        over
    }
}

/// Merkt sich zu Streams, die über die Brücke laufen, SD-Hash und Reihenfolge der Blobs (aus den SD-Blobs).
/// Damit weiß die Brücke, zu welchem Video ein Blob gehört, und kann die nächsten vom Seeder vorladen.
/// Begrenzt: höchstens PLAN_MAX_STREAMS Streams und PLAN_MAX_TOTAL Hashes insgesamt (der am längsten nicht genutzte fliegt zuerst raus).
pub const PLAN_MAX_STREAMS: usize = 2_000;
pub const PLAN_MAX_TOTAL: usize = 300_000;
pub const PLAN_MAX_PER_STREAM: usize = 20_000;

#[derive(Default)]
pub struct Plans {
    /// SD-Hash, Blobs in Reihenfolge, zuletzt genutzt (Zähler)
    streams: HashMap<u32, (H48, Vec<H48>, u64)>,
    pos: HashMap<H48, (u32, u32)>,
    sds: HashMap<H48, u32>,
    total: usize,
    next_id: u32,
    clock: u64,
}

impl Plans {
    pub fn new() -> Plans {
        Plans::default()
    }

    fn drop_oldest(&mut self) {
        let Some(old) = self.streams.iter().min_by_key(|(_, s)| s.2).map(|(k, _)| *k) else { return };
        if let Some((sd, v, _)) = self.streams.remove(&old) {
            self.total -= v.len();
            self.sds.remove(&sd);
            for h in v {
                if self.pos.get(&h).map(|p| p.0) == Some(old) {
                    self.pos.remove(&h);
                }
            }
        }
    }

    /// Neuen Stream eintragen (Daten-Blobs in Reihenfolge). Ist er schon bekannt, passiert nichts.
    pub fn add(&mut self, sd: &str, hashes: &[String]) -> bool {
        let Some(sd) = h48(sd) else { return false };
        let hashes: Vec<H48> = hashes.iter().filter_map(|h| h48(h)).collect();
        if hashes.is_empty() || hashes.len() > PLAN_MAX_PER_STREAM || self.sds.contains_key(&sd) {
            return false;
        }
        while !self.streams.is_empty() && (self.streams.len() >= PLAN_MAX_STREAMS || self.total + hashes.len() > PLAN_MAX_TOTAL) {
            self.drop_oldest();
        }
        self.next_id = self.next_id.wrapping_add(1);
        self.clock += 1;
        let id = self.next_id;
        for (i, h) in hashes.iter().enumerate() {
            self.pos.insert(*h, (id, i as u32));
        }
        self.total += hashes.len();
        self.sds.insert(sd, id);
        self.streams.insert(id, (sd, hashes, self.clock));
        true
    }

    pub fn knows(&self, sd: &str) -> bool {
        h48(sd).map(|h| self.sds.contains_key(&h)).unwrap_or(false)
    }

    /// SD-Hash des Videos, zu dem dieser Blob gehört.
    pub fn sd_of(&self, hash: &str) -> Option<String> {
        let (id, _) = self.pos.get(&h48(hash)?)?;
        self.streams.get(id).map(|s| hex(&s.0))
    }

    /// Die bis zu `k` Hashes, die in dem Stream direkt nach `hash` kommen (leer, wenn unbekannt).
    pub fn next(&mut self, hash: &str, k: usize) -> Vec<String> {
        let Some((id, i)) = h48(hash).and_then(|h| self.pos.get(&h).copied()) else { return Vec::new() };
        self.clock += 1;
        let c = self.clock;
        match self.streams.get_mut(&id) {
            Some(s) => {
                s.2 = c;
                s.1.iter().skip(i as usize + 1).take(k).map(hex).collect()
            }
            None => Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.streams.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(c: char) -> String {
        std::iter::repeat(c).take(HASH_HEX).collect()
    }

    fn ann_all(r: &Registry) -> Vec<String> {
        let (a, b) = r.announceable();
        a.iter().chain(b.iter()).map(hex).collect()
    }

    #[test]
    fn nachrichten_hin_und_zurueck() {
        for r in [Req::Have(vec![h('a'), h('b')]), Req::Gone(vec![h('c')]), Req::Ann(vec![h('a')]), Req::Who(h('d')), Req::Get(h('e')), Req::Ping, Req::Hello(FEATURE_VID.into()), Req::Vid(vec![(h('a'), h('b')), (h('c'), h('d'))]), Req::Has(h('f'))] {
            assert_eq!(parse_req(&encode_req(&r)).unwrap(), r);
        }
        for r in [Resp::Ok, Resp::Peers(vec!["ab".into(), "cd".into()]), Resp::Peers(vec![]), Resp::Blob(2097151), Resp::No("fehlt".into())] {
            assert_eq!(parse_resp(&encode_resp(&r)).unwrap(), r);
        }
    }

    #[test]
    fn schlechte_eingaben_werden_abgelehnt() {
        assert!(parse_req("HAVE").is_err());
        assert!(parse_req("GET xyz").is_err());
        assert!(parse_req(&format!("GET {}", h('A'))).is_err()); // Großbuchstaben nicht erlaubt
        assert!(parse_req(&format!("GET {}0", h('a'))).is_err()); // 97 Zeichen
        assert!(parse_req("PONG").is_err());
        assert!(parse_req("HELLO").is_err() && parse_req("HELLO a b").is_err());
        assert!(parse_req(&format!("VID {}", h('a'))).is_err()); // nicht paarweise
        let viele = vec![h('a'); MAX_HASHES_PER_MSG + 1].join(" ");
        assert!(parse_req(&format!("HAVE {viele}")).is_err());
        assert!(parse_req(&format!("HAVE {}", "a".repeat(MAX_LINE))).is_err());
        // Zeilenumbruch in Fehlertext darf die Antwort nicht aufspalten
        assert_eq!(encode_resp(&Resp::No("a\nb".into())), "NO a b\n");
    }

    #[test]
    fn register_und_ankuendigung() {
        let mut r = Registry::new(Limits::default());
        r.connect("s1").unwrap();
        r.connect("s2").unwrap();
        assert_eq!(r.have("s1", &[h('a'), h('b')]).unwrap(), 2);
        assert_eq!(r.have("s2", &[h('b'), h('c')]).unwrap(), 2);
        assert_eq!(r.have("s1", &[h('a')]).unwrap(), 0); // doppelt
        assert_eq!(r.who(&h('b')), vec!["s1".to_string(), "s2".to_string()]);
        assert_eq!(ann_all(&r), vec![h('a'), h('b'), h('c')]);
        r.disconnect("s1");
        assert_eq!(r.who(&h('a')), Vec::<String>::new());
        assert_eq!(ann_all(&r), vec![h('b'), h('c')]); // nur solange verbunden
        r.gone("s2", &[h('b')]);
        assert_eq!(ann_all(&r), vec![h('c')]);
        assert!(r.have("niemand", &[h('a')]).is_err());
    }

    #[test]
    fn nur_sd_und_head_ankuendigen() {
        let mut r = Registry::new(Limits::default());
        r.connect("neu").unwrap();
        r.connect("alt").unwrap();
        r.have("neu", &[h('a'), h('b'), h('c')]).unwrap();
        r.have("alt", &[h('d'), h('e')]).unwrap();
        // alter Seeder ohne ANN: alles. Neuer ohne ANN bisher auch.
        assert_eq!(ann_all(&r).len(), 5);
        r.ann("neu", &[h('a'), h('z')]).unwrap(); // z gehört nicht zu seinen Hashes
        assert_eq!(ann_all(&r), vec![h('a'), h('d'), h('e')]);
        // WHO bleibt vollständig (direkter Abruf aller Blobs)
        assert_eq!(r.who(&h('b')), vec!["neu".to_string()]);
        r.gone("neu", &[h('a')]);
        assert_eq!(ann_all(&r), vec![h('d'), h('e')]);
        assert!(r.ann("niemand", &[h('a')]).is_err());
        // ANN-bewusster Seeder ohne SD/Head: nichts
        r.ann("alt", &[h('y')]).unwrap();
        assert!(ann_all(&r).is_empty());
    }

    #[test]
    fn neuer_seeder_meldet_videos() {
        let mut r = Registry::new(Limits { max_hashes_per_seeder: 5, ..Limits::default() });
        r.connect("neu").unwrap();
        assert!(r.vid("neu", &[(h('a'), h('b'))]).is_err()); // erst HELLO
        r.hello("neu").unwrap();
        assert!(r.compact_ids().is_empty()); // hat noch nichts
        // fünf Einträge reichen für zwei Videos, das dritte passt nicht mehr
        assert_eq!(r.vid("neu", &[(h('a'), h('b')), (h('c'), h('d')), (h('e'), h('f'))]).unwrap(), (2, true));
        assert_eq!(r.vid("neu", &[(h('a'), h('b'))]).unwrap(), (0, false)); // doppelt ist kein Fehler
        assert_eq!(r.who(&h('a')), vec!["neu"]);
        assert_eq!(r.who(&h('d')), vec!["neu"]);
        assert!(r.who(&h('f')).is_empty());
        assert_eq!(r.sd_of_head(&h('d')), Some(h('c')));
        assert_eq!(r.announceable().0.len(), 2); // SD-Blobs getrennt vorn
        assert_eq!(r.counts(), (2, 0));
        let l = r.list();
        assert_eq!((l[0].hashes, l[0].videos), (4, Some(2)));
        r.gone("neu", &[h('a')]);
        assert!(r.who(&h('b')).is_empty()); // der Head verschwindet mit
        assert_eq!(r.vid("neu", &[(h('e'), h('f'))]).unwrap(), (1, false)); // wieder Platz
        r.disconnect("neu");
        assert!(ann_all(&r).is_empty());
    }

    #[test]
    fn gesamtgrenze_schuetzt_die_bruecke() {
        let mut r = Registry::new(Limits { max_total: 5, ..Limits::default() });
        r.connect("alt").unwrap();
        r.connect("neu").unwrap();
        r.hello("neu").unwrap();
        assert_eq!(r.have("alt", &[h('1'), h('2')]).unwrap(), 2);
        assert_eq!(r.vid("neu", &[(h('a'), h('b')), (h('c'), h('d'))]).unwrap(), (1, true));
        assert_eq!(r.have("alt", &[h('3'), h('4')]).unwrap(), 1);
    }

    #[test]
    fn sperre_von_aussen() {
        let mut r = Registry::new(Limits::default());
        r.connect("x").unwrap();
        r.ban("x");
        assert!(r.connect("x").is_err());
        assert_eq!(r.who(&h('a')), Vec::<String>::new());
    }

    #[test]
    fn grenzen_und_sperre() {
        let mut r = Registry::new(Limits { max_seeders: 2, max_hashes_per_seeder: 2, max_total: 1000, max_strikes: 2 });
        r.connect("a").unwrap();
        r.connect("b").unwrap();
        assert!(r.connect("c").is_err()); // voll
        assert!(r.connect("a").is_ok()); // bekannter Seeder darf erneut melden
        // Über der Grenze: die ersten passen, der Rest wird ohne Fehler übergangen
        assert_eq!(r.have("a", &[h('1'), h('2'), h('3')]).unwrap(), 2);
        assert_eq!(r.who(&h('3')), Vec::<String>::new());
        assert!(!r.strike("b"));
        assert!(r.strike("b")); // zweiter Fehler: gesperrt
        assert!(r.connect("b").is_err());
        r.connect("c").unwrap(); // Platz wieder frei
    }

    #[test]
    fn eigene_regeln_je_seeder() {
        let mut r = Registry::new(Limits { max_seeders: 5, max_hashes_per_seeder: 10, max_total: 1000, max_strikes: 5 });
        r.connect("a").unwrap();
        r.connect("b").unwrap();
        let mut m = HashMap::new();
        m.insert("a".to_string(), Policy { name: "Pi".into(), cap_hashes: Some(1), bw_kbit: Some(512), blocked: false, home: false });
        m.insert("b".to_string(), Policy { blocked: true, ..Default::default() });
        r.set_policies(m);
        assert_eq!(r.seeder_count(), 1); // b fliegt raus
        assert!(r.connect("b").is_err());
        assert_eq!(r.have("a", &[h('1'), h('2')]).unwrap(), 1); // eigene Cap 1
        let l = r.list();
        assert_eq!(l.len(), 2);
        assert!(l[0].connected && l[0].hashes == 1 && l[0].policy.name == "Pi");
        assert!(!l[1].connected && l[1].policy.blocked);
        // Grenze im Betrieb ändern: neue Verbindung wird geprüft
        r.set_limits(Limits { max_seeders: 1, max_hashes_per_seeder: 10, max_total: 1000, max_strikes: 5 });
        assert!(r.connect("c").is_err());
        r.set_policies(HashMap::new());
        assert_eq!(r.have("a", &[h('3')]).unwrap(), 1); // Voreinstellung 10 gilt wieder
    }

    #[test]
    fn erfolg_setzt_fehlpunkte_zurueck() {
        let mut r = Registry::new(Limits { max_seeders: 5, max_hashes_per_seeder: 10, max_total: 1000, max_strikes: 3 });
        r.connect("s").unwrap();
        assert!(!r.strike("s"));
        assert!(!r.strike("s"));
        r.clear_strikes("s");
        assert!(!r.strike("s"));
        assert!(!r.strike("s"));
        assert!(r.strike("s"));
    }

    #[test]
    fn plan_naechste_blobs() {
        let mut p = Plans::new();
        let sd = h('0');
        let hs: Vec<String> = ['a', 'b', 'c', 'd', 'e', 'f'].iter().map(|c| h(*c)).collect();
        assert!(p.add(&sd, &hs));
        assert!(!p.add(&sd, &hs)); // schon bekannt
        assert!(p.knows(&sd) && !p.knows(&hs[0]));
        assert_eq!(p.sd_of(&hs[5]), Some(sd.clone()));
        assert_eq!(p.sd_of(&h('1')), None);
        assert_eq!(p.next(&hs[0], 4), hs[1..5].to_vec());
        assert_eq!(p.next(&hs[4], 4), hs[5..].to_vec());
        assert!(p.next(&hs[5], 4).is_empty());
        assert!(p.next(&h('9'), 4).is_empty());
        assert!(p.add(&h('2'), &[h('3')])); // ein einzelner Blob ist auch ein Video
        assert!(!p.add(&h('4'), &["x".into(), "y".into()])); // keine Hashes
    }

    #[test]
    fn plan_begrenzt() {
        let mut p = Plans::new();
        let x = |n: usize| format!("{n:096x}");
        for n in 0..(PLAN_MAX_STREAMS + 20) {
            assert!(p.add(&x(1_000_000 + n), &[x(n * 2 + 1), x(n * 2 + 2)]));
            p.next(&x(1), 1); // der erste Stream wird dauernd gebraucht
        }
        assert_eq!(p.len(), PLAN_MAX_STREAMS);
        // Genutztes bleibt, der am längsten ungenutzte Stream ist weg, der neueste da
        assert_eq!(p.next(&x(1), 1), vec![x(2)]);
        assert!(p.next(&x(3), 1).is_empty() && !p.knows(&x(1_000_001)));
        let n = PLAN_MAX_STREAMS + 19;
        assert_eq!(p.next(&x(n * 2 + 1), 1), vec![x(n * 2 + 2)]);
        // zu langer Stream wird abgelehnt
        let lang: Vec<String> = (0..PLAN_MAX_PER_STREAM + 1).map(|i| x(10_000_000 + i)).collect();
        assert!(!p.add(&x(7_000_000), &lang));
    }
}
