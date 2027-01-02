//! Rechte für KI-Agenten über `read` und `write` hinaus.
//!
//! - `prep` (**Vorbereiten**): liest wie `read` und legt Entwürfe an: README, Quellcode, Programme, Dateien. Ohne Wallet, ohne Passwort. Es
//!   kann nichts veröffentlichen und nichts löschen. Solange eine Veröffentlichung läuft, nimmt die Liste von ihm nichts an, denn der
//!   Lauf arbeitet mit dem Passwort des Menschen ab, was darin steht.
//! - `op` (**Betreiber**): arbeitet mit dem Wallet des Menschen. Das Passwort gibt der Mensch einmal in der Oberfläche ein,
//!   es liegt nur im Arbeitsspeicher und wird erst hier in die Anfrage eingesetzt: der Agent sieht es nie. Ohne Grenze,
//!   außer der Mensch setzt ein Tagesbudget (`agent_budget`, LBC, UTC-Tag, 0 = keins). Mit Budget sind Kaufen und Auszahlen im
//!   Handelskonto gesperrt, weil deren Wert in LBC hier nicht sicher bekannt ist. Löschen, Wörter und Passwörter nie.
//! - `auto` (**Autonom**): legt eigenes Wallet und eigenes Handelskonto an, bekommt die Wörter und wählt das Passwort. Gilt nur
//!   für Konten, die ein Agent selbst angelegt hat (Merkdatei `agent_own.tsv`); ein Wallet des Menschen bleibt gesperrt.
//!
//! Beide erreichen nie: Schlüsselverwaltung der Agenten, ihre Grenzen, Gast-Links, Laufwerke, Wallet entfernen.

use crate::hub::{jstr, Json};
use std::cell::RefCell;
use std::sync::Mutex;

const MONEY: &str = "agent_money.tsv";
const OWN: &str = "agent_own.tsv";
const DEWIES: u64 = 100_000_000;
/// Einstellungen, die kein Agent ändern darf: sein Zugang, sein Budget und wohin der Node sich für Zahlungen wendet.
const LOCKED: &[&str] = &["agent_on", "agent_budget", "hubs"];

/// Passwörter für den Betreiber: (Wallet, Handelskonto). Nie auf der Platte.
static ARMED: Mutex<Option<(String, String)>> = Mutex::new(None);
/// Schützt Prüfen und Buchen des Budgets gegen gleichzeitige Anfragen.
static BOOK: Mutex<()> = Mutex::new(());

thread_local! {
    /// Laufende Zahlung dieser Anfrage: (Schlüssel, Weg, Betrag). `respond` meldet das Ergebnis.
    static RUNNING: RefCell<Option<(String, String, u64)>> = const { RefCell::new(None) };
}

pub fn is_power(scope: &str) -> bool {
    scope == "op" || scope == "auto"
}

pub fn known(scope: &str) -> bool {
    matches!(scope, "read" | "write" | "prep") || is_power(scope)
}

fn prep_get(b: &str) -> bool {
    matches!(
        b,
        "/api/release" | "/api/release/github" | "/api/release/source" | "/api/readme" | "/api/readme/github" | "/api/readme/img" | "/api/git/job" | "/api/git/info" | "/api/upload"
    )
}

fn prep_post(b: &str) -> bool {
    matches!(b, "/api/readme/save" | "/api/readme/img" | "/api/readme/stage" | "/api/git/fetch" | "/api/release/add" | "/api/upload/put")
}

/// Lesewege beider Geldrechte (zusätzlich zu denen von `read`).
fn get_ok(b: &str) -> bool {
    matches!(
        b,
        "/api/wallet/state" | "/api/wallet/sent" | "/api/wallet/view" | "/api/wallet/history" | "/api/wallet/address" | "/api/supports" | "/api/claims" | "/api/claims/mine"
            | "/api/profile" | "/api/channel/list" | "/api/publish/list" | "/api/buys" | "/api/upload" | "/api/settings" | "/api/streams" | "/api/subs" | "/api/bridge"
            | "/api/bridge/seeders" | "/api/capabilities" | "/api/storage/map" | "/api/resources" | "/api/traffic" | "/api/perf" | "/api/views" | "/api/limits" | "/api/feerate"
            | "/api/reflect" | "/api/reflectors" | "/api/market/list" | "/api/kdf/status" | "/api/kdf/scan" | "/api/kdf/partners" | "/api/kdf/trade" | "/api/kdf/trade/maxvol"
            | "/api/kdf/trade/list" | "/api/kdf/overview" | "/api/kdf/balances" | "/api/kdf/candles" | "/api/kdf/chart" | "/api/kdf/trend" | "/api/kdf/swaps_active"
            | "/api/kdf/minvol" | "/api/kdf/orderbook"
    )
}

/// Wege, die das Wallet benutzen (Vorschau und Senden).
fn wallet_post(b: &str) -> bool {
    matches!(
        b,
        "/api/wallet/preview" | "/api/wallet/send" | "/api/wallet/unlock" | "/api/wallet/channels/find" | "/api/tip/preview" | "/api/tip/send" | "/api/unsupport/preview" | "/api/unsupport/send"
            | "/api/update/preview" | "/api/update/send" | "/api/channel/preview" | "/api/channel/create" | "/api/channel/edit/preview" | "/api/channel/edit/send"
            | "/api/publish/preview" | "/api/publish/create" | "/api/buy/preview" | "/api/buy/send" | "/api/repost/preview" | "/api/repost/send" | "/api/playlist/preview"
            | "/api/playlist/create" | "/api/comments/create" | "/api/comments/react" | "/api/comments/remove" | "/api/feed/post"
    )
}

/// Wege, die das Handelskonto benutzen.
fn kdf_post(b: &str) -> bool {
    matches!(
        b,
        "/api/kdf/start" | "/api/kdf/stop" | "/api/market/announce" | "/api/kdf/trade/unlock" | "/api/kdf/trade/order" | "/api/kdf/trade/cancel" | "/api/kdf/trade/recover" | "/api/kdf/trade/partner_add"
            | "/api/kdf/trade/withdraw_prepare" | "/api/kdf/trade/withdraw_send"
    )
}

/// Betrieb des Nodes ohne Geld.
fn node_post(b: &str) -> bool {
    matches!(b, "/api/settings" | "/api/offer" | "/api/bridge/rescan" | "/api/capabilities/check" | "/api/kdf/install" | "/api/upload/prepare" | "/api/restart")
        || ["/api/get/", "/api/pause/", "/api/subs/", "/api/reflect/"].iter().any(|p| b.starts_with(p))
}

/// Nur Autonom: eigene Konten und eigene Inhalte.
fn auto_post(b: &str) -> bool {
    matches!(
        b,
        "/api/wallet/create" | "/api/wallet/restore" | "/api/kdf/account/create" | "/api/kdf/account/restore" | "/api/kdf/account/words" | "/api/abandon/preview" | "/api/abandon/send"
    ) || b.starts_with("/api/streams/del/")
}

pub fn route_ok(scope: &str, method: &str, base: &str) -> bool {
    match method {
        "GET" => is_power(scope) && get_ok(base) || scope == "prep" && prep_get(base),
        "POST" => scope == "prep" && prep_post(base) || (is_power(scope) && (wallet_post(base) || kdf_post(base) || node_post(base))) || (scope == "auto" && auto_post(base)),
        _ => false,
    }
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ------------------------------------------------------------------ Budget

/// Tagesbudget in Dewies; `None` = keine Grenze.
fn budget() -> Option<u64> {
    crate::settings::get_u64("agent_budget").filter(|n| *n > 0).map(|n| n.saturating_mul(DEWIES))
}

/// Heute (UTC) von Betreiber-Schlüsseln ausgegeben. Zeile: Zeit, Schlüssel, Weg, Dewies, Stand (ok, zurück, offen).
fn spent_in(text: &str, day: u64) -> u64 {
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f.len() >= 5 && f[0].parse::<u64>().ok()? / 86_400 == day).then(|| f[3].parse::<i64>().unwrap_or(0))
        })
        .sum::<i64>()
        .max(0) as u64
}

fn note(id: &str, path: &str, amount: i64, state: &str) -> Result<(), String> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(MONEY).map_err(|e| format!("Zahlungsprotokoll nicht schreibbar: {e}"))?;
    writeln!(f, "{}\t{id}\t{path}\t{amount}\t{state}", now()).map_err(|e| e.to_string())
}

/// Was diese Anfrage höchstens aus dem Wallet nimmt. Das Wallet lehnt ab, wenn die erwarteten Beträge nicht stimmen.
fn cost(base: &str, j: &Json) -> u64 {
    let n = |k: &str| j.get(k).and_then(|x| x.as_f64()).filter(|v| *v >= 0.0 && *v < 9e15).map(|v| v as u64).unwrap_or(0);
    match base {
        // Hier kommt der Betrag zurück ins Wallet, hinaus geht nur die Gebühr
        "/api/unsupport/send" | "/api/update/send" | "/api/channel/edit/send" | "/api/abandon/send" => n("expect_fee"),
        "/api/kdf/trade/order" => {
            let v: f64 = j.get("volume").and_then(|x| x.as_str()).and_then(|v| v.trim().parse().ok()).unwrap_or(0.0);
            if v.is_finite() && v > 0.0 { (v * DEWIES as f64).ceil() as u64 } else { 0 }
        }
        b if b.ends_with("/send") || b.ends_with("/create") => n("expect_amount").saturating_add(n("expect_bid")).saturating_add(n("expect_fee")),
        _ => 0,
    }
}

/// Meldet `respond` für die laufende Anfrage. Zurückgebucht wird nur, wenn sicher nichts hinausging.
pub fn finished(body: &str) {
    let Some((id, path, amount)) = RUNNING.with(|r| r.borrow_mut().take()) else { return };
    if !body.starts_with("{\"ok\":false") {
        let _ = note(&id, &path, 0, "ok");
        return;
    }
    let sure = ["Vorschau", "Grenze", "Passwort", "Guthaben", "ungültig", "Bestätigung", "gesperrt", "Gesperrt", "nicht erlaubt"].iter().any(|w| body.contains(w));
    let _ = if sure { note(&id, &path, -(amount as i64), "zurück") } else { note(&id, &path, 0, "offen") };
}

// ------------------------------------------------------------------ Betreiber: Passwort im Arbeitsspeicher

pub fn arm(pw: &str, kdf: &str) -> Result<(), String> {
    crate::vault::wipe_string(crate::wallet_run::check_password(pw)?);
    if !kdf.is_empty() {
        crate::vault::wipe_string(crate::kdf::account_words(kdf)?);
    }
    disarm();
    *ARMED.lock().unwrap_or_else(|e| e.into_inner()) = Some((pw.to_string(), kdf.to_string()));
    Ok(())
}

pub fn disarm() {
    if let Some((a, b)) = ARMED.lock().unwrap_or_else(|e| e.into_inner()).take() {
        crate::vault::wipe_string(a);
        crate::vault::wipe_string(b);
    }
}

/// Felder vorn einsetzen: der JSON-Leser nimmt das erste Vorkommen, eigene Angaben des Agenten zählen damit nicht.
fn with_fields(body: &str, add: &[(&str, &str)]) -> Result<String, String> {
    let t = body.trim();
    let rest = if t.is_empty() { "}" } else { t.strip_prefix('{').ok_or("JSON-Objekt erwartet")? }.trim_start();
    let f: Vec<String> = add.iter().map(|(k, v)| format!("{}:{}", jstr(k), jstr(v))).collect();
    Ok(format!("{{{}{}{rest}", f.join(","), if rest.starts_with('}') { "" } else { "," }))
}

// ------------------------------------------------------------------ Autonom: nur selbst angelegte Konten

fn sha(t: &str) -> String {
    crate::claim::to_hex(&crate::claim::sha256(t.as_bytes()))
}

fn mark(kind: &str) -> Option<String> {
    match kind {
        "wallet" => crate::wallet_run::xpub_of_wallet().ok().map(|x| sha(&x)),
        _ => crate::kdf::account_mark(),
    }
}

/// Gehört das vorhandene Konto einem Agenten? `None`: es gibt keins.
fn owned(kind: &str) -> Option<bool> {
    let m = mark(kind)?;
    Some(std::fs::read_to_string(OWN).unwrap_or_default().lines().any(|l| l == format!("{kind}\t{m}")))
}

fn own(kind: &str) -> Result<(), String> {
    use std::io::Write;
    let m = mark(kind).ok_or("Konto nicht gefunden")?;
    std::fs::OpenOptions::new().create(true).append(true).open(OWN).and_then(|mut f| writeln!(f, "{kind}\t{m}")).map_err(|e| e.to_string())
}

/// Konten anlegen oder wiederherstellen (nur Autonom). `None`: anderer Weg.
fn accounts(base: &str, j: &Json) -> Option<Result<String, String>> {
    let g = |k: &str| j.get(k).and_then(|x| x.as_str().map(|v| v.to_string())).unwrap_or_default();
    let pw = if g("pw").is_empty() { g("password") } else { g("pw") };
    let ok = |w: Option<String>| match w {
        Some(w) => format!("{{\"ok\":true,\"words\":{}}}", jstr(&w)),
        None => "{\"ok\":true}".to_string(),
    };
    Some(match base {
        "/api/wallet/create" => crate::wallet_run::create(&pw, false).and_then(|w| own("wallet").map(|_| ok(Some(w)))),
        "/api/wallet/restore" => crate::wallet_run::restore(&pw, &g("words"), "", false).and_then(|_| own("wallet").map(|_| ok(None))),
        "/api/kdf/account/create" => crate::kdf::account_create(&pw).and_then(|w| own("kdf").map(|_| ok(Some(w)))),
        "/api/kdf/account/restore" => crate::kdf::account_restore(&g("words"), &pw).and_then(|_| own("kdf").map(|_| ok(None))),
        _ => return None,
    })
}

// ------------------------------------------------------------------ Eingang

pub enum Gate {
    /// Weiter mit diesem Körper.
    Go(String),
    /// Schon beantwortet (JSON).
    Done(String),
}

/// Prüft eine erlaubte POST-Anfrage der Bereiche `op` und `auto`, setzt Passwörter ein und bucht das Budget.
pub fn gate(id: &str, scope: &str, base: &str, body: &str) -> Result<Gate, String> {
    RUNNING.with(|r| r.borrow_mut().take());
    let j = if body.trim().is_empty() { Json::Obj(Vec::new()) } else { crate::hub::parse_json(body).map_err(|_| "JSON nicht lesbar".to_string())? };
    if base == "/api/settings" {
        if let Some(k) = LOCKED.iter().find(|k| j.get(k).is_some()) {
            return Err(format!("Die Einstellung {k} kann nur der Mensch ändern"));
        }
    }
    let (w, k) = (wallet_post(base) || base.starts_with("/api/abandon/"), kdf_post(base) || base.starts_with("/api/kdf/account/") || base.starts_with("/api/kdf/trade/"));
    if scope == "auto" {
        if let Some(r) = accounts(base, &j) {
            return r.map(Gate::Done);
        }
        for (uses, kind, what) in [(w, "wallet", "Wallet"), (k, "kdf", "Handelskonto")] {
            if uses && owned(kind) == Some(false) {
                return Err(format!("Dieses {what} hat ein Mensch angelegt. Autonom arbeitet nur mit selbst angelegten Konten."));
            }
        }
        return Ok(Gate::Go(body.to_string()));
    }
    // Löschen darf der Betreiber nicht, und eine ausgetauschte Datei ist für die alte dasselbe
    if base.starts_with("/api/update/") && j.get("sd_hash").is_some() {
        return Err("Die Datei eines Eintrags tauscht nur der Mensch aus".into());
    }
    let limit = budget();
    let buy = base == "/api/kdf/trade/order" && !matches!(j.get("side").and_then(|x| x.as_str()), Some("sell") | Some("maker"));
    if limit.is_some() && (buy || base.starts_with("/api/kdf/trade/withdraw_")) {
        // Dabei gehen auch andere Coins hinaus. Ihr Wert in LBC ist hier nicht sicher bekannt, das Budget könnte also nicht greifen.
        return Err("Mit einem Tagesbudget sind Kaufen und Auszahlen im Handelskonto gesperrt. Der Mensch kann das Budget auf 0 (keine Grenze) stellen.".into());
    }
    let mut body = body.to_string();
    if w || k {
        let g = ARMED.lock().unwrap_or_else(|e| e.into_inner());
        let Some((pw, kpw)) = g.as_ref() else {
            return Err("Der Betreiber-Modus ist nicht freigeschaltet. Ein Mensch muss in den Einstellungen unter KI das Passwort eingeben.".into());
        };
        if w {
            body = with_fields(&body, &[("pw", pw)])?;
        } else if base == "/api/kdf/start" && !kpw.is_empty() {
            body = with_fields(&body, &[("password", kpw)])?;
        }
    }
    let c = cost(base, &j);
    if c > 0 {
        let _one = BOOK.lock().unwrap_or_else(|e| e.into_inner());
        let spent = spent_in(&std::fs::read_to_string(MONEY).unwrap_or_default(), now() / 86_400);
        if let Some(b) = limit.filter(|b| spent.saturating_add(c) > *b) {
            return Err(format!("Tagesbudget erreicht: {:.4} von {:.4} LBC ausgegeben, angefragt {:.4} LBC", spent as f64 / 1e8, b as f64 / 1e8, c as f64 / 1e8));
        }
        note(id, base, c as i64, "gebucht")?; // ohne Protokoll keine Zahlung
        RUNNING.with(|r| *r.borrow_mut() = Some((id.to_string(), base.to_string(), c)));
    }
    Ok(Gate::Go(body))
}

/// Für die Oberfläche: Budget, freigeschaltet, letzte Zahlungen.
pub fn json() -> String {
    let t = std::fs::read_to_string(MONEY).unwrap_or_default();
    let last: Vec<String> = t
        .lines()
        .rev()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f.len() >= 5 && f[3] != "0").then(|| format!("{{\"ts\":{},\"id\":{},\"path\":{},\"amount\":{}}}", f[0].parse::<u64>().unwrap_or(0), jstr(f[1]), jstr(f[2]), f[3].parse::<i64>().unwrap_or(0)))
        })
        .take(8)
        .collect();
    let (armed, kdf) = ARMED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|a| (true, !a.1.is_empty())).unwrap_or((false, false));
    format!(
        "{{\"armed\":{},\"kdf\":{},\"budget\":{},\"spent\":{},\"wallet\":{},\"kdf_account\":{},\"last\":[{}]}}",
        armed,
        kdf,
        budget().unwrap_or(0) / DEWIES,
        spent_in(&t, now() / 86_400),
        jstr(match owned("wallet") { None => "none", Some(true) => "agent", _ => "human" }),
        jstr(match owned("kdf") { None => "none", Some(true) => "agent", _ => "human" }),
        last.join(",")
    )
}

/// Zusätzliche Beschreibung für `/api/agent/help`.
pub fn help(scope: &str) -> Vec<(&'static str, &'static str, &'static str)> {
    if scope == "prep" {
        return vec![
            ("GET", "/api/release", "What is prepared and waiting for the human (state, title, size)"),
            ("GET", "/api/readme?project=<name>", "README draft: text, sha384 (use as base), sha256"),
            ("POST", "/api/readme/save?project=<name>&base=<sha384 of the draft you read>", "Body: the README as plain text. Earlier drafts are kept"),
            ("POST", "/api/readme/img?project=<name>", "Body: one picture. Returns the name to use in the README"),
            ("POST", "/api/readme/stage?project=<name>&sha=<sha256 of the draft>", "Turns the draft into a file that can be prepared"),
            ("GET", "/api/release/github?repo=<owner/name>", "Releases of a GitHub project with their files"),
            ("POST", "/api/git/fetch?repo=<owner/name>", "Fetch the source code, then poll GET /api/git/job, then GET /api/git/info?file=<name>"),
            ("POST", "/api/upload/put?name=<file>", "Body: the file. Returns the name on the node"),
            ("POST", "/api/release/add", "{items:[{id:'rel-...',title,desc,tags,lic,file,ext,url,size,sha}]} puts entries into the list. Publishes nothing"),
        ];
    }
    if !is_power(scope) {
        return Vec::new();
    }
    let mut v = vec![
        ("GET", "/api/wallet/state", "Wallet present/unlocked, xpub"),
        ("GET", "/api/wallet/view?xpub=<xpub>", "Balance and receiving address"),
        ("POST", "/api/wallet/preview", "{to,amount} -> amount and fee in dewies (1 LBC = 100000000). Always call before send"),
        ("POST", "/api/wallet/send", "{to,amount,expect_amount,expect_fee} with the exact numbers from the preview"),
        ("POST", "/api/tip/preview | /api/tip/send", "{name,claim_id,amount,mode:tip|support[,expect_amount,expect_fee]}"),
        ("POST", "/api/channel/preview | /api/channel/create", "{name,bid,title[,expect_bid,expect_fee]}"),
        ("POST", "/api/publish/preview | /api/publish/create", "{sd_hash,channel,name,title,desc,tags,bid,fee_cur,fee_amt[,expect_bid,expect_fee]}"),
        ("POST", "/api/buy/preview | /api/buy/send", "{name,claim_id[,expect_amount,expect_fee]}"),
        ("GET", "/api/settings", "All settings; POST {key:value} changes them (limits are locked)"),
        ("POST", "/api/get/<sd_hash>", "Download and seed a stream. Also continues a paused download"),
        ("POST", "/api/pause/<sd_hash>", "Pause a running download, what is there stays. 'all' instead of the hash pauses every running one"),
        ("GET", "/api/streams", "Local streams"),
        ("GET", "/api/kdf/status", "Trading engine; POST /api/kdf/start switches it on"),
        ("GET", "/api/kdf/orderbook?base=LBC&rel=<coin>", "Order book"),
        ("GET", "/api/kdf/balances", "Trading account: balances and deposit addresses"),
        ("POST", "/api/kdf/trade/order", "Header X-Trade: 1. {side:buy|sell|maker|maker_buy,rel,price,volume,confirm:true}; volume in LBC, strings"),
        ("POST", "/api/kdf/trade/cancel", "Header X-Trade: 1. {uuid}"),
        ("GET", "/api/kdf/trade/list?kind=orders|swaps", "Own orders and swaps"),
        ("POST", "/api/kdf/trade/withdraw_prepare", "Header X-Trade: 1. {coin,to,amount}, then withdraw_send {token,confirm:true}"),
    ];
    if scope == "auto" {
        v.extend([
            ("POST", "/api/wallet/create", "{pw} creates YOUR wallet and returns the 12 words ONCE. Store words and password safely, nobody can recover them"),
            ("POST", "/api/wallet/restore", "{pw,words} restores your wallet on an empty node"),
            ("POST", "/api/wallet/unlock", "{pw} after every node restart. All payments need \"pw\""),
            ("POST", "/api/kdf/account/create", "{password} (12+ characters) creates YOUR trading account and returns its words"),
            ("POST", "/api/kdf/start", "{password} starts trading with your account"),
            ("POST", "/api/abandon/preview | /api/abandon/send", "{txid,vout[,expect_amount,expect_fee]} removes your own claim, the bid comes back"),
        ]);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vorbereiten_ohne_geld_und_ohne_veroeffentlichen() {
        for p in ["/api/readme/save", "/api/readme/img", "/api/readme/stage", "/api/git/fetch", "/api/release/add", "/api/upload/put"] {
            assert!(route_ok("prep", "POST", p), "{p}");
            assert!(!route_ok("read", "POST", p) && !route_ok("write", "POST", p), "{p}");
        }
        for p in [
            "/api/yt/start", "/api/yt/stop", "/api/yt/cost", "/api/yt/drop", "/api/yt/retry", "/api/yt/add", "/api/yt/chunk", "/api/publish/create", "/api/publish/preview", "/api/update/send", "/api/wallet/send",
            "/api/wallet/unlock", "/api/wallet/preview", "/api/tip/send", "/api/settings", "/api/restart", "/api/readme/del", "/api/upload/del", "/api/upload/discard", "/api/upload/prepare", "/api/streams/del/x", "/api/agent/new",
            "/api/agent/arm", "/api/feed/post", "/api/git/name", "/api/pins/add", "/api/pins/del", "/api/kdf/trade/order", "/api/channel/create", "/api/abandon/send",
        ] {
            assert!(!route_ok("prep", "POST", p), "{p}");
        }
        for p in ["/api/wallet/state", "/api/wallet/view", "/api/settings", "/api/agent", "/api/claims/mine", "/api/kdf/balances", "/api/pins"] {
            assert!(!route_ok("prep", "GET", p), "{p}");
        }
        assert!(route_ok("prep", "GET", "/api/release") && known("prep") && !is_power("prep"));
    }

    #[test]
    fn wege_der_beiden_bereiche() {
        for p in ["/api/wallet/send", "/api/tip/send", "/api/publish/create", "/api/kdf/trade/order", "/api/kdf/trade/withdraw_send", "/api/settings", "/api/get/abc"] {
            assert!(route_ok("op", "POST", p) && route_ok("auto", "POST", p), "{p}");
            assert!(!route_ok("write", "POST", p) && !route_ok("read", "POST", p), "{p}");
        }
        for p in ["/api/wallet/create", "/api/kdf/account/words", "/api/abandon/send", "/api/streams/del/abc"] {
            assert!(route_ok("auto", "POST", p) && !route_ok("op", "POST", p), "{p}");
        }
        for p in ["/api/agent/new", "/api/agent/del", "/api/agent/arm", "/api/agent/disarm", "/api/wallet/password", "/api/wallet/reset", "/api/wallet/remove", "/api/wallet/reveal", "/api/wallet/channels/import", "/api/kdf/account/discard", "/api/guest/create", "/api/blobs/clear", "/api/volumes/use", "/api/yt/start", "/api/firewall"] {
            assert!(!route_ok("auto", "POST", p) && !route_ok("op", "POST", p), "{p}");
        }
        assert!(!route_ok("auto", "GET", "/api/agent") && !route_ok("op", "GET", "/api/agent"));
    }

    #[test]
    fn kosten_und_budget() {
        let j = |t: &str| crate::hub::parse_json(t).unwrap();
        assert_eq!(cost("/api/wallet/send", &j(r#"{"expect_amount":100,"expect_fee":7}"#)), 107);
        assert_eq!(cost("/api/publish/create", &j(r#"{"expect_bid":50,"expect_fee":7}"#)), 57);
        assert_eq!(cost("/api/unsupport/send", &j(r#"{"expect_amount":100,"expect_fee":7}"#)), 7);
        assert_eq!(cost("/api/kdf/trade/order", &j(r#"{"volume":"1.5"}"#)), 150_000_000);
        assert_eq!(cost("/api/wallet/preview", &j(r#"{"expect_amount":100}"#)), 0);
        let t = "86400\ta\t/x\t100\tgebucht\n86401\ta\t/x\t-100\tzurück\n86402\ta\t/x\t30\tgebucht\n5\ta\t/x\t999\tgebucht\n";
        assert_eq!(spent_in(t, 1), 30);
    }

    #[test]
    fn eingesetztes_passwort_zaehlt() {
        let b = with_fields(r#"{"pw":"falsch","to":"x"}"#, &[("pw", "ge\"heim")]).unwrap();
        let j = crate::hub::parse_json(&b).unwrap();
        assert_eq!(j.get("pw").and_then(|x| x.as_str()), Some("ge\"heim"));
        assert_eq!(j.get("to").and_then(|x| x.as_str()), Some("x"));
        assert!(crate::hub::parse_json(&with_fields("", &[("pw", "a")]).unwrap()).is_ok());
        assert!(crate::hub::parse_json(&with_fields("{ }", &[("pw", "a")]).unwrap()).is_ok());
        assert!(with_fields("[1]", &[("pw", "a")]).is_err());
    }
}
