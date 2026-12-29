//! Benachrichtigungen. Der Node sammelt selbst, auch wenn gerade niemand die Oberfläche offen hat. Alle Browser und die App zeigen dieselbe
//! Liste und denselben Stand, was schon gelesen ist.
//!
//!  * Eigene Videos: Kommentare (die neuesten Videos in jeder Runde, die älteren reihum) und eingegangene LBC.
//!  * Feed: Antworten, Erwähnungen, Likes, Zitate und Weitergaben, sobald sie da sind.
//!  * Abos: neue Videos (aus der Prüfung der Abos, `subs_run.rs`) und Live-Streams.
//!  * Handel: fertige Swaps und ausgelöste Preisalarme. Node: neue Version.
//!
//! Was in `notes_off` steht, wird nicht gezeigt, und wo dafür eigens gefragt werden müsste, auch nicht mehr geholt.
//! Der Stand liegt in `notes.json`. Beim allerersten Start gilt alles Ältere als gelesen.

use crate::feed::now_secs;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;

const FILE: &str = "notes.json";
/// So viele Einträge bleiben je Bereich
const KEEP: usize = 100;
/// Was beim ersten Start noch in die Liste kommt (als gelesen)
const BACK: u64 = 7 * 86_400;
/// Bereiche zum Abwählen. „update“ gehört zu `update_hint` und steht deshalb nicht hier.
pub const KINDS: [&str; 7] = ["comment", "lbc", "reply", "like", "video", "live", "swap"];
/// Videos, die in jeder Runde nach Kommentaren gefragt werden, und wie viele ältere dazukommen
const FRONT: usize = 5;
const TURN: usize = 5;

static NEW: AtomicU64 = AtomicU64::new(0);
static REV: AtomicU64 = AtomicU64::new(0);
static ST: Mutex<Option<Stand>> = Mutex::new(None);

/// Ein Eintrag. `k`: comment, lbc, reply, mention, like, repost, quote, video, live, swap, alarm, update
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Note {
    pub id: String,
    pub k: String,
    /// Wann es passiert ist
    pub t: u64,
    /// Kanal, von dem es kommt
    pub ch: String,
    pub name: String,
    pub text: String,
    /// Worum es geht: Titel des eigenen Videos oder der Anfang des eigenen Beitrags
    pub about: String,
    /// Wohin ein Tipp führt: Claim, Beitrag oder Live-Sitzung
    pub to: String,
    pub thumb: String,
    /// LBC in Dewies oder Länge des Videos in Sekunden
    pub num: u64,
    /// Laufende Nummer in der Reihenfolge des Eintreffens
    n: u64,
    read: bool,
}

#[derive(Default, Debug)]
struct Stand {
    items: Vec<Note>,
    /// höchste vergebene Nummer, und bis wohin die Glocke schon geöffnet wurde (die rote Zahl)
    n: u64,
    seen: u64,
    /// Erster Start. Was davor passiert ist, gilt als gelesen
    born: u64,
    /// Stand je Wallet (Schlüssel: Prüfsumme des xpub)
    purses: BTreeMap<String, Purse>,
}

/// Was von einer Wallet schon bekannt ist.
#[derive(Default, Debug, Clone, PartialEq)]
struct Purse {
    /// Bis zu welcher Höhe Zahlungen bekannt sind, und welche kurz davor, darüber oder noch unbestätigt schon angesehen wurden
    height: i64,
    tx: Vec<String>,
    /// Unterstützung je eigenem Video: insgesamt, und davon aus der eigenen Wallet. `None`: noch nie nachgesehen
    boost: Option<BTreeMap<String, (u64, u64)>>,
}

/// Bereich eines Eintrags, wie er in der Einstellung steht.
pub fn group(k: &str) -> &str {
    match k {
        "mention" => "reply",
        "repost" | "quote" => "like",
        "alarm" => "swap",
        x => x,
    }
}

/// Likes und Weitergaben desselben Beitrags gehören zusammen und zählen als eine Nachricht.
fn bundle(x: &Note) -> String {
    match x.k.as_str() {
        "like" | "repost" => format!("{}:{}", x.k, x.to),
        _ => x.id.clone(),
    }
}

fn s_of(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_string()
}

fn to_value(x: &Note) -> Value {
    json!({"id": x.id, "k": x.k, "t": x.t, "ch": x.ch, "name": x.name, "text": x.text, "about": x.about, "to": x.to, "thumb": x.thumb, "num": x.num, "n": x.n, "read": x.read})
}

fn parse(text: &str) -> Stand {
    let v: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    let u = |k: &str| v[k].as_u64().unwrap_or(0);
    let items = v["items"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| Note {
            id: s_of(x, "id"),
            k: s_of(x, "k"),
            t: x["t"].as_u64().unwrap_or(0),
            ch: s_of(x, "ch"),
            name: s_of(x, "name"),
            text: s_of(x, "text"),
            about: s_of(x, "about"),
            to: s_of(x, "to"),
            thumb: s_of(x, "thumb"),
            num: x["num"].as_u64().unwrap_or(0),
            n: x["n"].as_u64().unwrap_or(0),
            read: x["read"].as_bool().unwrap_or(false),
        })
        .filter(|x| !x.id.is_empty())
        .collect();
    let purse = |p: &Value| Purse {
        height: p["height"].as_i64().unwrap_or(0),
        tx: p["tx"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(|s| s.to_string())).collect(),
        boost: p["boost"].as_object().map(|m| m.iter().map(|(k, x)| (k.clone(), (x[0].as_u64().unwrap_or(0), x[1].as_u64().unwrap_or(0)))).collect()),
    };
    let purses = v["purses"].as_object().into_iter().flatten().map(|(k, p)| (k.clone(), purse(p))).collect();
    Stand { items, n: u("n"), seen: u("seen"), born: u("born"), purses }
}

fn to_text(s: &Stand) -> String {
    let purses: serde_json::Map<String, Value> = s
        .purses
        .iter()
        .map(|(k, p)| {
            let boost = p.boost.as_ref().map(|b| b.iter().map(|(k, v)| (k.clone(), json!([v.0, v.1]))).collect::<serde_json::Map<String, Value>>());
            (k.clone(), json!({"height": p.height, "tx": p.tx, "boost": boost}))
        })
        .collect();
    json!({"v": 1, "n": s.n, "seen": s.seen, "born": s.born, "purses": purses, "items": s.items.iter().map(to_value).collect::<Vec<_>>()}).to_string()
}

impl Stand {
    fn load() -> Stand {
        let mut s = parse(&std::fs::read_to_string(FILE).unwrap_or_default());
        if s.born == 0 {
            s.born = now_secs();
        }
        s
    }

    fn save(&self) {
        let tmp = format!("{FILE}.tmp");
        if std::fs::write(&tmp, to_text(self)).is_ok() {
            let _ = std::fs::rename(&tmp, FILE);
        }
    }

    /// Neue Einträge aufnehmen, bekannte übergehen. Gibt zurück, wie viele es waren.
    fn add(&mut self, list: Vec<Note>) -> usize {
        let mut count = 0;
        for mut x in list {
            if x.id.is_empty() || self.items.iter().any(|y| y.id == x.id) {
                continue;
            }
            // Ist der Bereich voll, kommt nichts mehr hinein, was älter ist als alles darin (sonst käme Hinausgefallenes immer wieder)
            let same = |y: &&Note| group(&y.k) == group(&x.k);
            if self.items.iter().filter(same).count() >= KEEP && self.items.iter().filter(same).all(|y| y.t >= x.t) {
                continue;
            }
            x.text = x.text.chars().take(300).collect();
            x.about = x.about.chars().take(160).collect();
            self.n += 1;
            x.n = self.n;
            x.read = x.read || x.t < self.born;
            self.items.push(x);
            count += 1;
        }
        if count > 0 {
            self.items.sort_by(|a, b| (b.t, b.n).cmp(&(a.t, a.n)));
            let mut have: HashMap<String, usize> = HashMap::new();
            self.items.retain(|x| {
                let c = have.entry(group(&x.k).to_string()).or_default();
                *c += 1;
                *c <= KEEP
            });
        }
        count
    }

    /// Die rote Zahl: Ungesehenes in den gewählten Bereichen, Gebündeltes einmal.
    fn fresh(&self, off: &HashSet<String>) -> u64 {
        self.items.iter().filter(|x| x.n > self.seen && !x.read && !off.contains(group(&x.k)) && !crate::modlist::is_blocked(&x.ch)).map(bundle).collect::<HashSet<_>>().len() as u64
    }
}

fn with<T>(f: impl FnOnce(&mut Stand) -> T) -> T {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(Stand::load))
}

/// Etwas ändern, sichern und die Zahl für die Oberfläche neu ausrechnen.
fn change<T>(f: impl FnOnce(&mut Stand) -> T) -> T {
    let hidden = off();
    with(|s| {
        let r = f(s);
        s.save();
        NEW.store(s.fresh(&hidden), Relaxed);
        REV.fetch_add(1, Relaxed);
        r
    })
}

fn push(list: Vec<Note>) {
    if list.is_empty() || with(|s| list.iter().all(|x| s.items.iter().any(|y| y.id == x.id))) {
        return;
    }
    change(|s| s.add(list));
}

/// Abgewählte Bereiche.
fn off() -> HashSet<String> {
    let mut v: HashSet<String> = crate::settings::get("notes_off").unwrap_or_default().split(',').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect();
    if !crate::newver::enabled() {
        v.insert("update".into());
    }
    v
}

fn wants(k: &str) -> bool {
    !off().contains(k)
}

/// Zahl und Stand für `/api/status`, das die Oberfläche ohnehin laufend liest.
pub fn status() -> (u64, u64) {
    (NEW.load(Relaxed), REV.load(Relaxed))
}

/// Die Einstellung wurde geändert.
pub fn recount() {
    let hidden = off();
    with(|s| NEW.store(s.fresh(&hidden), Relaxed));
    REV.fetch_add(1, Relaxed);
}

pub fn list_json() -> String {
    let hidden = off();
    let (own, _) = crate::newver::numbers();
    let mut o: Vec<&String> = hidden.iter().collect();
    o.sort();
    with(|s| {
        let items: Vec<Value> = s
            .items
            .iter()
            .filter(|x| !hidden.contains(group(&x.k)) && !crate::modlist::is_blocked(&x.ch))
            .map(|x| {
                let mut v = to_value(x);
                v["g"] = json!(group(&x.k));
                v["new"] = json!(x.n > s.seen && !x.read);
                if x.k == "live" {
                    v["on"] = json!(crate::plive::known(&x.to).is_some());
                }
                v
            })
            .collect();
        // `version`: Diese Installation bekommt Hinweise auf neue Versionen (Nodes aus Update-Paketen nicht)
        json!({"ok": true, "n": s.n, "seen": s.seen, "new": s.fresh(&hidden), "off": o, "version": own.is_some(), "rev": REV.load(Relaxed), "items": items}).to_string()
    })
}

/// Die Glocke wurde geöffnet: Bis zu dieser Nummer verschwindet die rote Zahl. Was gelesen ist, bleibt davon unberührt.
pub fn seen(n: u64) {
    change(|s| s.seen = s.seen.max(n.min(s.n)));
}

/// Als gelesen merken: einen Eintrag (samt denen, die mit ihm gebündelt sind), oder alle bis zu einer Nummer.
pub fn read(id: &str, upto: u64) {
    change(|s| {
        let one = s.items.iter().find(|x| x.id == id).map(bundle);
        for x in s.items.iter_mut() {
            if x.n <= upto || one.as_ref() == Some(&bundle(x)) {
                x.read = true;
            }
        }
        s.seen = s.seen.max(upto.min(s.n));
    });
}

// ------------------------------------------------------------------ Quellen

/// Neue Videos eines Abos (gerufen von `subs_run.rs`). Sehr alte, die nur neu eingetragen wurden, sind keine Neuigkeit.
pub fn videos(id: &str, name: &str, found: &[&crate::claim::Resolved]) {
    let now = now_secs();
    let list = found
        .iter()
        .filter(|r| r.info.kind == "stream")
        .filter_map(|r| {
            let t = if r.info.release_time > 0 { r.info.release_time } else { now };
            (t <= now + 600 && now.saturating_sub(t) < 2 * BACK).then(|| video(&r.claim_id, t.min(now), id, name, &if r.info.title.is_empty() { r.name.clone() } else { r.info.title.clone() }, &r.info.thumbnail_url, r.info.duration))
        })
        .collect();
    push(list);
}

fn video(claim: &str, t: u64, ch: &str, name: &str, title: &str, thumb: &str, secs: u64) -> Note {
    Note { id: format!("vc:{claim}"), k: "video".into(), t, ch: ch.into(), name: name.into(), text: title.into(), to: claim.into(), thumb: thumb.into(), num: secs, ..Default::default() }
}

/// Aus dem Feed: Reaktionen auf eigene Beiträge, Erwähnungen, und Videos, die ein verfolgter Kanal dort ankündigt.
fn feed() {
    static LAST: AtomicU64 = AtomicU64::new(u64::MAX);
    let c = crate::feed::changes();
    if !crate::feed_net::enabled() || LAST.swap(c, Relaxed) == c {
        return;
    }
    let mine = crate::feed_net::own_channel_ids();
    let since = with(|s| s.born).saturating_sub(BACK);
    let known: Vec<String> = with(|s| s.items.iter().filter_map(|x| x.id.strip_prefix("n:").map(|i| i.to_string())).collect());
    let (notes, told, gone) = crate::feed::with_store(|st| {
        let told: Vec<crate::feed::Post> = crate::feed_net::wanted_channels().iter().filter(|c| !mine.contains(c)).flat_map(|c| st.recent(c, 20)).filter(|p| p.kind == "post" && !p.vid.is_empty() && p.ts > since && p.text.contains('▶')).collect();
        (st.notes(&mine, since, 100), told, st.gone(&known))
    });
    if !gone.is_empty() {
        change(|s| s.items.retain(|x| !x.id.strip_prefix("n:").is_some_and(|i| gone.iter().any(|g| g == i))));
    }
    let mut list: Vec<Note> = notes
        .into_iter()
        .map(|(k, p, about)| Note { id: format!("n:{}", p.id), t: p.ts, ch: p.ch, name: p.name, to: if group(&k) == "like" && k != "quote" { p.reference } else { p.id }, text: p.text, about, k, ..Default::default() })
        .collect();
    list.extend(told.into_iter().map(|p| {
        let title = p.text.split('▶').nth(1).unwrap_or("").lines().next().unwrap_or("").trim().to_string();
        video(&p.vid, p.ts, &p.ch, &p.name, &title, "", 0)
    }));
    push(list);
}

fn live() {
    let now = now_secs();
    push(crate::plive::following().into_iter().map(|(sess, ch, name, title, age)| Note { id: format!("lv:{sess}"), k: "live".into(), t: now.saturating_sub(age), ch, name, text: title, to: sess, ..Default::default() }).collect());
}

fn version() {
    if let (Some(own), Some(new)) = crate::newver::numbers() {
        if crate::newver::enabled() {
            push(vec![Note { id: format!("up:{new}"), k: "update".into(), t: now_secs(), name: new.clone(), text: own, to: new, ..Default::default() }]);
        }
    }
}

fn swaps() -> Result<(), String> {
    let mut list: Vec<Note> = crate::alarms::fired()
        .into_iter()
        .map(|a| Note { id: format!("al:{}:{}", a.id, a.fired), k: "alarm".into(), t: a.fired, name: a.rel, text: format!("{} {}", if a.above { ">" } else { "<" }, a.price), about: a.fired_px.to_string(), ..Default::default() })
        .collect();
    if crate::kdf::account_on() {
        let v: Value = serde_json::from_str(&crate::kdf::trade_list("swaps")?).map_err(|_| "Swaps nicht lesbar".to_string())?;
        list.extend(v["result"]["swaps"].as_array().into_iter().flatten().filter_map(swap));
        // Ist er fertig, braucht niemand mehr zu lesen, dass er läuft
        let done: HashSet<String> = list.iter().filter_map(|x| x.id.strip_prefix("kd:").map(|u| format!("kr:{u}"))).collect();
        if with(|s| s.items.iter().any(|x| done.contains(&x.id))) {
            change(|s| s.items.retain(|x| !done.contains(&x.id)));
        }
    }
    push(list);
    Ok(())
}

/// Ein fertiger Swap aus `my_recent_swaps`, oder ein laufender, den jemand anders mit der eigenen Order begonnen hat: Dann müssen Node und
/// KDF an bleiben. `text`: was gegeben wird, `about`: was dafür kommt, `num`: 0 fertig, 1 gescheitert, 2 läuft.
fn swap(x: &Value) -> Option<Note> {
    let runs = x["is_finished"].as_bool() != Some(true);
    if runs && x["type"].as_str() != Some("Maker") {
        return None;
    }
    let bad: HashSet<&str> = x["error_events"].as_array().into_iter().flatten().filter_map(|e| e.as_str()).collect();
    let ev = x["events"].as_array()?;
    let failed = ev.iter().any(|e| e["event"]["type"].as_str().is_some_and(|t| bad.contains(t)));
    let end = ev.iter().filter_map(|e| e["timestamp"].as_u64()).max().map(|t| t / 1000).unwrap_or(0);
    let i = &x["my_info"];
    let began = i["started_at"].as_u64().unwrap_or(0);
    let side = |a: &str, c: &str| format!("{} {}", i[a].as_str().map(|s| s.to_string()).unwrap_or_else(|| i[a].to_string()), i[c].as_str().unwrap_or(""));
    Some(Note {
        id: format!("{}:{}", if runs { "kr" } else { "kd" }, x["uuid"].as_str()?),
        k: "swap".into(),
        t: if runs { began } else { end.max(began) },
        text: side("my_amount", "my_coin"),
        about: side("other_amount", "other_coin"),
        num: if runs { 2 } else { failed as u64 },
        ..Default::default()
    })
}

// ---- Eigene Videos: Kommentare und LBC

struct Mine {
    /// Claim, Titel, Unterstützung
    list: Vec<(String, String, u64)>,
    full: u64,
    turn: usize,
    of: Vec<String>,
}

static MINE: Mutex<Mine> = Mutex::new(Mine { list: Vec::new(), full: 0, turn: 0, of: Vec::new() });

/// Eigene Veröffentlichungen aus dem Suchserver, die neuesten vorn: in jeder Runde die erste Seite, einmal am Tag alle.
fn mine() -> Result<Vec<(String, String, u64)>, String> {
    let chans = crate::feed_net::own_channel_ids();
    let now = now_secs();
    let all = MINE.lock().map(|m| m.of != chans || now < m.full || now - m.full > 86_400).unwrap_or(true);
    let mut got: Vec<(u64, String, String, u64)> = Vec::new();
    for c in chans.iter().take(10) {
        let mut off = 0u64;
        loop {
            let a = crate::hub::channel_by(c, off, 50, "release_time")?;
            let n = a.items.len() as u64;
            got.extend(a.items.iter().filter(|r| r.info.kind == "stream").map(|r| (r.info.release_time, r.claim_id.clone(), if r.info.title.is_empty() { r.name.clone() } else { r.info.title.clone() }, r.meta.support_amount)));
            off += n;
            if !all || n == 0 || off >= a.total.min(3000) {
                break;
            }
        }
    }
    got.sort_by(|a, b| b.0.cmp(&a.0));
    let mut m = MINE.lock().unwrap_or_else(|e| e.into_inner());
    if all {
        m.list.clear();
        m.full = now;
        m.of = chans;
    }
    let ids: HashSet<String> = got.iter().map(|g| g.1.clone()).collect();
    m.list.retain(|x| !ids.contains(&x.0));
    let old = std::mem::take(&mut m.list);
    m.list = got.into_iter().map(|g| (g.1, g.2, g.3)).chain(old).collect();
    Ok(m.list.clone())
}

fn comments() -> Result<(), String> {
    let list = mine()?;
    if list.is_empty() {
        return Ok(());
    }
    let own: HashSet<String> = crate::feed_net::own_channel_ids().into_iter().collect();
    let since = with(|s| s.born).saturating_sub(BACK);
    let rest = list.len().saturating_sub(FRONT);
    // Bei sehr vielen Videos mehr auf einmal, damit jedes etwa einmal am Tag an die Reihe kommt
    let turns = (rest / 144).clamp(TURN, 20);
    let turn = {
        let mut m = MINE.lock().unwrap_or_else(|e| e.into_inner());
        let at = m.turn;
        m.turn = if rest > 0 { (at + turns) % rest } else { 0 };
        at
    };
    let pick = list.iter().take(FRONT).chain((0..turns.min(rest)).map(|i| &list[FRONT + (turn + i) % rest]));
    let mut err = None;
    for (claim, title, _) in pick {
        match crate::comments::latest(claim) {
            Ok(v) => push(
                v.into_iter()
                    .filter(|c| c.time > since && !own.contains(&c.channel_id))
                    .map(|c| Note { id: format!("c:{}", c.id), k: "comment".into(), t: c.time, ch: c.channel_id, name: c.channel_name, text: c.text, about: title.clone(), to: claim.clone(), num: !c.parent_id.is_empty() as u64, ..Default::default() })
                    .collect(),
            ),
            Err(e) => err = Some(e),
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    err.map_or(Ok(()), Err)
}

/// Eingegangene LBC: Trinkgeld, Verkäufe und Überweisungen aus dem Verlauf der Wallet, Unterstützung aus den Einträgen der eigenen Videos.
fn money(xpub: &str) -> Result<(), String> {
    let tag = crate::claim::to_hex(&crate::claim::sha256(xpub.as_bytes())[..8]);
    let old = with(|s| s.purses.get(&tag).cloned());
    let first = old.is_none();
    let old = old.unwrap_or_default();
    let known: HashSet<&str> = old.tx.iter().map(|x| x.as_str()).collect();
    // Zwanzig Blöcke Abstand: So weit zurück kann sich die Kette noch ändern
    let floor = old.height - 20;
    let (all, items) = crate::hub::wallet_news(xpub, if first { 40 } else { 200 }, |id, h| (h <= 0 || h > floor) && !known.contains(id))?;
    let names: HashMap<String, String> = MINE.lock().map(|m| m.list.iter().map(|x| (x.0.clone(), x.1.clone())).collect()).unwrap_or_default();
    let now = now_secs();
    let since = if first { now - BACK } else { with(|s| s.born).saturating_sub(BACK) };
    let list: Vec<Note> = items
        .into_iter()
        .filter_map(|i| {
            let (what, sum) = match i.kind {
                "Trinkgeld" => ("tip", i.tip),
                "Verkauf" => ("sale", i.net as u64),
                "Empfangen" => ("in", i.net as u64),
                "Mining" => ("mining", i.net as u64),
                _ => return None,
            };
            let t = i.time.unwrap_or(now);
            let about = names.get(&i.claim).cloned().unwrap_or(i.name);
            // Von einer Wallet, die gerade erst dazugekommen ist, ist nichts davon neu
            (t > since).then(|| Note { id: format!("tx:{}", i.txid), k: "lbc".into(), t, text: what.into(), about, to: i.claim, num: sum, read: first, ..Default::default() })
        })
        .collect();
    let height = all.iter().map(|x| x.1).max().unwrap_or(0).max(old.height);
    let mut tx: Vec<String> = all.into_iter().filter(|(_, h)| *h <= 0 || *h > height - 20).map(|x| x.0).collect();
    tx.sort();
    let next = Purse { height, tx, boost: old.boost.clone() };
    push(list);
    if first || next != old {
        change(|s| s.purses.insert(tag.clone(), next));
    }
    boosts(xpub, &tag, old.boost)
}

/// Unterstützung, die beim Geber bleibt, steht nur in der Summe am Video. Was davon aus der eigenen Wallet kommt, zählt nicht.
fn boosts(xpub: &str, tag: &str, old: Option<BTreeMap<String, (u64, u64)>>) -> Result<(), String> {
    let list: Vec<(String, String, u64)> = MINE.lock().map(|m| m.list.clone()).unwrap_or_default();
    let was = |c: &str| old.as_ref().and_then(|o| o.get(c)).copied().unwrap_or((0, 0));
    if list.is_empty() || (old.is_some() && !list.iter().any(|x| x.2 > was(&x.0).0)) {
        return Ok(());
    }
    let mut own: HashMap<String, u64> = HashMap::new();
    if list.iter().any(|x| x.2 > 0) {
        for s in crate::hub::spend_scan_all(xpub)?.1 {
            *own.entry(s.claim_id).or_default() += s.coin.value;
        }
    }
    let (notes, next) = grown(&list, &own, old.as_ref(), now_secs());
    change(|s| s.purses.entry(tag.to_string()).or_default().boost = Some(next));
    push(notes);
    Ok(())
}

/// Vergleicht die Unterstützung je Video mit dem letzten Stand. Beim ersten Mal (`old` fehlt) wird sie nur gemerkt.
fn grown(list: &[(String, String, u64)], own: &HashMap<String, u64>, old: Option<&BTreeMap<String, (u64, u64)>>, now: u64) -> (Vec<Note>, BTreeMap<String, (u64, u64)>) {
    let mut notes = Vec::new();
    let mut next = old.cloned().unwrap_or_default();
    for (claim, title, sum) in list {
        let was = next.get(claim).copied().unwrap_or((0, 0));
        let mine = own.get(claim).copied().unwrap_or(0);
        let more = sum.saturating_sub(mine).saturating_sub(was.0.saturating_sub(was.1));
        if old.is_some() && more > 0 {
            notes.push(Note { id: format!("sp:{claim}:{sum}"), k: "lbc".into(), t: now, text: "boost".into(), about: title.clone(), to: claim.clone(), num: more, ..Default::default() });
        }
        if *sum > 0 || was.0 > 0 {
            next.insert(claim.clone(), (*sum, mine));
        }
    }
    (notes, next)
}

// ------------------------------------------------------------------ Ablauf

/// Ist diese Quelle wieder an der Reihe? Nach Fehlern schon nach zwei Minuten.
fn due(what: &'static str, every: u64, f: impl FnOnce() -> Result<(), String>) {
    static AT: Mutex<Vec<(&'static str, u64)>> = Mutex::new(Vec::new());
    let now = now_secs();
    let last = AT.lock().map(|v| v.iter().find(|x| x.0 == what).map(|x| x.1)).unwrap_or(None);
    if last.is_some_and(|t| now >= t && now - t < every) {
        return;
    }
    let r = f();
    let at = if r.is_ok() || every < 120 { now } else { (now + 120).saturating_sub(every) };
    let mut v = AT.lock().unwrap_or_else(|e| e.into_inner());
    v.retain(|x| x.0 != what);
    v.push((what, at));
}

/// Eine Runde: nachsehen, was an der Reihe ist. `asked`: Jemand hat die Glocke geöffnet oder das Handy ist aufgewacht, dann schon nach zwei
/// Minuten. Läuft schon eine Runde, kehrt der Aufruf sofort zurück.
pub fn round(asked: bool) {
    static RUN: Mutex<()> = Mutex::new(());
    let Ok(_run) = RUN.try_lock() else { return };
    // Ein schlafendes Handy hält auch die Uhr an, nach der die Abos sonst geprüft werden
    if asked && crate::droid::on() && wants("video") {
        crate::subs_run::catch_up();
    }
    feed();
    live();
    version();
    if wants("swap") {
        due("swap", 55, swaps);
    }
    // Auf dem Handy seltener, das spart Akku und Daten
    let every = std::env::var("LBRY_NOTES_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(match crate::droid::on() {
        true => 1680,
        false if asked => 120,
        false => 600,
    });
    let (c, m) = (wants("comment"), wants("lbc"));
    if let Some(xpub) = crate::wallet_run::xpub_of_wallet().ok().filter(|_| c || m) {
        if c {
            due("comment", every, comments);
        }
        if m {
            due("lbc", every, || {
                // Die Titel und die Unterstützung stehen in der Liste der eigenen Videos
                if !c {
                    mine()?;
                }
                money(&xpub)
            });
        }
    }
}

pub fn start() {
    recount();
    crate::thr::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(20));
        loop {
            round(false);
            std::thread::sleep(std::time::Duration::from_secs(20));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(id: &str, k: &str, t: u64, to: &str) -> Note {
        Note { id: id.into(), k: k.into(), t, to: to.into(), ..Default::default() }
    }

    #[test]
    fn neues_zaehlt_bis_die_glocke_aufgeht() {
        let mut s = Stand { born: 1000, ..Default::default() };
        let none = HashSet::new();
        // Vom ersten Start an neu, Älteres gilt als gelesen
        assert_eq!(s.add(vec![n("c:1", "comment", 900, "a"), n("c:2", "comment", 1100, "a"), n("n:1", "like", 1101, "p"), n("n:2", "like", 1102, "p"), n("n:3", "repost", 1103, "p")]), 5);
        assert_eq!(s.fresh(&none), 3, "Kommentar, zwei Likes zusammen, eine Weitergabe");
        assert_eq!(s.add(vec![n("c:2", "comment", 1100, "a")]), 0, "nichts doppelt");
        assert_eq!(s.fresh(&["like".to_string()].into()), 1, "abgewählte Bereiche zählen nicht");
        assert_eq!(s.items.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), ["n:3", "n:2", "n:1", "c:2", "c:1"]);
        // Geöffnet: Die Zahl ist weg, gelesen ist noch nichts
        s.seen = s.n;
        assert_eq!(s.fresh(&none), 0);
        assert_eq!(s.items.iter().filter(|x| !x.read).count(), 4);
        // Was verspätet ankommt, aber früher geschrieben wurde, zählt trotzdem
        s.add(vec![n("c:3", "comment", 1050, "a")]);
        assert_eq!(s.fresh(&none), 1);
    }

    #[test]
    fn stand_hin_und_zurueck() {
        let mut s = Stand { born: 5, seen: 1, ..Default::default() };
        s.add(vec![Note { text: "Zeile 1\nZeile \"2\"\t".into(), num: 7, ..n("a", "lbc", 9, "x") }, Note { read: true, ..n("b", "video", 10, "y") }]);
        let boost = Some([("c".to_string(), (5, 2))].into());
        s.purses.insert("w".into(), Purse { height: -3, tx: vec!["t".into()], boost });
        s.purses.insert("neu".into(), Purse::default());
        let r = parse(&to_text(&s));
        assert_eq!((r.items, r.n, r.seen, r.born, r.purses), (s.items, s.n, s.seen, s.born, s.purses));
        assert!(parse("kaputt").items.is_empty());
    }

    #[test]
    fn viele_videos_verdraengen_keine_kommentare() {
        let mut s = Stand { born: 1, ..Default::default() };
        s.add(vec![n("c:1", "comment", 10, "")]);
        s.add((0..150).map(|i| n(&format!("vc:{i}"), "video", 100 + i, "")).collect());
        assert_eq!(s.items.len(), KEEP + 1);
        assert!(s.items.iter().any(|x| x.id == "c:1") && s.items.iter().any(|x| x.id == "vc:149") && !s.items.iter().any(|x| x.id == "vc:49"));
        // Hinausgefallenes kommt nicht wieder
        assert_eq!(s.add(vec![n("vc:3", "video", 103, "")]), 0);
        assert_eq!(s.add(vec![n("vc:neu", "video", 300, "")]), 1);
        assert_eq!(s.items.len(), KEEP + 1);
    }

    #[test]
    fn fertige_swaps() {
        let mut x = json!({"uuid": "u", "is_finished": true, "error_events": ["StartFailed", "TakerPaymentRefunded"],
            "my_info": {"my_amount": "250", "my_coin": "LBC", "other_amount": "1840.5", "other_coin": "DOGE", "started_at": 1000},
            "events": [{"timestamp": 1000500, "event": {"type": "Started"}}, {"timestamp": 2000900, "event": {"type": "Finished"}}]});
        let a = swap(&x).unwrap();
        assert_eq!((a.id.as_str(), a.t, a.text.as_str(), a.about.as_str(), a.num), ("kd:u", 2000, "250 LBC", "1840.5 DOGE", 0));
        x["events"][1]["event"]["type"] = json!("TakerPaymentRefunded");
        assert_eq!(swap(&x).unwrap().num, 1);
        // Ein laufender zählt nur, wenn ihn jemand anders mit der eigenen Order begonnen hat
        x["is_finished"] = json!(false);
        assert!(swap(&x).is_none());
        x["type"] = json!("Maker");
        let r = swap(&x).unwrap();
        assert_eq!((r.id.as_str(), r.t, r.num), ("kr:u", 1000, 2));
    }

    #[test]
    fn unterstuetzung_von_anderen() {
        let v = |sum: u64| vec![("a".to_string(), "Titel".to_string(), sum), ("b".to_string(), "Ohne".to_string(), 0)];
        let own = |x: u64| HashMap::from([("a".to_string(), x)]);
        // Beim ersten Mal nur merken
        let (l, a) = grown(&v(10), &own(4), None, 1);
        assert!(l.is_empty() && a.len() == 1 && a["a"] == (10, 4));
        // Drei von anderen, zwei aus der eigenen Wallet
        let (l, b) = grown(&v(15), &own(6), Some(&a), 1);
        assert_eq!((l.len(), l[0].num, l[0].about.as_str(), b["a"]), (1, 3, "Titel", (15, 6)));
        // Nur eigene, oder jemand zieht zurück: keine Meldung
        assert!(grown(&v(16), &own(7), Some(&b), 1).0.is_empty() && grown(&v(8), &own(7), Some(&b), 1).0.is_empty());
        // Das erste Mal überhaupt bei einem Video
        assert_eq!(grown(&v(5), &HashMap::new(), Some(&BTreeMap::new()), 1).0[0].num, 5);
    }

    #[test]
    fn bereiche() {
        for k in ["comment", "lbc", "reply", "mention", "like", "repost", "quote", "video", "live", "swap", "alarm"] {
            assert!(KINDS.contains(&group(k)), "{k}");
        }
        assert_eq!(group("update"), "update");
    }
}
