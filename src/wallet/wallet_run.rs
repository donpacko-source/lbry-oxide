//! Wallet im laufenden Node: neues Konto anlegen, Wörter verschlüsselt ablegen, entsperren/sperren.
//! Die Wörter liegen nie im Klartext auf der Platte. Im Speicher sind sie nur im entsperrten
//! Zustand (Standard: 10 Minuten, dann automatisch gesperrt). Der öffentliche Schlüssel (xpub)
//! steht im Tresor und erlaubt die Ansicht von Guthaben ohne Passwort.
//! Senden: jede Zahlung verlangt das Passwort (auch im entsperrten Zustand), wird vorher als Vorschau
//! gezeigt und beim Senden noch einmal nachgerechnet; weicht Betrag oder Gebühr ab, wird abgebrochen.

use crate::lbrykeys::Account;
use crate::stats::json_str;
use crate::vault::{self, Sealed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const MIN_PW: usize = 12;

struct S {
    sealed: Option<Sealed>,
    unlocked: Option<(String, Instant)>,
    fails: u32,
    blocked_until: Option<Instant>,
    busy: bool,
    sending: bool,
}

static ST: OnceLock<Mutex<S>> = OnceLock::new();

pub(crate) fn file() -> String {
    std::env::var("LBRY_WALLET_FILE").unwrap_or_else(|_| "wallet_vault.txt".to_string())
}

fn lock_minutes() -> u64 {
    crate::settings::get_u64("lock_min").or_else(|| std::env::var("LBRY_WALLET_LOCK_MIN").ok().and_then(|v| v.parse().ok())).unwrap_or(0).min(240)
}

fn st() -> std::sync::MutexGuard<'static, S> {
    let m = ST.get_or_init(|| {
        let sealed = std::fs::read_to_string(file()).ok().and_then(|t| Sealed::from_text(&t).ok());
        Mutex::new(S { sealed, unlocked: None, fails: 0, blocked_until: None, busy: false, sending: false })
    });
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn expire(s: &mut S) {
    if let Some((_, until)) = &s.unlocked {
        if Instant::now() >= *until {
            if let Some((p, _)) = s.unlocked.take() {
                vault::wipe_string(p);
            }
        }
    }
}

fn write_private(path: &str, text: &str) -> Result<(), String> {
    use std::io::Write;
    let tmp = format!("{path}.tmp");
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    let mut f = o.open(&tmp).map_err(|e| format!("Datei anlegen: {e}"))?;
    f.write_all(text.as_bytes()).map_err(|e| format!("schreiben: {e}"))?;
    f.sync_all().map_err(|e| format!("schreiben: {e}"))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("umbenennen: {e}"))
}

/// Basisadresse des Block-Explorers für Links (LBRY_EXPLORER überschreibt). Nur http(s), ohne Anführungszeichen.
fn explorer() -> String {
    let v = std::env::var("LBRY_EXPLORER").unwrap_or_else(|_| "https://explorer.lbry.com".to_string());
    let v = v.trim().trim_end_matches('/').to_string();
    if (v.starts_with("https://") || v.starts_with("http://")) && !v.contains(['"', '<', '>', ' ', '\\']) { v } else { "https://explorer.lbry.com".to_string() }
}

pub fn state_json() -> String {
    let mut s = st();
    expire(&mut s);
    let wait = s.blocked_until.map(|t| t.saturating_duration_since(Instant::now()).as_secs() + 1).filter(|_| s.blocked_until.map(|t| t > Instant::now()).unwrap_or(false)).unwrap_or(0);
    let left = s.unlocked.as_ref().map(|(_, u)| u.saturating_duration_since(Instant::now()).as_secs()).unwrap_or(0);
    format!(
        "{{\"ok\":true,\"exists\":{},\"unlocked\":{},\"expires\":{},\"wait\":{},\"xpub\":{},\"explorer\":{}}}",
        s.sealed.is_some(),
        s.unlocked.is_some(),
        left,
        wait,
        json_str(s.sealed.as_ref().map(|x| x.xpub.as_str()).unwrap_or("")),
        json_str(&explorer())
    )
}

/// Legt ein neues Konto an und gibt die Wörter EINMAL zurück. Danach ist das Wallet gesperrt.
pub fn create(pw: &str) -> Result<String, String> {
    create_with_rounds(pw, vault::DEFAULT_ROUNDS)
}

fn create_with_rounds(pw: &str, rounds: u32) -> Result<String, String> {
    if pw.chars().count() < MIN_PW {
        return Err(format!("Das Passwort braucht mindestens {MIN_PW} Zeichen"));
    }
    if st().sealed.is_some() {
        return Err("Es gibt schon ein Wallet. Aus Sicherheitsgründen wird es nicht überschrieben.".into());
    }
    let phrase = vault::generate_mnemonic()?;
    let acct = Account::from_phrase(&phrase)?;
    let sealed = vault::seal(pw, &phrase, &acct.xpub(), rounds)?;
    write_private(&file(), &sealed.to_text())?;
    let mut s = st();
    s.sealed = Some(sealed);
    Ok(phrase)
}

/// Alte Wallet-Daten einlesen: Seed-Phrase (Wörter) oder Wallet-Datei der LBRY-Desktop-App (JSON).
/// `old_pw` ist das Passwort der alten Datei (nur nötig, wenn sie verschlüsselt ist).
fn read_input(src: &str, old_pw: &str) -> Result<crate::chankeys::OldWallet, String> {
    let t = src.trim();
    if t.is_empty() {
        return Err("Bitte die 12 Wörter oder den Inhalt der Wallet-Datei einfügen".into());
    }
    if t.starts_with('{') {
        let o = crate::chankeys::read_file(t, old_pw)?;
        if o.phrase.is_empty() {
            return Err("In der Datei steht keine Seed-Phrase. Trage die 12 Wörter von Hand ein.".into());
        }
        return Ok(o);
    }
    let p = crate::lbrykeys::normalize_phrase(t)?;
    let n = p.split(' ').count();
    if n < 12 {
        return Err(format!("Das sind nur {n} Wörter, es müssen mindestens 12 sein"));
    }
    Ok(crate::chankeys::OldWallet { phrase: p, seeds: 1, ..Default::default() })
}

/// Bestehendes (altes) Wallet in diesen Node übernehmen. Überschreibt nie ein vorhandenes Wallet.
/// Gibt Hinweise für die Anzeige zurück. Kanäle trägt danach `recover_channels` ein.
pub fn restore(pw: &str, src: &str, old_pw: &str) -> Result<Vec<String>, String> {
    restore_with_rounds(pw, src, old_pw, vault::DEFAULT_ROUNDS)
}

fn restore_with_rounds(pw: &str, src: &str, old_pw: &str, rounds: u32) -> Result<Vec<String>, String> {
    if pw.chars().count() < MIN_PW {
        return Err(format!("Das Passwort braucht mindestens {MIN_PW} Zeichen"));
    }
    if st().sealed.is_some() {
        return Err("Es gibt schon ein Wallet. Aus Sicherheitsgründen wird es nicht überschrieben.".into());
    }
    let old = read_input(src, old_pw)?;
    let acct = Account::from_phrase(&old.phrase)?;
    let sealed = vault::seal(pw, &old.phrase, &acct.xpub(), rounds)?;
    write_private(&file(), &sealed.to_text())?;
    st().sealed = Some(sealed);
    let mut notes = Vec::new();
    if old.seeds > 1 {
        notes.push(format!("Die Datei enthält {} Konten. Übernommen wurde nur das erste, das Guthaben der anderen fehlt hier.", old.seeds));
    }
    if old.single_address {
        notes.push("Dieses alte Konto benutzt nur eine einzige Adresse. Der Node kann sie noch nicht anzeigen, das Guthaben kann deshalb fehlen.".to_string());
    }
    // Das Wallet steht schon. Ein Fehler hier darf es nicht ungültig machen, muss aber sichtbar sein.
    if let Err(e) = store_keys(&acct, &old.keys) {
        notes.push(format!("Alte Kanal-Schlüssel nicht gespeichert: {e}"));
    }
    if old.bad_keys > 0 {
        notes.push(format!("{} Kanal-Schlüssel in der Datei waren nicht lesbar", old.bad_keys));
    }
    vault::wipe_string(old.phrase);
    Ok(notes)
}

pub(crate) fn check_password(pw: &str) -> Result<String, String> {
    let sealed = {
        let mut s = st();
        if let Some(t) = s.blocked_until {
            if t > Instant::now() {
                return Err(format!("Zu viele Fehlversuche, bitte {} Sekunden warten", (t - Instant::now()).as_secs() + 1));
            }
        }
        if s.busy {
            return Err("Es läuft schon eine Prüfung, bitte kurz warten".into());
        }
        let Some(x) = s.sealed.clone() else { return Err("Es gibt noch kein Wallet".into()) };
        s.busy = true;
        x
    };
    let res = vault::open(&sealed, pw); // rechenintensiv, ohne gehaltene Sperre
    let mut s = st();
    s.busy = false;
    match res {
        Ok(p) => {
            s.fails = 0;
            s.blocked_until = None;
            Ok(p)
        }
        Err(e) => {
            s.fails += 1;
            let wait = (1u64 << s.fails.min(9)).min(300);
            s.blocked_until = Some(Instant::now() + Duration::from_secs(wait));
            Err(format!("{e}. Nächster Versuch in {wait} s möglich"))
        }
    }
}

pub fn unlock(pw: &str) -> Result<(), String> {
    let phrase = check_password(pw)?;
    let mut s = st();
    if let Some((old, _)) = s.unlocked.take() {
        vault::wipe_string(old);
    }
    s.unlocked = Some((phrase, Instant::now() + Duration::from_secs(if lock_minutes() == 0 { 10 * 365 * 86400 } else { lock_minutes() * 60 })));
    Ok(())
}

pub fn lock() {
    let mut s = st();
    if let Some((p, _)) = s.unlocked.take() {
        vault::wipe_string(p);
    }
}

/// Passwort ändern: altes Passwort prüfen, Wörter neu verschlüsseln, Datei ersetzen, Wallet sperren.
pub fn change_password(old: &str, new: &str) -> Result<(), String> {
    change_password_with_rounds(old, new, vault::DEFAULT_ROUNDS)
}

fn change_password_with_rounds(old: &str, new: &str, rounds: u32) -> Result<(), String> {
    if new.chars().count() < MIN_PW {
        return Err(format!("Das neue Passwort braucht mindestens {MIN_PW} Zeichen"));
    }
    if new == old {
        return Err("Das neue Passwort ist gleich dem alten".into());
    }
    {
        let mut s = st();
        if s.sending {
            return Err("Es läuft gerade eine Zahlung".into());
        }
        s.sending = true;
    }
    let res = (|| {
        let phrase = check_password(old)?;
        let out = (|| {
            let xpub = st().sealed.as_ref().map(|x| x.xpub.clone()).ok_or("Es gibt noch kein Wallet")?;
            let sealed = vault::seal(new, &phrase, &xpub, rounds)?;
            // Gegenprobe vor dem Ersetzen: das neue Passwort muss die Wörter wirklich öffnen
            if vault::open(&sealed, new)? != phrase {
                return Err("interne Prüfung der neuen Verschlüsselung fehlgeschlagen".to_string());
            }
            write_private(&file(), &sealed.to_text())?;
            st().sealed = Some(sealed);
            Ok(())
        })();
        vault::wipe_string(phrase);
        out
    })();
    st().sending = false;
    if res.is_ok() {
        lock();
    }
    res
}

/// Passwort vergessen: Mit den 12 Wörtern (oder der alten Wallet-Datei) ein neues Passwort setzen. Geht nur, wenn die Wörter
/// genau zu dem Wallet gehören, das hier liegt. Sonst bleibt alles, wie es ist. Die alte Datei wird vorher kopiert.
/// Kanäle und Kanal-Schlüssel hängen an den Wörtern, nicht am Passwort, und bleiben unberührt.
pub fn reset_password(pw: &str, src: &str, old_pw: &str) -> Result<(), String> {
    reset_password_with_rounds(pw, src, old_pw, vault::DEFAULT_ROUNDS)
}

fn reset_password_with_rounds(pw: &str, src: &str, old_pw: &str, rounds: u32) -> Result<(), String> {
    if pw.chars().count() < MIN_PW {
        return Err(format!("Das neue Passwort braucht mindestens {MIN_PW} Zeichen"));
    }
    {
        let mut s = st();
        if s.sealed.is_none() {
            return Err("Es gibt noch kein Wallet".into());
        }
        if s.sending {
            return Err("Es läuft gerade eine Zahlung".into());
        }
        s.sending = true;
    }
    let res = (|| {
        let old = read_input(src, old_pw)?;
        let out = (|| {
            let xpub = Account::from_phrase(&old.phrase)?.xpub();
            if st().sealed.as_ref().map(|x| x.xpub != xpub).unwrap_or(true) {
                return Err("Diese Wörter gehören nicht zu diesem Wallet. Es wurde nichts geändert.".to_string());
            }
            let sealed = vault::seal(pw, &old.phrase, &xpub, rounds)?;
            // Gegenprobe vor dem Ersetzen: das neue Passwort muss die Wörter wirklich öffnen
            if vault::open(&sealed, pw)? != old.phrase {
                return Err("interne Prüfung der neuen Verschlüsselung fehlgeschlagen".to_string());
            }
            let f = file();
            let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            let text = std::fs::read_to_string(&f).map_err(|e| format!("Datei lesen: {e}"))?;
            write_private(&format!("{f}.alt-{ts}"), &text)?;
            write_private(&f, &sealed.to_text())?;
            let mut s = st();
            s.sealed = Some(sealed);
            s.fails = 0;
            s.blocked_until = None;
            Ok(())
        })();
        vault::wipe_string(old.phrase);
        out
    })();
    st().sending = false;
    if res.is_ok() {
        lock();
    }
    res
}

/// Wallet von diesem Node entfernen: Passwort prüfen, Wallet-Datei und Kanalliste beiseite legen
/// (umbenennen, nicht löschen), Wallet sperren. Zurück geht es nur mit den 12 Wörtern (`restore`)
/// oder indem man die Datei von Hand zurückbenennt.
pub fn remove(pw: &str) -> Result<String, String> {
    {
        let s = st();
        if s.sending {
            return Err("Es läuft gerade eine Zahlung".into());
        }
    }
    let phrase = check_password(pw)?;
    vault::wipe_string(phrase);
    lock();
    let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let f = file();
    let backup = format!("{f}.entfernt-{ts}");
    std::fs::rename(&f, &backup).map_err(|e| format!("Wallet-Datei beiseite legen: {e}"))?;
    let ch = channels_file();
    if std::path::Path::new(&ch).exists() {
        let _ = std::fs::rename(&ch, format!("{ch}.entfernt-{ts}"));
    }
    let ck = chankeys_file();
    if std::path::Path::new(&ck).exists() {
        let _ = std::fs::rename(&ck, format!("{ck}.entfernt-{ts}"));
    }
    st().sealed = None;
    Ok(backup)
}

/// Die Wörter noch einmal anzeigen: verlangt immer das Passwort, auch im entsperrten Zustand.
pub fn reveal(pw: &str) -> Result<String, String> {
    check_password(pw)
}


// ------------------------------------------------------------------ Senden
pub(crate) fn max_send() -> u64 {
    let lbc: u64 = crate::settings::get_u64("pay_limit_lbc").or_else(|| std::env::var("LBRY_WALLET_MAX_SEND_LBC").ok().and_then(|v| v.parse().ok())).unwrap_or(50);
    lbc.saturating_mul(crate::tx::DEWIES)
}

/// Entwurf aus Münzen, Ziel und Betrag ("max" = alles).
fn make_draft(ctx: &crate::hub::SpendContext, to: &str, amount: &str) -> Result<crate::tx::Draft, String> {
    let to_script = crate::tx::script_for_address(to)?; // bereinigt die Eingabe selbst
    let amt = if amount.trim().eq_ignore_ascii_case("max") { None } else { Some(crate::tx::parse_lbc(amount)?) };
    let d = crate::tx::plan(&ctx.coins, to_script, amt, ctx.rate, ctx.change_script.clone())?;
    if d.amount > max_send() {
        return Err(format!("Betrag über der Grenze von {} LBC pro Zahlung (änderbar unter Einstellungen)", max_send() / crate::tx::DEWIES));
    }
    d.check()?;
    Ok(d)
}

fn quote_json(ctx: &crate::hub::SpendContext, d: &crate::tx::Draft, to: &str) -> String {
    format!(
        "{{\"ok\":true,\"to\":{},\"amount\":{},\"fee\":{},\"change\":{},\"change_address\":{},\"inputs\":{},\"rate\":{},\"fee_source\":{},\"server\":{}}}",
        json_str(to),
        d.amount,
        d.fee,
        d.change,
        json_str(&ctx.change_address),
        d.coins.len(),
        ctx.rate,
        json_str(ctx.fee_source),
        json_str(&ctx.server)
    )
}

/// Vorschau ohne Passwort: braucht nur den öffentlichen Schlüssel.
pub fn send_preview(to: &str, amount: &str) -> Result<String, String> {
    let xpub = {
        let s = st();
        s.sealed.as_ref().map(|x| x.xpub.clone()).ok_or("Es gibt noch kein Wallet")?
    };
    let ctx = crate::hub::spend_context(&xpub)?;
    let to = crate::tx::normalize_address(to)?;
    let d = make_draft(&ctx, &to, amount)?;
    Ok(quote_json(&ctx, &d, &to))
}

/// Baut und signiert. Bricht ab, wenn Betrag oder Gebühr nicht der Vorschau entsprechen.
pub(crate) fn build_signed(phrase: &str, ctx: &crate::hub::SpendContext, to: &str, amount: &str, expect_amount: u64, expect_fee: u64) -> Result<(Vec<u8>, crate::tx::Draft), String> {
    let d = make_draft(ctx, to, amount)?;
    if d.amount != expect_amount || d.fee != expect_fee {
        return Err("Die Zahlung hat sich seit der Vorschau geändert (Guthaben oder Gebühr). Bitte neu prüfen.".into());
    }
    let acct = Account::from_phrase(phrase)?;
    let keyfn = |chain: u32, index: u32| {
        let k = acct.key(chain, index)?;
        Ok((k.private.ok_or("kein privater Schlüssel")?, k.public))
    };
    let raw = d.sign(&keyfn)?;
    Ok((raw, d))
}

/// Zahlung senden. Verlangt das Passwort bei jedem Aufruf.
pub fn send(pw: &str, to: &str, amount: &str, expect_amount: u64, expect_fee: u64) -> Result<String, String> {
    {
        let mut s = st();
        if s.sending {
            return Err("Es läuft schon eine Zahlung".into());
        }
        s.sending = true;
    }
    let res = crate::tx::normalize_address(to).and_then(|to| send_inner(pw, &to, amount, expect_amount, expect_fee));
    st().sending = false;
    res
}

fn send_inner(pw: &str, to: &str, amount: &str, expect_amount: u64, expect_fee: u64) -> Result<String, String> {
    let phrase = check_password(pw)?;
    let out = (|| {
        let acct = Account::from_phrase(&phrase)?;
        let xpub = acct.xpub();
        if st().sealed.as_ref().map(|x| x.xpub != xpub).unwrap_or(true) {
            return Err("Tresor und Schlüssel passen nicht zusammen".to_string());
        }
        let ctx = crate::hub::spend_context(&xpub)?;
        let (raw, d) = build_signed(&phrase, &ctx, to, amount, expect_amount, expect_fee)?;
        let txid = crate::hub::broadcast(&raw)?;
        let line = format!("{}\t{}\t{}\t{}\t{}\n", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0), txid, to, d.amount, d.fee);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(sent_file()) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
        println!("wallet: gesendet {} Dewies an {} (Gebühr {}) tx {}", d.amount, to, d.fee, txid);
        Ok(txid)
    })();
    vault::wipe_string(phrase);
    out
}

// ------------------------------------------------------------------ Kanäle
/// Pfad der Kanalschlüssel im Konto (wie im lbry-sdk): Konto/2/n.
const CHAIN_CHANNEL: u32 = 2;

fn channels_file() -> String {
    format!("{}.channels", file())
}

/// Gespeicherter Kanal: Zeit, Name, Schlüsselnummer, txid, claim_id, Schlüssel (hex), Einsatz.
#[derive(Clone)]
pub(crate) struct ChanRec {
    pub(crate) time: u64,
    pub(crate) name: String,
    pub(crate) index: u32,
    pub(crate) txid: String,
    pub(crate) claim_id: String,
    pub(crate) pubkey: String,
    pub(crate) bid: u64,
}

fn read_channels() -> Vec<ChanRec> {
    std::fs::read_to_string(channels_file())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f.len() == 7).then(|| ChanRec {
                time: f[0].parse().unwrap_or(0),
                name: f[1].to_string(),
                index: f[2].parse().unwrap_or(0),
                txid: f[3].to_string(),
                claim_id: f[4].to_string(),
                pubkey: f[5].to_string(),
                bid: f[6].parse().unwrap_or(0),
            })
        })
        .collect()
}

fn next_channel_index() -> u32 {
    next_index(&read_channels())
}

fn next_index(chans: &[ChanRec]) -> u32 {
    chans.iter().filter(|c| c.index != OLD_KEY).map(|c| c.index + 1).max().unwrap_or(0)
}

/// Schlüsselnummer eines Kanals, dessen Schlüssel nicht aus den Wörtern kommt, sondern in `<wallet>.chankeys` liegt.
const OLD_KEY: u32 = u32::MAX;

fn chankeys_file() -> String {
    format!("{}.chankeys", file())
}

/// Legt alte Kanal-Schlüssel verschlüsselt ab. Schon vorhandene bleiben unberührt. Gibt die Zahl der neuen zurück.
fn store_keys(acct: &Account, keys: &[[u8; 32]]) -> Result<usize, String> {
    let path = chankeys_file();
    let mut text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("Datei lesen: {e}")), // nie über eine unlesbare Datei schreiben
    };
    let known = crate::chankeys::known(&text);
    let mut n = 0;
    for k in keys {
        if known.contains(&crate::claim::to_hex(&crate::lbrykeys::public_from_private(k)?)) {
            continue;
        }
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&crate::chankeys::seal_line(acct, k)?);
        n += 1;
    }
    if n > 0 {
        write_private(&path, &text)?;
    }
    Ok(n)
}

/// Schlüsselpaar eines Kanals: aus den Wörtern (Konto/2/n) oder aus der Ablage alter Schlüssel. Passt immer zu `rec.pubkey`.
fn chan_key(acct: &Account, rec: &ChanRec) -> Result<([u8; 32], [u8; 33]), String> {
    if rec.index == OLD_KEY {
        let t = std::fs::read_to_string(chankeys_file()).unwrap_or_default();
        let k = crate::chankeys::open_key(acct, &t, &rec.pubkey)?.ok_or("Der Schlüssel dieses alten Kanals fehlt. Bitte die alte Wallet-Datei noch einmal einlesen.")?;
        return Ok((k, crate::lbrykeys::public_from_private(&k)?));
    }
    let ck = acct.key(CHAIN_CHANNEL, rec.index)?;
    if crate::claim::to_hex(&ck.public) != rec.pubkey {
        return Err("Der Kanalschlüssel aus den Wörtern passt nicht zum gespeicherten Kanal".into());
    }
    Ok((ck.private.ok_or("kein privater Schlüssel")?, ck.public))
}

/// Wie viele unbenutzte Schlüsselnummern hintereinander die Suche prüft, bevor sie aufhört.
const CHAN_GAP: u32 = 50;

#[derive(Default)]
struct Found {
    new: Vec<ChanRec>,
    /// Kanäle dieser Wallet, zu denen kein Schlüssel da ist
    missing: Vec<String>,
}

/// Ordnet Kanal-Claims der Wallet ihren Schlüsseln zu. `acct` darf ein Beobachter-Konto (xpub) sein.
fn match_channels(acct: &Account, claims: &[crate::hub::ClaimCoin], old_pub: &[String], have: &[ChanRec], now: u64) -> Result<Found, String> {
    let mut want: Vec<(&crate::hub::ClaimCoin, Option<String>)> = Vec::new();
    for c in claims {
        if have.iter().any(|h| h.claim_id == c.claim_id) {
            continue;
        }
        let Ok(i) = crate::claim::decode_value(&c.value) else { continue };
        if i.kind == "channel" {
            want.push((c, i.public_key.as_deref().and_then(crate::claim::channel_key_compressed).map(|k| crate::claim::to_hex(&k))));
        }
    }
    let mut out = Found::default();
    if want.is_empty() {
        return Ok(out);
    }
    let mut idx: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    let base = acct.root.child(CHAIN_CHANNEL)?;
    let (mut n, mut last) = (0u32, next_index(have));
    while n < last + CHAN_GAP {
        let p = crate::claim::to_hex(&base.child(n)?.public);
        if want.iter().any(|(_, w)| w.as_deref() == Some(p.as_str())) {
            idx.insert(p, n);
            last = last.max(n + 1);
        }
        n += 1;
    }
    want.sort_by_key(|(c, _)| c.height);
    for (c, p) in want {
        let index = p.as_ref().and_then(|p| idx.get(p).copied().or_else(|| old_pub.contains(p).then_some(OLD_KEY)));
        match (p, index) {
            (Some(pubkey), Some(index)) => out.new.push(ChanRec { time: now, name: c.name.clone(), index, txid: c.coin.txid.clone(), claim_id: c.claim_id.clone(), pubkey, bid: c.coin.value }),
            _ => out.missing.push(c.name.clone()),
        }
    }
    Ok(out)
}

/// Namen der gespeicherten Kanäle, die eine frische Suche mit gleicher Nummer und gleichem Schlüssel wiederfindet.
fn confirmed(have: &[ChanRec], fresh: &[ChanRec]) -> Vec<String> {
    have.iter().filter(|h| fresh.iter().any(|n| n.claim_id == h.claim_id && n.index == h.index && n.pubkey == h.pubkey)).map(|h| h.name.clone()).collect()
}

fn chan_line(c: &ChanRec) -> String {
    format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\n", c.time, c.name, c.index, c.txid, c.claim_id, c.pubkey, c.bid)
}

/// Sucht die Kanäle dieser Wallet in der Blockchain und trägt fehlende in die Kanalliste ein.
/// Braucht kein Passwort, sendet nichts und bewegt kein Geld.
pub fn recover_channels() -> Result<String, String> {
    static ONE: Mutex<()> = Mutex::new(());
    let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let xpub = xpub_of_wallet()?;
    let (_, _, claims) = crate::hub::spend_scan_all(&xpub)?;
    let have = read_channels();
    let old = crate::chankeys::known(&std::fs::read_to_string(chankeys_file()).unwrap_or_default());
    let acct = Account::from_xpub(&xpub)?;
    let f = match_channels(&acct, &claims, &old, &have, now_secs())?;
    // Gegenprobe: dieselbe Suche ohne die gespeicherte Liste muss die schon bekannten Kanäle genauso wiederfinden.
    let confirmed: Vec<String> = if have.is_empty() { Vec::new() } else { confirmed(&have, &match_channels(&acct, &claims, &old, &[], 0)?.new) };
    if xpub_of_wallet()? != xpub {
        return Err("Das Wallet hat sich während der Suche geändert".into());
    }
    if !f.new.is_empty() {
        use std::io::Write;
        let text: String = f.new.iter().map(chan_line).collect();
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(channels_file())
            .and_then(|mut h| h.write_all(text.as_bytes()))
            .map_err(|e| format!("Kanalliste schreiben: {e}"))?;
    }
    let names = |v: Vec<&String>| v.iter().map(|n| json_str(n)).collect::<Vec<_>>().join(",");
    Ok(format!(
        "{{\"ok\":true,\"added\":[{}],\"missing\":[{}],\"confirmed\":[{}],\"known\":{}}}",
        names(f.new.iter().map(|c| &c.name).collect()),
        names(f.missing.iter().collect()),
        names(confirmed.iter().collect()),
        have.len()
    ))
}

/// Ohne Kanalliste ist unbekannt, welche Schlüsselnummern schon benutzt sind: erst suchen, dann einen neuen Kanal anlegen.
fn ensure_channel_list() -> Result<(), String> {
    if std::path::Path::new(&channels_file()).exists() {
        return Ok(());
    }
    recover_channels().map(|_| ())
}

/// Alte Kanal-Schlüssel aus einer LBRY-Desktop-Wallet-Datei in das bestehende Wallet übernehmen, dann Kanäle suchen.
pub fn import_channel_keys(pw: &str, src: &str) -> Result<String, String> {
    let old = crate::chankeys::read_keys_only(src)?;
    if old.keys.is_empty() {
        return Err(if old.bad_keys > 0 { "Die Kanal-Schlüssel in der Datei sind nicht lesbar" } else { "In dieser Datei stehen keine alten Kanal-Schlüssel" }.into());
    }
    let phrase = check_password(pw)?;
    let r = Account::from_phrase(&phrase).and_then(|a| store_keys(&a, &old.keys));
    vault::wipe_string(phrase);
    let n = r?;
    println!("wallet: {n} alte Kanal-Schlüssel übernommen ({} schon da, {} nicht lesbar)", old.keys.len() - n, old.bad_keys);
    recover_channels()
}

/// Meine Kanäle (nur Verlauf, keine Geheimnisse).
pub fn channels_json() -> String {
    let items: Vec<String> = read_channels()
        .iter()
        .rev()
        .map(|c| {
            format!(
                "{{\"time\":{},\"name\":{},\"index\":{},\"txid\":{},\"claim_id\":{},\"pubkey\":{},\"bid\":{}}}",
                c.time,
                json_str(&c.name),
                c.index,
                json_str(&c.txid),
                json_str(&c.claim_id),
                json_str(&c.pubkey),
                c.bid
            )
        })
        .collect();
    format!("{{\"ok\":true,\"channels\":[{}]}}", items.join(","))
}

/// Öffentliche Kanalangaben (nur Name und Claim-ID, beides steht ohnehin in der Blockchain) für den Gast-Zugang.
pub fn channels_public_json() -> String {
    let items: Vec<String> = read_channels().iter().rev().map(|c| format!("{{\"name\":{},\"claim_id\":{}}}", json_str(&c.name), json_str(&c.claim_id))).collect();
    format!("{{\"ok\":true,\"channels\":[{}]}}", items.join(","))
}

/// Einsatz (Dewies): mindestens 0,001 LBC, höchstens die Sendegrenze.
pub(crate) fn parse_bid(bid: &str) -> Result<u64, String> {
    let b = crate::tx::parse_lbc(bid)?;
    if b < crate::channel::MIN_BID {
        return Err("Einsatz zu klein (mindestens 0,001 LBC)".into());
    }
    if b > max_send() {
        return Err("Einsatz über der Zahlungsgrenze (änderbar unter Einstellungen)".into());
    }
    Ok(b)
}

/// Entwurf für die Kanal-Transaktion: Ausgabe 0 ist der Claim (Einsatz), Rest geht als Wechselgeld zurück.
fn channel_draft(ctx: &crate::hub::SpendContext, pubkey: &[u8; 33], full: &str, bid: u64, title: &str, desc: &str) -> Result<crate::tx::Draft, String> {
    let value = crate::channel::channel_value(pubkey, title, desc)?;
    let script = crate::channel::claim_name_script(full, &value, &ctx.change_script);
    let extra = (script.len() as u64).saturating_sub(25) + 2;
    let d = crate::tx::plan_extra(&ctx.coins, script, Some(bid), ctx.rate, ctx.change_script.clone(), extra)?;
    d.check()?;
    Ok(d)
}

/// Namensprüfung und Vorschau (ohne Passwort).
pub fn channel_preview(name: &str, bid: &str, title: &str, desc: &str) -> Result<String, String> {
    let xpub = {
        let s = st();
        s.sealed.as_ref().map(|x| x.xpub.clone()).ok_or("Es gibt noch kein Wallet")?
    };
    let full = crate::channel::channel_name(name)?;
    let bid = parse_bid(bid)?;
    let ns = crate::hub::name_status(&full)?;
    if ns.taken {
        return Ok(format!(
            "{{\"ok\":true,\"taken\":true,\"name\":{},\"claim_id\":{},\"owner_amount\":{},\"height\":{},\"server\":{}}}",
            json_str(&full),
            json_str(&ns.claim_id),
            ns.amount,
            ns.height,
            json_str(&ns.server)
        ));
    }
    ensure_channel_list()?;
    let ctx = crate::hub::spend_context(&xpub)?;
    let idx = next_channel_index();
    let pubkey = Account::from_xpub(&xpub)?.key(CHAIN_CHANNEL, idx)?.public;
    let d = channel_draft(&ctx, &pubkey, &full, bid, title, desc)?;
    Ok(format!(
        "{{\"ok\":true,\"taken\":false,\"name\":{},\"bid\":{},\"fee\":{},\"change\":{},\"inputs\":{},\"rate\":{},\"fee_source\":{},\"server\":{},\"key_index\":{}}}",
        json_str(&full),
        d.amount,
        d.fee,
        d.change,
        d.coins.len(),
        ctx.rate,
        json_str(ctx.fee_source),
        json_str(&ctx.server),
        idx
    ))
}

/// Baut und signiert die Kanal-Transaktion und prüft sie vor der Ausgabe noch einmal selbst.
pub(crate) fn channel_build_signed(acct: &Account, ctx: &crate::hub::SpendContext, idx: u32, full: &str, bid: u64, title: &str, desc: &str, expect_bid: u64, expect_fee: u64) -> Result<(Vec<u8>, crate::tx::Draft, [u8; 33]), String> {
    let ck = acct.key(CHAIN_CHANNEL, idx)?;
    let d = channel_draft(ctx, &ck.public, full, bid, title, desc)?;
    if d.amount != expect_bid || d.fee != expect_fee {
        return Err("Die Transaktion hat sich seit der Vorschau geändert (Guthaben oder Gebühr). Bitte neu prüfen.".into());
    }
    let keyfn = |chain: u32, index: u32| {
        let k = acct.key(chain, index)?;
        Ok((k.private.ok_or("kein privater Schlüssel")?, k.public))
    };
    let raw = d.sign(&keyfn)?;
    // Gegenprobe: Ausgabe 0 muss ein Claim mit genau diesem Namen und Schlüssel sein
    let tx = crate::claim::parse_tx(&raw)?;
    let o = tx.outputs.first().ok_or("Transaktion ohne Ausgabe")?;
    let cs = crate::claim::parse_claim_script(&o.script)?;
    let info = crate::claim::decode_value(&cs.value)?;
    if cs.kind != crate::claim::ScriptKind::Claim || cs.name != full || o.value != bid || info.kind != "channel" || info.public_key.as_deref() != Some(&ck.public[..]) {
        return Err("interne Prüfung der Kanal-Transaktion fehlgeschlagen".into());
    }
    Ok((raw, d, ck.public))
}

/// Kanal anlegen. Verlangt das Passwort bei jedem Aufruf.
pub fn channel_create(pw: &str, name: &str, bid: &str, title: &str, desc: &str, expect_bid: u64, expect_fee: u64) -> Result<String, String> {
    {
        let mut s = st();
        if s.sending {
            return Err("Es läuft schon eine Zahlung".into());
        }
        s.sending = true;
    }
    let res = channel_create_inner(pw, name, bid, title, desc, expect_bid, expect_fee);
    st().sending = false;
    res
}

fn channel_create_inner(pw: &str, name: &str, bid: &str, title: &str, desc: &str, expect_bid: u64, expect_fee: u64) -> Result<String, String> {
    let full = crate::channel::channel_name(name)?;
    let bid = parse_bid(bid)?;
    let phrase = check_password(pw)?;
    let out = (|| {
        let acct = Account::from_phrase(&phrase)?;
        let xpub = acct.xpub();
        if st().sealed.as_ref().map(|x| x.xpub != xpub).unwrap_or(true) {
            return Err("Tresor und Schlüssel passen nicht zusammen".to_string());
        }
        if crate::hub::name_status(&full)?.taken {
            return Err("Der Name ist inzwischen vergeben".to_string());
        }
        ensure_channel_list()?;
        let ctx = crate::hub::spend_context(&xpub)?;
        let idx = next_channel_index();
        let (raw, d, pubkey) = channel_build_signed(&acct, &ctx, idx, &full, bid, title, desc, expect_bid, expect_fee)?;
        let txid = crate::hub::broadcast(&raw)?;
        let claim_id = crate::claim::claim_id_hex(&crate::tx::txid_bytes(&txid)?, 0);
        let line = format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
            full,
            idx,
            txid,
            claim_id,
            crate::claim::to_hex(&pubkey),
            d.amount
        );
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(channels_file()) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
        println!("wallet: Kanal {} angelegt, Einsatz {} Dewies, Gebühr {}, tx {}", full, d.amount, d.fee, txid);
        Ok(format!("{{\"ok\":true,\"txid\":{},\"claim_id\":{},\"name\":{}}}", json_str(&txid), json_str(&claim_id), json_str(&full)))
    })();
    vault::wipe_string(phrase);
    out
}

// ------------------------------------------------------------------ Tip / Unterstützen
/// "tip" = Betrag geht an den Besitzer des Claims, "support" = Betrag bleibt beim eigenen Wallet (gebunden, hebt den Claim).
fn tip_mode(mode: &str) -> Result<bool, String> {
    match mode {
        "tip" => Ok(true),
        "support" => Ok(false),
        _ => Err("Art unbekannt (tip oder support)".into()),
    }
}

fn tip_amount(amount: &str) -> Result<u64, String> {
    let a = crate::tx::parse_lbc(amount)?;
    if a < crate::tx::DUST.max(100_000) {
        return Err("Betrag zu klein (mindestens 0,001 LBC)".into());
    }
    if a > max_send() {
        return Err(format!("Betrag über der Grenze von {} LBC pro Zahlung (änderbar unter Einstellungen)", max_send() / crate::tx::DEWIES));
    }
    Ok(a)
}

pub(crate) fn tip_draft(ctx: &crate::hub::SpendContext, t: &crate::hub::TipTarget, tip: bool, amount: u64) -> Result<(crate::tx::Draft, Vec<u8>), String> {
    let pay = if tip { t.pay_script.clone() } else { ctx.change_script.clone() };
    let script = crate::channel::support_script(&t.name, &t.claim_id, &pay)?;
    let extra = (script.len() as u64).saturating_sub(25) + 2;
    let d = crate::tx::plan_extra(&ctx.coins, script, Some(amount), ctx.rate, ctx.change_script.clone(), extra)?;
    d.check()?;
    Ok((d, pay))
}

pub fn tip_preview(name: &str, claim_id: &str, amount: &str, mode: &str) -> Result<String, String> {
    let xpub = {
        let s = st();
        s.sealed.as_ref().map(|x| x.xpub.clone()).ok_or("Es gibt noch kein Wallet")?
    };
    let tip = tip_mode(mode)?;
    let amt = tip_amount(amount)?;
    let t = crate::hub::tip_target(name, claim_id)?;
    let ctx = crate::hub::spend_context(&xpub)?;
    let (d, pay) = tip_draft(&ctx, &t, tip, amt)?;
    let to = crate::tx::p2pkh_hash(&pay).map(|h| crate::lbrykeys::address_from_hash(&h)).unwrap_or_default();
    Ok(format!(
        "{{\"ok\":true,\"mode\":{},\"name\":{},\"claim_id\":{},\"title\":{},\"to\":{},\"amount\":{},\"fee\":{},\"change\":{},\"inputs\":{},\"rate\":{},\"fee_source\":{},\"server\":{}}}",
        json_str(mode), json_str(&t.name), json_str(&t.claim_id), json_str(&t.title), json_str(&to), d.amount, d.fee, d.change, d.coins.len(), ctx.rate, json_str(ctx.fee_source), json_str(&ctx.server)
    ))
}

pub(crate) fn tip_build_signed(acct: &Account, ctx: &crate::hub::SpendContext, t: &crate::hub::TipTarget, tip: bool, amount: u64, expect_amount: u64, expect_fee: u64) -> Result<(Vec<u8>, crate::tx::Draft), String> {
    let (d, pay) = tip_draft(ctx, t, tip, amount)?;
    if d.amount != expect_amount || d.fee != expect_fee {
        return Err("Die Zahlung hat sich seit der Vorschau geändert (Guthaben oder Gebühr). Bitte neu prüfen.".into());
    }
    let keyfn = |chain: u32, index: u32| {
        let k = acct.key(chain, index)?;
        Ok((k.private.ok_or("kein privater Schlüssel")?, k.public))
    };
    let raw = d.sign(&keyfn)?;
    // Gegenprobe: Ausgabe 0 muss ein Support für genau diesen Claim sein, mit dem erwarteten Empfänger und Betrag
    let tx = crate::claim::parse_tx(&raw)?;
    let o = tx.outputs.first().ok_or("Transaktion ohne Ausgabe")?;
    let cs = crate::claim::parse_claim_script(&o.script)?;
    let mut want_id = crate::claim::from_hex(&t.claim_id)?;
    want_id.reverse();
    let id_ok = cs.claim_id.map(|c| c.to_vec() == want_id).unwrap_or(false);
    if cs.kind != crate::claim::ScriptKind::Support || cs.name != t.name || !id_ok || o.value != amount || cs.pay != pay {
        return Err("interne Prüfung der Tip-Transaktion fehlgeschlagen".into());
    }
    Ok((raw, d))
}

pub fn tip_create(pw: &str, name: &str, claim_id: &str, amount: &str, mode: &str, expect_amount: u64, expect_fee: u64) -> Result<String, String> {
    {
        let mut s = st();
        if s.sending {
            return Err("Es läuft schon eine Zahlung".into());
        }
        s.sending = true;
    }
    let res = tip_create_inner(pw, name, claim_id, amount, mode, expect_amount, expect_fee);
    st().sending = false;
    res
}

fn tip_create_inner(pw: &str, name: &str, claim_id: &str, amount: &str, mode: &str, expect_amount: u64, expect_fee: u64) -> Result<String, String> {
    let tip = tip_mode(mode)?;
    let amt = tip_amount(amount)?;
    let phrase = check_password(pw)?;
    let out = (|| {
        let acct = Account::from_phrase(&phrase)?;
        let xpub = acct.xpub();
        if st().sealed.as_ref().map(|x| x.xpub != xpub).unwrap_or(true) {
            return Err("Tresor und Schlüssel passen nicht zusammen".to_string());
        }
        let t = crate::hub::tip_target(name, claim_id)?;
        let ctx = crate::hub::spend_context(&xpub)?;
        let (raw, d) = tip_build_signed(&acct, &ctx, &t, tip, amt, expect_amount, expect_fee)?;
        let txid = crate::hub::broadcast(&raw)?;
        let label = format!("{} {}#{}", if tip { "Tip" } else { "Support" }, t.name, &t.claim_id[..8]);
        let line = format!("{}\t{}\t{}\t{}\t{}\n", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0), txid, label, d.amount, d.fee);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(sent_file()) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
        println!("wallet: {label} {} Dewies (Gebühr {}) tx {}", d.amount, d.fee, txid);
        Ok(format!("{{\"ok\":true,\"txid\":{}}}", json_str(&txid)))
    })();
    vault::wipe_string(phrase);
    out
}

// ------------------------------------------------------------------ Support zurückholen
pub(crate) fn xpub_of_wallet() -> Result<String, String> {
    let s = st();
    s.sealed.as_ref().map(|x| x.xpub.clone()).ok_or_else(|| "Es gibt noch kein Wallet".to_string())
}

/// Liste der eigenen, zurückholbaren Supports (ohne Passwort).
pub fn supports_json() -> Result<String, String> {
    let xpub = xpub_of_wallet()?;
    let (_, sup) = crate::hub::spend_scan(&xpub)?;
    let items: Vec<String> = sup
        .iter()
        .map(|s| format!("{{\"txid\":{},\"vout\":{},\"value\":{},\"name\":{},\"claim_id\":{},\"height\":{}}}", json_str(&s.coin.txid), s.coin.vout, s.coin.value, json_str(&s.name), json_str(&s.claim_id), s.height))
        .collect();
    Ok(format!("{{\"ok\":true,\"supports\":[{}]}}", items.join(",")))
}

/// Entwurf: ein Support geht abzüglich Gebühr zurück an eine eigene Wechsel-Adresse.
pub(crate) fn unsupport_draft(ctx: &crate::hub::SpendContext, sup: &[crate::hub::SupportCoin], txid: &str, vout: u32) -> Result<(crate::tx::Draft, crate::hub::SupportCoin), String> {
    let s = sup.iter().find(|s| s.coin.txid == txid && s.coin.vout == vout).ok_or("Dieser Support gehört nicht (mehr) zum Wallet oder ist noch unbestätigt")?;
    if crate::tx::spend_hash(&s.coin.script).is_none() {
        return Err("Ausgang ist kein einfacher Support".into());
    }
    if ctx.rate == 0 || ctx.rate > 1000 {
        return Err("Gebührensatz unplausibel".into());
    }
    let fee = crate::tx::estimate_size(1, 1) * ctx.rate;
    if s.coin.value <= fee + crate::tx::DUST {
        return Err("Der Support ist zu klein, die Gebühr würde ihn aufbrauchen".into());
    }
    let d = crate::tx::Draft { coins: vec![s.coin.clone()], to_script: ctx.change_script.clone(), amount: s.coin.value - fee, change: 0, change_script: ctx.change_script.clone(), fee, data: None };
    d.check()?;
    Ok((d, s.clone()))
}

pub fn unsupport_preview(txid: &str, vout: u32) -> Result<String, String> {
    let xpub = xpub_of_wallet()?;
    let (ctx, sup) = crate::hub::spend_scan(&xpub)?;
    let (d, s) = unsupport_draft(&ctx, &sup, txid, vout)?;
    Ok(format!(
        "{{\"ok\":true,\"name\":{},\"claim_id\":{},\"value\":{},\"amount\":{},\"fee\":{},\"to\":{},\"rate\":{},\"fee_source\":{},\"server\":{}}}",
        json_str(&s.name), json_str(&s.claim_id), s.coin.value, d.amount, d.fee, json_str(&ctx.change_address), ctx.rate, json_str(ctx.fee_source), json_str(&ctx.server)
    ))
}

pub(crate) fn unsupport_build_signed(acct: &Account, ctx: &crate::hub::SpendContext, sup: &[crate::hub::SupportCoin], txid: &str, vout: u32, expect_amount: u64, expect_fee: u64) -> Result<(Vec<u8>, crate::tx::Draft, crate::hub::SupportCoin), String> {
    let (d, s) = unsupport_draft(ctx, sup, txid, vout)?;
    if d.amount != expect_amount || d.fee != expect_fee {
        return Err("Die Zahlung hat sich seit der Vorschau geändert (Gebühr). Bitte neu prüfen.".into());
    }
    let keyfn = |chain: u32, index: u32| {
        let k = acct.key(chain, index)?;
        Ok((k.private.ok_or("kein privater Schlüssel")?, k.public))
    };
    let raw = d.sign(&keyfn)?;
    // Gegenprobe: genau ein Eingang (der Support), genau eine Ausgabe an die eigene Wechsel-Adresse
    let tx = crate::tx::Tx::parse(&raw)?;
    let want_prev = crate::tx::txid_bytes(txid)?;
    if tx.inputs.len() != 1 || tx.inputs[0].prev_txid != want_prev || tx.inputs[0].vout != vout || tx.outputs.len() != 1 || tx.outputs[0].script != ctx.change_script || tx.outputs[0].value != expect_amount {
        return Err("interne Prüfung der Rückhol-Transaktion fehlgeschlagen".into());
    }
    Ok((raw, d, s))
}

pub fn unsupport_send(pw: &str, txid: &str, vout: u32, expect_amount: u64, expect_fee: u64) -> Result<String, String> {
    {
        let mut s = st();
        if s.sending {
            return Err("Es läuft schon eine Zahlung".into());
        }
        s.sending = true;
    }
    let res = unsupport_send_inner(pw, txid, vout, expect_amount, expect_fee);
    st().sending = false;
    res
}

fn unsupport_send_inner(pw: &str, txid: &str, vout: u32, expect_amount: u64, expect_fee: u64) -> Result<String, String> {
    let phrase = check_password(pw)?;
    let out = (|| {
        let acct = Account::from_phrase(&phrase)?;
        let xpub = acct.xpub();
        if st().sealed.as_ref().map(|x| x.xpub != xpub).unwrap_or(true) {
            return Err("Tresor und Schlüssel passen nicht zusammen".to_string());
        }
        let (ctx, sup) = crate::hub::spend_scan(&xpub)?;
        let (raw, d, s) = unsupport_build_signed(&acct, &ctx, &sup, txid, vout, expect_amount, expect_fee)?;
        let new_txid = crate::hub::broadcast(&raw)?;
        let label = format!("Support zurück {}#{}", s.name, &s.claim_id[..8]);
        let line = format!("{}\t{}\t{}\t{}\t{}\n", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0), new_txid, label, d.amount, d.fee);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(sent_file()) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
        println!("wallet: {label} {} Dewies (Gebühr {}) tx {}", d.amount, d.fee, new_txid);
        Ok(format!("{{\"ok\":true,\"txid\":{}}}", json_str(&new_txid)))
    })();
    vault::wipe_string(phrase);
    out
}

// ------------------------------------------------------------------ Eigene Inhalte verwalten (Löschen)
/// Nur eigene Streams (Videos, Beiträge). Kanäle und Sonstiges tauchen hier nie auf und lassen sich nie löschen.
fn own_streams(claims: &[crate::hub::ClaimCoin]) -> Vec<(&crate::hub::ClaimCoin, crate::claim::ClaimInfo)> {
    let mut seen = std::collections::HashSet::new();
    let mut v: Vec<_> = claims
        .iter()
        .filter_map(|c| {
            let info = crate::claim::decode_value(&c.value).ok()?;
            (info.kind == "stream").then_some((c, info))
        })
        .collect();
    v.sort_by(|a, b| b.0.height.cmp(&a.0.height));
    v.retain(|(c, _)| seen.insert(c.claim_id.clone()));
    v
}

pub fn claims_mine_json() -> Result<String, String> {
    let xpub = xpub_of_wallet()?;
    let (_, _, claims) = crate::hub::spend_scan_all(&xpub)?;
    let items: Vec<String> = own_streams(&claims)
        .iter()
        .map(|(c, i)| {
            format!(
                "{{\"name\":{},\"claim_id\":{},\"txid\":{},\"vout\":{},\"bid\":{},\"height\":{},\"title\":{},\"description\":{},\"tags\":{},\"media_type\":{},\"size\":{},\"release_time\":{},\"fee\":{}}}",
                json_str(&c.name),
                json_str(&c.claim_id),
                json_str(&c.coin.txid),
                c.coin.vout,
                c.coin.value,
                c.height,
                json_str(&i.title),
                json_str(&i.description),
                json_str(&i.tags.join(", ")),
                json_str(&i.media_type),
                i.size,
                i.release_time,
                crate::claim::Fee::json(i.fee.as_ref())
            )
        })
        .collect();
    let reposts: Vec<String> = claims
        .iter()
        .filter_map(|c| {
            let of = crate::claim::decode_value(&c.value).ok()?.reposted_claim_id?;
            Some(format!("{{\"name\":{},\"claim_id\":{},\"txid\":{},\"vout\":{},\"bid\":{},\"height\":{},\"of\":{}}}", json_str(&c.name), json_str(&c.claim_id), json_str(&c.coin.txid), c.coin.vout, c.coin.value, c.height, json_str(&of)))
        })
        .collect();
    Ok(format!("{{\"ok\":true,\"claims\":[{}],\"reposts\":[{}]}}", items.join(","), reposts.join(",")))
}

pub(crate) fn abandon_draft(ctx: &crate::hub::SpendContext, claims: &[crate::hub::ClaimCoin], txid: &str, vout: u32) -> Result<(crate::tx::Draft, crate::hub::ClaimCoin), String> {
    let c = claims.iter().find(|c| c.coin.txid == txid && c.coin.vout == vout).ok_or("Dieser Eintrag gehört nicht (mehr) zur Wallet oder ist noch unbestätigt")?;
    let info = crate::claim::decode_value(&c.value).map_err(|_| "Eintrag nicht lesbar".to_string())?;
    if info.kind != "stream" && info.kind != "repost" {
        return Err("Hier lassen sich nur Videos, Beiträge und Reposts löschen, keine Kanäle".into());
    }
    if crate::tx::spend_hash_claims(&c.coin.script).is_none() {
        return Err("Ausgang ist kein einfacher Claim".into());
    }
    if ctx.rate == 0 || ctx.rate > 1000 {
        return Err("Gebührensatz unplausibel".into());
    }
    let fee = crate::tx::estimate_size(1, 1) * ctx.rate;
    if c.coin.value <= fee + crate::tx::DUST {
        return Err("Der Einsatz ist zu klein, die Gebühr würde ihn aufbrauchen".into());
    }
    let d = crate::tx::Draft { coins: vec![c.coin.clone()], to_script: ctx.change_script.clone(), amount: c.coin.value - fee, change: 0, change_script: ctx.change_script.clone(), fee, data: None };
    d.check()?;
    Ok((d, c.clone()))
}

pub fn abandon_preview(txid: &str, vout: u32) -> Result<String, String> {
    let xpub = xpub_of_wallet()?;
    let (ctx, _, claims) = crate::hub::spend_scan_all(&xpub)?;
    let (d, c) = abandon_draft(&ctx, &claims, txid, vout)?;
    let title = crate::claim::decode_value(&c.value).map(|i| i.title).unwrap_or_default();
    Ok(format!(
        "{{\"ok\":true,\"name\":{},\"claim_id\":{},\"title\":{},\"value\":{},\"amount\":{},\"fee\":{},\"to\":{},\"rate\":{},\"fee_source\":{},\"server\":{}}}",
        json_str(&c.name), json_str(&c.claim_id), json_str(&title), c.coin.value, d.amount, d.fee, json_str(&ctx.change_address), ctx.rate, json_str(ctx.fee_source), json_str(&ctx.server)
    ))
}

pub(crate) fn abandon_build_signed(acct: &Account, ctx: &crate::hub::SpendContext, claims: &[crate::hub::ClaimCoin], txid: &str, vout: u32, expect_amount: u64, expect_fee: u64) -> Result<(Vec<u8>, crate::tx::Draft, crate::hub::ClaimCoin), String> {
    let (d, c) = abandon_draft(ctx, claims, txid, vout)?;
    if d.amount != expect_amount || d.fee != expect_fee {
        return Err("Die Zahlung hat sich seit der Vorschau geändert (Gebühr). Bitte neu prüfen.".into());
    }
    let keyfn = |chain: u32, index: u32| {
        let k = acct.key(chain, index)?;
        Ok((k.private.ok_or("kein privater Schlüssel")?, k.public))
    };
    let raw = d.sign_claims(&keyfn)?;
    // Gegenprobe: genau ein Eingang (der Claim), genau eine Ausgabe an die eigene Wechsel-Adresse
    let tx = crate::tx::Tx::parse(&raw)?;
    let want_prev = crate::tx::txid_bytes(txid)?;
    if tx.inputs.len() != 1 || tx.inputs[0].prev_txid != want_prev || tx.inputs[0].vout != vout || tx.outputs.len() != 1 || tx.outputs[0].script != ctx.change_script || tx.outputs[0].value != expect_amount {
        return Err("interne Prüfung der Lösch-Transaktion fehlgeschlagen".into());
    }
    Ok((raw, d, c))
}

pub fn abandon_send(pw: &str, txid: &str, vout: u32, expect_amount: u64, expect_fee: u64) -> Result<String, String> {
    {
        let mut s = st();
        if s.sending {
            return Err("Es läuft schon eine Zahlung".into());
        }
        s.sending = true;
    }
    let res = abandon_send_inner(pw, txid, vout, expect_amount, expect_fee);
    st().sending = false;
    res
}

fn abandon_send_inner(pw: &str, txid: &str, vout: u32, expect_amount: u64, expect_fee: u64) -> Result<String, String> {
    let phrase = check_password(pw)?;
    let out = (|| {
        let acct = Account::from_phrase(&phrase)?;
        let xpub = acct.xpub();
        if st().sealed.as_ref().map(|x| x.xpub != xpub).unwrap_or(true) {
            return Err("Tresor und Schlüssel passen nicht zusammen".to_string());
        }
        let (ctx, _, claims) = crate::hub::spend_scan_all(&xpub)?;
        let (raw, d, c) = abandon_build_signed(&acct, &ctx, &claims, txid, vout, expect_amount, expect_fee)?;
        let new_txid = crate::hub::broadcast(&raw)?;
        let label = format!("Gelöscht {}#{}", c.name, &c.claim_id[..8]);
        let line = format!("{}\t{}\t{}\t{}\t{}\n", now_secs(), new_txid, label, d.amount, d.fee);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(sent_file()) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
        println!("wallet: {label} {} Dewies zurück (Gebühr {}) tx {}", d.amount, d.fee, new_txid);
        Ok(format!("{{\"ok\":true,\"txid\":{}}}", json_str(&new_txid)))
    })();
    vault::wipe_string(phrase);
    out
}


// ------------------------------------------------------------------ Eigene Inhalte ändern (Titel, Beschreibung, Tags)
pub struct EditReq<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub tags: &'a str,
    /// None = Preis unverändert, Some(None) = kostenlos.
    pub fee: Option<Option<crate::claim::Fee>>,
}

/// Der Kanal, der den Claim signiert hat, muss in dieser Wallet liegen.
fn chan_for_claim(info: &crate::claim::ClaimInfo, chans: &[ChanRec]) -> Result<ChanRec, String> {
    let cid = info.channel_id.clone().ok_or("Dieser Eintrag ist nicht von einem Kanal signiert und lässt sich hier nicht ändern")?;
    chans.iter().rev().find(|c| c.claim_id == cid).cloned().ok_or_else(|| "Der Kanal dieses Eintrags gehört nicht zu dieser Wallet".to_string())
}

/// Neue Nachricht und Entwurf: Eingang 0 ist der bisherige Claim, dazu freie Münzen für die Gebühr. Der Einsatz bleibt gleich.
pub(crate) fn update_plan(ctx: &crate::hub::SpendContext, claim: &crate::hub::ClaimCoin, req: &EditReq, chans: &[ChanRec]) -> Result<(crate::tx::Draft, Vec<u8>, crate::claim::ClaimInfo, ChanRec), String> {
    let info = crate::claim::decode_value(&claim.value).map_err(|_| "Eintrag nicht lesbar".to_string())?;
    if info.kind != "stream" {
        return Err("Hier lassen sich nur Videos und Beiträge ändern".into());
    }
    let rec = chan_for_claim(&info, chans)?;
    if claim.value.len() < 85 || claim.value[0] != 1 {
        return Err("Eintrag ist nicht signiert".into());
    }
    let tags = crate::publish::parse_tags(req.tags);
    let msg = crate::publish::edit_message(&claim.value[85..], &crate::publish::Meta { title: req.title, description: req.description, thumbnail_url: &info.thumbnail_url, tags })?;
    let msg = match &req.fee {
        None => msg,
        Some(None) => crate::publish::with_fee(&msg, None)?,
        Some(Some(f)) => {
            // eine bereits eingetragene Zahladresse bleibt erhalten
            let mut f = f.clone();
            f.address = info.fee.as_ref().map(|o| o.address.clone()).unwrap_or_default();
            crate::publish::with_fee(&msg, Some(&f))?
        }
    };
    let d = plan_draft(ctx, claim, crate::publish::signed_len(&msg))?;
    Ok((d, msg, info, rec))
}

/// Entwurf für ein Update: Eingang 0 ist der bisherige Claim, dazu freie Münzen für die Gebühr. `value_len` = Länge des neuen Werts.
fn plan_draft(ctx: &crate::hub::SpendContext, claim: &crate::hub::ClaimCoin, value_len: usize) -> Result<crate::tx::Draft, String> {
    if ctx.rate == 0 || ctx.rate > 1000 {
        return Err("Gebührensatz unplausibel".into());
    }
    let placeholder = vec![0u8; value_len];
    let script = crate::channel::update_script(&claim.name, &claim.claim_id, &placeholder, &ctx.change_script)?;
    let extra = (script.len() as u64).saturating_sub(25) + 2;
    let mut pool: Vec<crate::tx::Coin> = ctx.coins.iter().filter(|c| crate::tx::p2pkh_hash(&c.script).is_some()).cloned().collect();
    pool.sort_by(|a, b| b.value.cmp(&a.value));
    let mut chosen: Vec<crate::tx::Coin> = Vec::new();
    let mut sum = 0u64;
    for c in pool {
        chosen.push(c.clone());
        sum += c.value;
        let fee = (crate::tx::estimate_size(1 + chosen.len(), 2) + extra) * ctx.rate;
        if sum >= fee {
            let change = sum - fee;
            let (change, fee) = if change < crate::tx::DUST { (0, sum) } else { (change, fee) };
            let mut coins = vec![claim.coin.clone()];
            coins.extend(chosen);
            let d = crate::tx::Draft { coins, to_script: script, amount: claim.coin.value, change, change_script: ctx.change_script.clone(), fee, data: None };
            d.check()?;
            return Ok(d);
        }
    }
    Err("Guthaben reicht nicht für die Gebühr".into())
}

pub fn update_preview(txid: &str, vout: u32, req: &EditReq) -> Result<String, String> {
    let xpub = xpub_of_wallet()?;
    let (ctx, _, claims) = crate::hub::spend_scan_all(&xpub)?;
    let c = claims.iter().find(|c| c.coin.txid == txid && c.coin.vout == vout).ok_or("Dieser Eintrag gehört nicht (mehr) zur Wallet oder ist noch unbestätigt")?;
    let (d, _, info, _) = update_plan(&ctx, c, req, &read_channels())?;
    Ok(format!(
        "{{\"ok\":true,\"name\":{},\"claim_id\":{},\"old_title\":{},\"title\":{},\"bid\":{},\"fee\":{},\"change\":{},\"inputs\":{},\"rate\":{},\"fee_source\":{},\"server\":{}}}",
        json_str(&c.name), json_str(&c.claim_id), json_str(&info.title), json_str(req.title.trim()), d.amount, d.fee, d.change, d.coins.len(), ctx.rate, json_str(ctx.fee_source), json_str(&ctx.server)
    ))
}

pub(crate) fn update_build_signed(acct: &Account, ctx: &crate::hub::SpendContext, claims: &[crate::hub::ClaimCoin], chans: &[ChanRec], txid: &str, vout: u32, req: &EditReq, expect_fee: u64) -> Result<(Vec<u8>, crate::tx::Draft, crate::hub::ClaimCoin), String> {
    let c = claims.iter().find(|c| c.coin.txid == txid && c.coin.vout == vout).ok_or("Dieser Eintrag gehört nicht (mehr) zur Wallet oder ist noch unbestätigt")?;
    let (mut d, msg, info, rec) = update_plan(ctx, c, req, chans)?;
    if d.fee != expect_fee {
        return Err("Die Gebühr hat sich seit der Vorschau geändert. Bitte neu prüfen.".into());
    }
    let (ck_priv, ck_pub) = chan_key(acct, &rec)?;
    let first = crate::tx::txid_bytes(&d.coins.first().ok_or("keine Eingabe")?.txid)?;
    let first_vout = d.coins.first().ok_or("keine Eingabe")?.vout;
    let mut chash = crate::claim::from_hex(&rec.claim_id)?;
    chash.reverse();
    let chash: [u8; 20] = chash.try_into().map_err(|_| "Kanal-ID hat nicht 20 Byte".to_string())?;
    let digest = crate::publish::signing_digest_outpoint(&first, first_vout, &chash, &msg);
    let sig = crate::lbrykeys::ecdsa_sign_compact(&ck_priv, &digest)?;
    if !crate::lbrykeys::ecdsa_verify_compact(&ck_pub, &digest, &sig) {
        return Err("Signaturprüfung fehlgeschlagen".into());
    }
    let value = crate::publish::signed_value(&chash, &sig, &msg);
    let script = crate::channel::update_script(&c.name, &c.claim_id, &value, &ctx.change_script)?;
    if script.len() != d.to_script.len() {
        return Err("interne Längenprüfung fehlgeschlagen".into());
    }
    d.to_script = script;
    let keyfn = |chain: u32, index: u32| {
        let k = acct.key(chain, index)?;
        Ok((k.private.ok_or("kein privater Schlüssel")?, k.public))
    };
    let raw = d.sign_claims(&keyfn)?;
    // Gegenprobe aus der fertigen Transaktion
    let tx = crate::claim::parse_tx(&raw)?;
    let o = tx.outputs.first().ok_or("Transaktion ohne Ausgabe")?;
    let cs = crate::claim::parse_claim_script(&o.script)?;
    let new_info = crate::claim::decode_value(&cs.value)?;
    let (prev, pvout) = tx.inputs.first().ok_or("Transaktion ohne Eingabe")?;
    let (Some(sig2), Some(cid)) = (new_info.signature.clone(), new_info.channel_id.clone()) else { return Err("Claim ist nicht signiert".into()) };
    let sig2: [u8; 64] = sig2.try_into().map_err(|_| "Signatur hat nicht 64 Byte".to_string())?;
    let digest2 = crate::publish::signing_digest_outpoint(prev, *pvout, &chash, &cs.value[85..]);
    let mut cid_script = cs.claim_id.ok_or("Update ohne Claim-ID")?;
    cid_script.reverse();
    let ok = cs.kind == crate::claim::ScriptKind::Update
        && cs.name == c.name
        && crate::claim::to_hex(&cid_script) == c.claim_id
        && o.value == c.coin.value
        && *prev == crate::tx::txid_bytes(&c.coin.txid)?
        && *pvout == c.coin.vout
        && new_info.kind == "stream"
        && cid == rec.claim_id
        && new_info.sd_hash == info.sd_hash
        && new_info.file_hash == info.file_hash
        && new_info.media_type == info.media_type
        && new_info.release_time == info.release_time
        && new_info.title == req.title.trim()
        && new_info.description == req.description
        && crate::lbrykeys::ecdsa_verify_compact(&ck_pub, &digest2, &sig2);
    if !ok {
        return Err("interne Prüfung der Änderung fehlgeschlagen".into());
    }
    Ok((raw, d, c.clone()))
}

pub fn update_send(pw: &str, txid: &str, vout: u32, req: &EditReq, expect_fee: u64) -> Result<String, String> {
    {
        let mut s = st();
        if s.sending {
            return Err("Es läuft schon eine Zahlung".into());
        }
        s.sending = true;
    }
    let res = update_send_inner(pw, txid, vout, req, expect_fee);
    st().sending = false;
    res
}

fn update_send_inner(pw: &str, txid: &str, vout: u32, req: &EditReq, expect_fee: u64) -> Result<String, String> {
    let phrase = check_password(pw)?;
    let out = (|| {
        let acct = Account::from_phrase(&phrase)?;
        let xpub = acct.xpub();
        if st().sealed.as_ref().map(|x| x.xpub != xpub).unwrap_or(true) {
            return Err("Tresor und Schlüssel passen nicht zusammen".to_string());
        }
        let (ctx, _, claims) = crate::hub::spend_scan_all(&xpub)?;
        let (raw, d, c) = update_build_signed(&acct, &ctx, &claims, &read_channels(), txid, vout, req, expect_fee)?;
        let new_txid = crate::hub::broadcast(&raw)?;
        let label = format!("Geändert {}#{}", c.name, &c.claim_id[..8]);
        let line = format!("{}\t{}\t{}\t{}\t{}\n", now_secs(), new_txid, label, 0, d.fee);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(sent_file()) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
        println!("wallet: {label} (Gebühr {}) tx {}", d.fee, new_txid);
        Ok(format!("{{\"ok\":true,\"txid\":{}}}", json_str(&new_txid)))
    })();
    vault::wipe_string(phrase);
    out
}

// ------------------------------------------------------------------ Kanal ändern (Profilbild, Banner, Titel, Beschreibung, Website, E-Mail, Tags)
pub struct ChanEditReq<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub thumb: &'a str,
    pub cover: &'a str,
    pub website: &'a str,
    pub email: &'a str,
    pub tags: &'a str,
}

/// Neuer Wert (Version 0 + Protobuf, ein Kanal-Claim ist nicht signiert) und Entwurf. Der Einsatz bleibt gleich.
pub(crate) fn chan_update_plan(ctx: &crate::hub::SpendContext, claim: &crate::hub::ClaimCoin, req: &ChanEditReq, chans: &[ChanRec]) -> Result<(crate::tx::Draft, Vec<u8>, crate::claim::ClaimInfo), String> {
    let info = crate::claim::decode_value(&claim.value).map_err(|_| "Kanal nicht lesbar".to_string())?;
    if info.kind != "channel" {
        return Err("Das ist kein Kanal".into());
    }
    if !chans.iter().any(|c| c.claim_id == claim.claim_id) {
        return Err("Dieser Kanal gehört nicht zu dieser Wallet".into());
    }
    if claim.value.first() != Some(&0) {
        return Err("Dieser Kanal-Claim hat ein unbekanntes Format".into());
    }
    let meta = crate::publish::ChanMeta { title: req.title, description: req.description, thumbnail_url: req.thumb, cover_url: req.cover, website_url: req.website, email: req.email, tags: crate::publish::parse_tags(req.tags) };
    let msg = crate::publish::channel_edit_message(&claim.value[1..], &meta)?;
    let mut value = vec![0u8];
    value.extend_from_slice(&msg);
    let d = plan_draft(ctx, claim, value.len())?;
    Ok((d, value, info))
}

pub fn chan_update_preview(claim_id: &str, req: &ChanEditReq) -> Result<String, String> {
    let xpub = xpub_of_wallet()?;
    let (ctx, _, claims) = crate::hub::spend_scan_all(&xpub)?;
    let c = claims.iter().find(|c| c.claim_id == claim_id).ok_or("Dieser Kanal ist (noch) nicht bestätigt oder gehört nicht zur Wallet")?;
    let (d, _, _) = chan_update_plan(&ctx, c, req, &read_channels())?;
    Ok(format!(
        "{{\"ok\":true,\"name\":{},\"claim_id\":{},\"bid\":{},\"fee\":{},\"change\":{},\"inputs\":{},\"rate\":{},\"fee_source\":{},\"server\":{}}}",
        json_str(&c.name), json_str(&c.claim_id), d.amount, d.fee, d.change, d.coins.len(), ctx.rate, json_str(ctx.fee_source), json_str(&ctx.server)
    ))
}

pub(crate) fn chan_update_build_signed(acct: &Account, ctx: &crate::hub::SpendContext, claims: &[crate::hub::ClaimCoin], chans: &[ChanRec], claim_id: &str, req: &ChanEditReq, expect_fee: u64) -> Result<(Vec<u8>, crate::tx::Draft, crate::hub::ClaimCoin), String> {
    let c = claims.iter().find(|c| c.claim_id == claim_id).ok_or("Dieser Kanal ist (noch) nicht bestätigt oder gehört nicht zur Wallet")?;
    let (mut d, value, info) = chan_update_plan(ctx, c, req, chans)?;
    if d.fee != expect_fee {
        return Err("Die Gebühr hat sich seit der Vorschau geändert. Bitte neu prüfen.".into());
    }
    let script = crate::channel::update_script(&c.name, &c.claim_id, &value, &ctx.change_script)?;
    if script.len() != d.to_script.len() {
        return Err("interne Längenprüfung fehlgeschlagen".into());
    }
    d.to_script = script;
    let keyfn = |chain: u32, index: u32| {
        let k = acct.key(chain, index)?;
        Ok((k.private.ok_or("kein privater Schlüssel")?, k.public))
    };
    let raw = d.sign_claims(&keyfn)?;
    // Gegenprobe aus der fertigen Transaktion
    let tx = crate::claim::parse_tx(&raw)?;
    let o = tx.outputs.first().ok_or("Transaktion ohne Ausgabe")?;
    let cs = crate::claim::parse_claim_script(&o.script)?;
    let new_info = crate::claim::decode_value(&cs.value)?;
    let (prev, pvout) = tx.inputs.first().ok_or("Transaktion ohne Eingabe")?;
    let mut cid_script = cs.claim_id.clone().ok_or("Update ohne Claim-ID")?;
    cid_script.reverse();
    let ok = cs.kind == crate::claim::ScriptKind::Update
        && cs.name == c.name
        && crate::claim::to_hex(&cid_script) == c.claim_id
        && o.value == c.coin.value
        && *prev == crate::tx::txid_bytes(&c.coin.txid)?
        && *pvout == c.coin.vout
        && new_info.kind == "channel"
        && new_info.public_key == info.public_key
        && new_info.public_key.is_some()
        && cs.value == value;
    if !ok {
        return Err("interne Prüfung der Änderung fehlgeschlagen".into());
    }
    Ok((raw, d, c.clone()))
}

pub fn chan_update_send(pw: &str, claim_id: &str, req: &ChanEditReq, expect_fee: u64) -> Result<String, String> {
    {
        let mut s = st();
        if s.sending {
            return Err("Es läuft schon eine Zahlung".into());
        }
        s.sending = true;
    }
    let res = chan_update_send_inner(pw, claim_id, req, expect_fee);
    st().sending = false;
    res
}

fn chan_update_send_inner(pw: &str, claim_id: &str, req: &ChanEditReq, expect_fee: u64) -> Result<String, String> {
    let phrase = check_password(pw)?;
    let out = (|| {
        let acct = Account::from_phrase(&phrase)?;
        let xpub = acct.xpub();
        if st().sealed.as_ref().map(|x| x.xpub != xpub).unwrap_or(true) {
            return Err("Tresor und Schlüssel passen nicht zusammen".to_string());
        }
        let (ctx, _, claims) = crate::hub::spend_scan_all(&xpub)?;
        let (raw, d, c) = chan_update_build_signed(&acct, &ctx, &claims, &read_channels(), claim_id, req, expect_fee)?;
        let new_txid = crate::hub::broadcast(&raw)?;
        let label = format!("Kanal geändert {}#{}", c.name, &c.claim_id[..8]);
        let line = format!("{}\t{}\t{}\t{}\t{}\n", now_secs(), new_txid, label, 0, d.fee);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(sent_file()) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
        println!("wallet: {label} (Gebühr {}) tx {}", d.fee, new_txid);
        Ok(format!("{{\"ok\":true,\"txid\":{}}}", json_str(&new_txid)))
    })();
    vault::wipe_string(phrase);
    out
}

// ------------------------------------------------------------------ Veröffentlichen
fn published_file() -> String {
    format!("{}.published", file())
}

/// SD-Hashes aller Streams, die dieser Node veröffentlicht hat (für den Meldeumfang des Seeders).
pub fn published_sd_hashes() -> Vec<String> {
    std::fs::read_to_string(published_file())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split('\t').nth(5).map(|h| h.trim().to_ascii_lowercase()))
        .filter(|h| h.len() == 96)
        .collect()
}

/// Meine veröffentlichten Streams (nur Verlauf).
pub fn published_json() -> String {
    let items: Vec<String> = std::fs::read_to_string(published_file())
        .unwrap_or_default()
        .lines()
        .rev()
        .take(50)
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f.len() == 6).then(|| format!("{{\"time\":{},\"name\":{},\"channel\":{},\"txid\":{},\"claim_id\":{},\"sd_hash\":{}}}", f[0].parse::<u64>().unwrap_or(0), json_str(f[1]), json_str(f[2]), json_str(f[3]), json_str(f[4]), json_str(f[5])))
        })
        .collect();
    format!("{{\"ok\":true,\"published\":[{}]}}", items.join(","))
}

fn already_published(sd_hash: &str) -> bool {
    std::fs::read_to_string(published_file()).unwrap_or_default().lines().any(|l| l.split('\t').nth(5) == Some(sd_hash))
}

pub struct PubReq<'a> {
    pub sd_hash: &'a str,
    pub channel: &'a str,
    pub name: &'a str,
    pub title: &'a str,
    pub desc: &'a str,
    pub thumb: &'a str,
    pub tags: &'a str,
    pub bid: &'a str,
    /// Wunschzeitpunkt (Unix-Sekunden) für eine Premiere; 0 = sofort. Höchstens 7 Tage voraus.
    pub release: u64,
    /// Ursprüngliches Datum eines anderswo schon veröffentlichten Videos (Unix-Sekunden); 0 = keins.
    pub original: u64,
    /// Sprache, Lizenz, Autor, Video-Maße (alles optional)
    pub extra: crate::publish::Extra,
}

pub(crate) fn channel_rec(name: &str) -> Result<ChanRec, String> {
    let full = crate::channel::channel_name(name)?;
    read_channels().into_iter().rev().find(|c| c.name == full).ok_or_else(|| format!("Kanal {full} ist in dieser Wallet nicht angelegt"))
}

/// Der Kanal muss im Netz stehen (bestätigt) und denselben Schlüssel tragen wie der aus der Wallet.
pub(crate) fn check_channel_on_chain(rec: &ChanRec) -> Result<(), String> {
    let a = crate::hub::resolve(&format!("{}#{}", rec.name, rec.claim_id))?;
    let r = a.items.first().ok_or("Der Kanal ist im Netz noch nicht zu sehen. Bitte warte, bis die Anlege-Transaktion bestätigt ist (ca. 5 Minuten).")?;
    if r.height == 0 {
        return Err("Die Kanal-Transaktion ist noch nicht bestätigt".into());
    }
    if r.info.kind != "channel" || r.info.public_key.as_deref().and_then(crate::claim::channel_key_compressed).map(|k| crate::claim::to_hex(&k)).as_deref() != Some(rec.pubkey.as_str()) {
        return Err("Der Kanal im Netz passt nicht zu deinem Schlüssel".into());
    }
    Ok(())
}

/// Ein ursprüngliches Datum liegt nie in der Zukunft und nie vor dem Start von YouTube (14.02.2005).
fn original_date(t: u64, now: u64) -> Result<u64, String> {
    if !(1_108_339_200..=now).contains(&t) {
        return Err("Das ursprüngliche Datum ist ungültig".into());
    }
    Ok(t)
}

/// Veröffentlichungszeit: sofort, ein ursprüngliches Datum oder eine Premiere, die höchstens eine Woche in der Zukunft liegt.
fn release_at(p: &PubReq) -> Result<u64, String> {
    let now = now_secs();
    if p.original > 0 {
        return original_date(p.original, now);
    }
    if p.release == 0 {
        return Ok(now);
    }
    if p.release + 300 < now {
        return Err("Das Datum der Premiere liegt in der Vergangenheit".into());
    }
    if p.release > now + crate::hub::FUTURE_SLACK {
        return Err("Eine Premiere darf höchstens 7 Tage im Voraus angekündigt werden".into());
    }
    Ok(p.release.max(now))
}

fn pub_message(p: &PubReq, prep: &crate::upload_run::Prepared, release: u64) -> Result<(String, Vec<u8>), String> {
    if release > now_secs() + crate::hub::FUTURE_SLACK {
        return Err("Das Veröffentlichungsdatum darf höchstens eine Woche in der Zukunft liegen".into());
    }
    let name = crate::publish::stream_name(p.name)?;
    let fh = crate::claim::from_hex(&prep.file_hash)?;
    let sh = crate::claim::from_hex(&prep.sd_hash)?;
    let tags = crate::publish::parse_tags(p.tags);
    let m = crate::publish::stream_message_ex(
        &crate::publish::Source { file_hash: &fh, sd_hash: &sh, file_name: &prep.name, size: prep.size, media_type: &prep.media_type },
        &crate::publish::Meta { title: p.title, description: p.desc, thumbnail_url: p.thumb, tags },
        release,
        &p.extra,
    )?;
    Ok((name, m))
}

pub(crate) fn pub_draft(ctx: &crate::hub::SpendContext, name: &str, message: &[u8], bid: u64) -> Result<crate::tx::Draft, String> {
    let placeholder = vec![0u8; crate::publish::signed_len(message)];
    let script = crate::channel::claim_name_script(name, &placeholder, &ctx.change_script);
    let extra = (script.len() as u64).saturating_sub(25) + 2;
    let d = crate::tx::plan_extra(&ctx.coins, script, Some(bid), ctx.rate, ctx.change_script.clone(), extra)?;
    d.check()?;
    Ok(d)
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Prüfungen und Vorschau (ohne Passwort).
pub fn publish_preview(p: &PubReq) -> Result<String, String> {
    let xpub = {
        let s = st();
        s.sealed.as_ref().map(|x| x.xpub.clone()).ok_or("Es gibt noch kein Wallet")?
    };
    let prep = crate::upload_run::find_prepared(p.sd_hash)?;
    if already_published(p.sd_hash) {
        return Err("Dieser Stream ist schon veröffentlicht".into());
    }
    let bid = parse_bid(p.bid)?;
    let rec = channel_rec(p.channel)?;
    let (name, msg) = pub_message(p, &prep, release_at(p)?)?;
    check_channel_on_chain(&rec)?;
    if !crate::hub::resolve(&format!("{}/{}", rec.name, name))?.items.is_empty() {
        return Err(format!("Unter {} gibt es schon einen Eintrag mit dem Namen {}", rec.name, name));
    }
    let ctx = crate::hub::spend_context(&xpub)?;
    let d = pub_draft(&ctx, &name, &msg, bid)?;
    Ok(format!(
        "{{\"ok\":true,\"url\":{},\"bid\":{},\"fee\":{},\"change\":{},\"inputs\":{},\"rate\":{},\"fee_source\":{},\"server\":{},\"size\":{},\"media_type\":{}}}",
        json_str(&format!("lbry://{}/{}", rec.name, name)),
        d.amount,
        d.fee,
        d.change,
        d.coins.len(),
        ctx.rate,
        json_str(ctx.fee_source),
        json_str(&ctx.server),
        prep.size,
        json_str(&prep.media_type)
    ))
}

/// Baut, signiert (Kanal und Eingaben) und prüft die Transaktion selbst nach.
pub(crate) fn publish_build_signed(acct: &Account, ctx: &crate::hub::SpendContext, rec: &ChanRec, name: &str, message: &[u8], bid: u64, expect_bid: u64, expect_fee: u64) -> Result<(Vec<u8>, crate::tx::Draft), String> {
    publish_build_signed_k(acct, ctx, rec, name, message, bid, expect_bid, expect_fee, "stream")
}

/// Wie `publish_build_signed`; `kind` ist die Art, die die Gegenprobe im fertigen Claim erwartet ("stream" oder "collection").
pub(crate) fn publish_build_signed_k(acct: &Account, ctx: &crate::hub::SpendContext, rec: &ChanRec, name: &str, message: &[u8], bid: u64, expect_bid: u64, expect_fee: u64, kind: &str) -> Result<(Vec<u8>, crate::tx::Draft), String> {
    let (ck_priv, ck_pub) = chan_key(acct, rec)?;
    let mut d = pub_draft(ctx, name, message, bid)?;
    if d.amount != expect_bid || d.fee != expect_fee {
        return Err("Die Transaktion hat sich seit der Vorschau geändert (Guthaben oder Gebühr). Bitte neu prüfen.".into());
    }
    let first = crate::tx::txid_bytes(&d.coins.first().ok_or("keine Eingabe")?.txid)?;
    let first_vout = d.coins.first().ok_or("keine Eingabe")?.vout;
    let mut chash = crate::claim::from_hex(&rec.claim_id)?;
    chash.reverse();
    let chash: [u8; 20] = chash.try_into().map_err(|_| "Kanal-ID hat nicht 20 Byte".to_string())?;
    let digest = crate::publish::signing_digest_outpoint(&first, first_vout, &chash, message);
    let sig = crate::lbrykeys::ecdsa_sign_compact(&ck_priv, &digest)?;
    if !crate::lbrykeys::ecdsa_verify_compact(&ck_pub, &digest, &sig) {
        return Err("Signaturprüfung fehlgeschlagen".into());
    }
    let value = crate::publish::signed_value(&chash, &sig, message);
    let script = crate::channel::claim_name_script(name, &value, &ctx.change_script);
    if script.len() != d.to_script.len() {
        return Err("interne Längenprüfung fehlgeschlagen".into());
    }
    d.to_script = script;
    let keyfn = |chain: u32, index: u32| {
        let k = acct.key(chain, index)?;
        Ok((k.private.ok_or("kein privater Schlüssel")?, k.public))
    };
    let raw = d.sign(&keyfn)?;
    // Gegenprobe aus der fertigen Transaktion
    let tx = crate::claim::parse_tx(&raw)?;
    let o = tx.outputs.first().ok_or("Transaktion ohne Ausgabe")?;
    let cs = crate::claim::parse_claim_script(&o.script)?;
    let info = crate::claim::decode_value(&cs.value)?;
    let (prev, pvout) = tx.inputs.first().ok_or("Transaktion ohne Eingabe")?;
    let (Some(sig2), Some(cid)) = (info.signature.clone(), info.channel_id.clone()) else { return Err("Claim ist nicht signiert".into()) };
    let sig2: [u8; 64] = sig2.try_into().map_err(|_| "Signatur hat nicht 64 Byte".to_string())?;
    let digest2 = crate::publish::signing_digest_outpoint(prev, *pvout, &chash, &cs.value[85..]);
    if cs.kind != crate::claim::ScriptKind::Claim || cs.name != name || o.value != bid || info.kind != kind || cid != rec.claim_id || !crate::lbrykeys::ecdsa_verify_compact(&ck_pub, &digest2, &sig2) {
        return Err("interne Prüfung der Veröffentlichung fehlgeschlagen".into());
    }
    Ok((raw, d))
}

/// Veröffentlichen. Verlangt das Passwort bei jedem Aufruf.
pub fn publish_create(pw: &str, p: &PubReq, expect_bid: u64, expect_fee: u64) -> Result<String, String> {
    {
        let mut s = st();
        if s.sending {
            return Err("Es läuft schon eine Zahlung".into());
        }
        s.sending = true;
    }
    let res = publish_create_inner(pw, p, expect_bid, expect_fee);
    st().sending = false;
    res
}

fn publish_create_inner(pw: &str, p: &PubReq, expect_bid: u64, expect_fee: u64) -> Result<String, String> {
    let prep = crate::upload_run::find_prepared(p.sd_hash)?;
    if already_published(p.sd_hash) {
        return Err("Dieser Stream ist schon veröffentlicht".into());
    }
    let bid = parse_bid(p.bid)?;
    let rec = channel_rec(p.channel)?;
    let (name, msg) = pub_message(p, &prep, release_at(p)?)?;
    let phrase = check_password(pw)?;
    let out = (|| {
        let acct = Account::from_phrase(&phrase)?;
        let xpub = acct.xpub();
        if st().sealed.as_ref().map(|x| x.xpub != xpub).unwrap_or(true) {
            return Err("Tresor und Schlüssel passen nicht zusammen".to_string());
        }
        check_channel_on_chain(&rec)?;
        let ctx = crate::hub::spend_context(&xpub)?;
        let (raw, d) = publish_build_signed(&acct, &ctx, &rec, &name, &msg, bid, expect_bid, expect_fee)?;
        let txid = crate::hub::broadcast(&raw)?;
        let claim_id = crate::claim::claim_id_hex(&crate::tx::txid_bytes(&txid)?, 0);
        let line = format!("{}\t{}\t{}\t{}\t{}\t{}\n", now_secs(), name, rec.name, txid, claim_id, prep.sd_hash);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(published_file()) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
        println!("wallet: veröffentlicht {}/{} (Einsatz {} Dewies, Gebühr {}) tx {}", rec.name, name, d.amount, d.fee, txid);
        Ok(format!("{{\"ok\":true,\"txid\":{},\"claim_id\":{},\"url\":{}}}", json_str(&txid), json_str(&claim_id), json_str(&format!("lbry://{}/{}", rec.name, name))))
    })();
    vault::wipe_string(phrase);
    out
}

// ------------------------------------------------------------------ Playlists (öffentliche Sammlungen auf der Chain)
pub struct PlReq<'a> {
    pub channel: &'a str,
    pub name: &'a str,
    pub title: &'a str,
    pub desc: &'a str,
    pub thumb: &'a str,
    pub tags: &'a str,
    pub bid: &'a str,
    /// Claim-IDs in der Reihenfolge der Playlist (eigene und fremde Videos gemischt)
    pub ids: Vec<String>,
}

fn pl_message(p: &PlReq) -> Result<(String, Vec<u8>), String> {
    let name = crate::publish::stream_name(p.name)?;
    let ids: Vec<String> = p.ids.iter().map(|i| i.trim().to_lowercase()).collect();
    let m = crate::publish::collection_message(&ids, &crate::publish::Meta { title: p.title, description: p.desc, thumbnail_url: p.thumb, tags: crate::publish::parse_tags(p.tags) })?;
    // Gegenprobe: Der gebaute Wert muss sich als Sammlung mit genau diesen Einträgen lesen lassen.
    let mut v = vec![0u8];
    v.extend_from_slice(&m);
    let i = crate::claim::decode_value(&v)?;
    if i.kind != "collection" || i.collection_ids != ids {
        return Err("interne Prüfung der Playlist fehlgeschlagen".into());
    }
    Ok((name, m))
}

/// Jeder Eintrag muss ein vorhandener Claim sein (kein Kanal). Fremde Videos sind erlaubt.
fn pl_check_items(ids: &[String]) -> Result<(), String> {
    let mut found = std::collections::HashSet::new();
    for part in ids.chunks(30) {
        let a = crate::hub::by_ids(part)?;
        for r in a.items.iter() {
            if r.info.kind != "channel" {
                found.insert(r.claim_id.clone());
            }
        }
    }
    let missing = ids.iter().filter(|i| !found.contains(&i.trim().to_lowercase())).count();
    if missing > 0 {
        return Err(format!("{missing} Einträge gibt es auf der Chain nicht (oder es sind Kanäle). Entferne sie aus der Liste."));
    }
    Ok(())
}

/// Vorschau (ohne Passwort): Prüfungen, Einsatz und Gebühr.
pub fn playlist_preview(p: &PlReq) -> Result<String, String> {
    let xpub = {
        let s = st();
        s.sealed.as_ref().map(|x| x.xpub.clone()).ok_or("Es gibt noch kein Wallet")?
    };
    let bid = parse_bid(p.bid)?;
    let rec = channel_rec(p.channel)?;
    let (name, msg) = pl_message(p)?;
    check_channel_on_chain(&rec)?;
    if !crate::hub::resolve(&format!("{}/{}", rec.name, name))?.items.is_empty() {
        return Err(format!("Unter {} gibt es schon einen Eintrag mit dem Namen {}", rec.name, name));
    }
    pl_check_items(&p.ids)?;
    let ctx = crate::hub::spend_context(&xpub)?;
    let d = pub_draft(&ctx, &name, &msg, bid)?;
    Ok(format!(
        "{{\"ok\":true,\"url\":{},\"bid\":{},\"fee\":{},\"change\":{},\"inputs\":{},\"rate\":{},\"fee_source\":{},\"server\":{},\"count\":{}}}",
        json_str(&format!("lbry://{}/{}", rec.name, name)),
        d.amount,
        d.fee,
        d.change,
        d.coins.len(),
        ctx.rate,
        json_str(ctx.fee_source),
        json_str(&ctx.server),
        p.ids.len()
    ))
}

/// Playlist veröffentlichen. Verlangt das Passwort bei jedem Aufruf.
pub fn playlist_create(pw: &str, p: &PlReq, expect_bid: u64, expect_fee: u64) -> Result<String, String> {
    {
        let mut s = st();
        if s.sending {
            return Err("Es läuft schon eine Zahlung".into());
        }
        s.sending = true;
    }
    let res = playlist_create_inner(pw, p, expect_bid, expect_fee);
    st().sending = false;
    res
}

fn playlist_create_inner(pw: &str, p: &PlReq, expect_bid: u64, expect_fee: u64) -> Result<String, String> {
    let bid = parse_bid(p.bid)?;
    let rec = channel_rec(p.channel)?;
    let (name, msg) = pl_message(p)?;
    pl_check_items(&p.ids)?;
    let phrase = check_password(pw)?;
    let out = (|| {
        let acct = Account::from_phrase(&phrase)?;
        let xpub = acct.xpub();
        if st().sealed.as_ref().map(|x| x.xpub != xpub).unwrap_or(true) {
            return Err("Tresor und Schlüssel passen nicht zusammen".to_string());
        }
        check_channel_on_chain(&rec)?;
        let ctx = crate::hub::spend_context(&xpub)?;
        let (raw, d) = publish_build_signed_k(&acct, &ctx, &rec, &name, &msg, bid, expect_bid, expect_fee, "collection")?;
        let txid = crate::hub::broadcast(&raw)?;
        let claim_id = crate::claim::claim_id_hex(&crate::tx::txid_bytes(&txid)?, 0);
        println!("wallet: Playlist veröffentlicht {}/{} mit {} Einträgen (Einsatz {} Dewies, Gebühr {}) tx {}", rec.name, name, p.ids.len(), d.amount, d.fee, txid);
        Ok(format!("{{\"ok\":true,\"txid\":{},\"claim_id\":{},\"url\":{}}}", json_str(&txid), json_str(&claim_id), json_str(&format!("lbry://{}/{}", rec.name, name))))
    })();
    vault::wipe_string(phrase);
    out
}

// ------------------------------------------------------------------ Kanal-Signaturen (Kommentare, Likes)
/// Signiert `data` mit dem Schlüssel des Kanals (wie `channel_sign` im lbry-sdk).
pub(crate) fn sign_with(acct: &Account, rec: &ChanRec, data: &[u8], ts: &str) -> Result<crate::comments::Signed, String> {
    let (ck_priv, ck_pub) = chan_key(acct, rec)?;
    let mut chash = crate::claim::from_hex(&rec.claim_id)?;
    chash.reverse();
    let chash: [u8; 20] = chash.try_into().map_err(|_| "Kanal-ID hat nicht 20 Byte".to_string())?;
    let digest = crate::comments::sign_digest(ts, &chash, data);
    let sig = crate::lbrykeys::ecdsa_sign_compact(&ck_priv, &digest)?;
    if !crate::lbrykeys::ecdsa_verify_compact(&ck_pub, &digest, &sig) {
        return Err("Signaturprüfung fehlgeschlagen".into());
    }
    Ok(crate::comments::Signed { channel_id: rec.claim_id.clone(), channel_name: rec.name.clone(), signature: crate::claim::to_hex(&sig), ts: ts.to_string() })
}

/// Signiert mit einem Kanal dieser Wallet. Das Wallet muss entsperrt sein (es wird kein Geld bewegt).
pub fn sign_data(channel: &str, data: &[u8]) -> Result<crate::comments::Signed, String> {
    let rec = channel_rec(channel)?;
    let phrase = {
        let mut s = st();
        expire(&mut s);
        s.unlocked.as_ref().map(|(p, _)| p.clone())
    }
    .ok_or("Das Wallet ist gesperrt. Entsperre es im Tab Wallet, dann geht Kommentieren.")?;
    let r = Account::from_phrase(&phrase).and_then(|a| sign_with(&a, &rec, data, &now_secs().to_string()));
    vault::wipe_string(phrase);
    r
}

/// Belegt den Zahlungsplatz (es läuft immer nur eine Zahlung).
pub(crate) fn begin_send() -> Result<(), String> {
    let mut s = st();
    if s.sending {
        return Err("Es läuft schon eine Zahlung".into());
    }
    s.sending = true;
    Ok(())
}

pub(crate) fn end_send() {
    st().sending = false;
}

pub(crate) fn sent_note(txid: &str, label: &str, amount: u64, fee: u64) {
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(sent_file()) {
        use std::io::Write;
        let _ = f.write_all(format!("{}\t{txid}\t{label}\t{amount}\t{fee}\n", now_secs()).as_bytes());
    }
}

fn sent_file() -> String {
    format!("{}.sent", file())
}

/// Gesendete Zahlungen (nur Verlauf, keine Geheimnisse).
pub fn sent_json() -> String {
    let text = std::fs::read_to_string(sent_file()).unwrap_or_default();
    let items: Vec<String> = text
        .lines()
        .rev()
        .take(50)
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f.len() == 5).then(|| format!("{{\"time\":{},\"txid\":{},\"to\":{},\"amount\":{},\"fee\":{}}}", f[0].parse::<u64>().unwrap_or(0), json_str(f[1]), json_str(f[2]), f[3].parse::<u64>().unwrap_or(0), f[4].parse::<u64>().unwrap_or(0)))
        })
        .collect();
    format!("{{\"ok\":true,\"sent\":[{}]}}", items.join(","))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn urspruengliches_datum() {
        let now = 1_800_000_000;
        assert_eq!(original_date(1_614_859_200, now), Ok(1_614_859_200));
        assert_eq!(original_date(now, now), Ok(now));
        assert!(original_date(now + 1, now).is_err());
        assert!(original_date(1_000_000_000, now).is_err());
        let r = |release, original| release_at(&PubReq { sd_hash: "", channel: "", name: "", title: "", desc: "", thumb: "", tags: "", bid: "", release, original, extra: Default::default() });
        assert_eq!(r(0, 1_614_859_200), Ok(1_614_859_200));
        // Ohne Angabe bleibt alles beim Alten: jetzt, und Premieren nie in der Vergangenheit
        assert!(r(0, 0).unwrap() + 5 > now_secs());
        assert!(r(1_614_859_200, 0).is_err());
    }

    #[test]
    fn anlegen_sperren_entsperren() {
        let dir = std::env::temp_dir().join(format!("wallet-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("v.txt");
        std::env::set_var("LBRY_WALLET_FILE", path.to_str().unwrap());
        // vor dem Anlegen
        let j = state_json();
        assert!(j.contains("\"exists\":false") && j.contains("\"unlocked\":false"), "{j}");
        assert!(create("kurz").is_err());
        let phrase = create_with_rounds("ein sicheres passwort", 2000).unwrap();
        assert_eq!(phrase.split(' ').count(), 12);
        // Datei: kein Klartext, nur für den Besitzer lesbar
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains(&phrase));
        assert!(!text.contains("ein sicheres passwort"));
        assert!(text.contains("xpub="));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        }
        // zweites Anlegen wird verweigert, Wallet bleibt gesperrt
        assert!(create_with_rounds("noch ein passwort!", 2000).is_err());
        let j = state_json();
        assert!(j.contains("\"exists\":true") && j.contains("\"unlocked\":false"), "{j}");
        // das xpub stimmt zu den Wörtern
        let want = Account::from_phrase(&phrase).unwrap().xpub();
        assert!(j.contains(&want), "{j}");
        // falsches Passwort: Fehler und Wartezeit
        let e = unlock("falsches passwort!").err().unwrap();
        assert!(e.contains("falsches Passwort"), "{e}");
        let e2 = unlock("ein sicheres passwort").err().unwrap();
        assert!(e2.contains("Zu viele Fehlversuche"), "{e2}");
        // Wartezeit zurücksetzen (Test) und richtig entsperren
        st().blocked_until = None;
        unlock("ein sicheres passwort").unwrap();
        assert!(state_json().contains("\"unlocked\":true"));
        assert_eq!(reveal("ein sicheres passwort").unwrap(), phrase);
        lock();
        assert!(state_json().contains("\"unlocked\":false"));
        // Passwort ändern
        assert!(change_password_with_rounds("ein sicheres passwort", "kurz", 2000).is_err());
        assert!(change_password_with_rounds("ein sicheres passwort", "ein sicheres passwort", 2000).is_err());
        st().blocked_until = None;
        assert!(change_password_with_rounds("falsches passwort!!", "neues sicheres pw!!", 2000).is_err());
        st().blocked_until = None;
        change_password_with_rounds("ein sicheres passwort", "neues sicheres pw!!", 2000).unwrap();
        let text2 = std::fs::read_to_string(&path).unwrap();
        assert!(!text2.contains(&phrase) && text2 != text);
        st().blocked_until = None;
        assert!(unlock("ein sicheres passwort").is_err());
        st().blocked_until = None;
        assert_eq!(reveal("neues sicheres pw!!").unwrap(), phrase);
        assert!(state_json().contains(&want));
        // Passwort vergessen: fremde Wörter ändern nichts, die eigenen setzen ein neues Passwort, die alte Datei bleibt als Kopie
        let before = std::fs::read_to_string(&path).unwrap();
        let foreign = vault::generate_mnemonic().unwrap();
        assert!(reset_password_with_rounds("vergessen, neues pw", &foreign, "", 2000).unwrap_err().contains("gehören nicht"));
        assert!(reset_password_with_rounds("vergessen, neues pw", "nur drei wörter", "", 2000).is_err());
        assert!(reset_password_with_rounds("kurz", &phrase, "", 2000).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
        let copies = || std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().starts_with("v.txt.alt-")).map(|e| e.path()).collect::<Vec<_>>();
        assert!(copies().is_empty());
        unlock("neues sicheres pw!!").unwrap();
        st().fails = 3;
        st().blocked_until = Some(Instant::now() + Duration::from_secs(60));
        reset_password_with_rounds("vergessen, neues pw", &format!("  {}  ", phrase.to_uppercase()), "", 2000).unwrap();
        assert!(state_json().contains("\"unlocked\":false") && state_json().contains(&want), "danach gesperrt, gleiches Konto");
        assert_eq!(copies().len(), 1);
        assert_eq!(std::fs::read_to_string(&copies()[0]).unwrap(), before);
        assert_eq!(reveal("vergessen, neues pw").unwrap(), phrase);
        assert!(reveal("neues sicheres pw!!").is_err());
        st().blocked_until = None;
        change_password_with_rounds("vergessen, neues pw", "neues sicheres pw!!", 2000).unwrap();
        // Wallet entfernen und eine alte, verschlüsselte Datei samt alten Kanal-Schlüsseln übernehmen
        st().blocked_until = None;
        remove("neues sicheres pw!!").unwrap();
        let old = crate::chankeys::tests::wallet_json(true);
        assert!(restore_with_rounds("drittes passwort!!", &old, "", 2000).is_err());
        assert!(restore_with_rounds("drittes passwort!!", &old, "falsch", 2000).is_err());
        assert!(!path.exists() && !std::path::Path::new(&chankeys_file()).exists(), "nach einem Fehler darf nichts liegen bleiben");
        let notes = restore_with_rounds("drittes passwort!!", &old, "password", 2000).unwrap();
        assert!(notes.iter().any(|n| n.starts_with("1 Kanal-Schlüssel")), "{notes:?}");
        assert!(restore_with_rounds("drittes passwort!!", &old, "password", 2000).is_err(), "nie überschreiben");
        let text = std::fs::read_to_string(chankeys_file()).unwrap();
        let known = crate::chankeys::known(&text);
        assert_eq!(known.len(), 2);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(chankeys_file()).unwrap().permissions().mode() & 0o777, 0o600);
        }
        let acct = Account::from_phrase(&reveal("drittes passwort!!").unwrap()).unwrap();
        let keys = crate::chankeys::read_keys_only(&old).unwrap().keys;
        assert_eq!(store_keys(&acct, &keys).unwrap(), 0, "doppelt einlesen ändert nichts");
        assert_eq!(std::fs::read_to_string(chankeys_file()).unwrap(), text);
        // mit dem alten Schlüssel signieren (Kommentar und Veröffentlichung)
        let rec = ChanRec { time: 0, name: "@alt".into(), index: OLD_KEY, txid: "55".repeat(32), claim_id: "66".repeat(20), pubkey: known[0].clone(), bid: 1 };
        let s = sign_with(&acct, &rec, b"Hallo", "1760000000").unwrap();
        let mut ch = [0x66u8; 20];
        ch.reverse();
        let sig: [u8; 64] = crate::claim::from_hex(&s.signature).unwrap().try_into().unwrap();
        let p: [u8; 33] = crate::claim::from_hex(&known[0]).unwrap().try_into().unwrap();
        assert!(crate::lbrykeys::ecdsa_verify_compact(&p, &crate::comments::sign_digest("1760000000", &ch, b"Hallo"), &sig));
        let k = acct.key(0, 0).unwrap();
        let cs = crate::lbrykeys::script_for_public(&k.public);
        let ctx = crate::hub::SpendContext {
            server: "x".into(),
            coins: vec![crate::tx::Coin { txid: "44".repeat(32), vout: 0, value: 2 * crate::tx::DEWIES, script: cs.clone(), chain: 0, index: 0 }],
            change_address: acct.address(1, 0).unwrap(),
            change_script: cs,
            rate: 20,
            fee_source: "Test",
        };
        let prep = crate::upload_run::Prepared { sd_hash: "22".repeat(48), name: "film.mp4".into(), size: 1234, file_hash: "11".repeat(48), media_type: "video/mp4".into() };
        let req = PubReq { sd_hash: &prep.sd_hash, channel: "@alt", name: "mein-film", title: "Mein Film", desc: "", thumb: "", tags: "", bid: "0.01", release: 0, original: 0, extra: Default::default() };
        let (name, msg) = pub_message(&req, &prep, 1760000000).unwrap();
        let d = pub_draft(&ctx, &name, &msg, 1_000_000).unwrap();
        publish_build_signed(&acct, &ctx, &rec, &name, &msg, 1_000_000, d.amount, d.fee).unwrap();
        let rm = crate::publish::repost_message(&"ab".repeat(20)).unwrap();
        let rd = pub_draft(&ctx, "geteilt", &rm, 1_000_000).unwrap();
        let (rraw, _) = publish_build_signed_k(&acct, &ctx, &rec, "geteilt", &rm, 1_000_000, rd.amount, rd.fee, "repost").unwrap();
        let ro = crate::claim::parse_tx(&rraw).unwrap();
        let ri = crate::claim::decode_value(&crate::claim::parse_claim_script(&ro.outputs[0].script).unwrap().value).unwrap();
        assert_eq!((ri.kind.as_str(), ri.reposted_claim_id, ri.channel_id), ("repost", Some("ab".repeat(20)), Some("66".repeat(20))));
        let fehlt = ChanRec { pubkey: "02".to_string() + &"ab".repeat(32), ..rec };
        assert!(sign_with(&acct, &fehlt, b"x", "1").is_err());
        st().blocked_until = None;
        remove("drittes passwort!!").unwrap();
        assert!(!std::path::Path::new(&chankeys_file()).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn kanaele_wiederfinden() {
        let acct = Account::from_phrase("carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent").unwrap();
        let watch = Account::from_xpub(&acct.xpub()).unwrap(); // ohne private Schlüssel, wie im Betrieb
        let coin = |name: &str, id: &str, value: Vec<u8>, height: u32| crate::hub::ClaimCoin {
            coin: crate::tx::Coin { txid: "44".repeat(32), vout: 0, value: 1_000_000, script: vec![], chain: 0, index: 0 },
            name: name.into(),
            claim_id: id.repeat(40),
            value,
            height,
        };
        let val = |p: &[u8; 33]| crate::channel::channel_value(p, "T", "").unwrap();
        // Schlüssel im alten, unkomprimierten DER-Format (88 Byte), wie ihn das lbry-sdk schreibt
        let der = |pem_point: &str| {
            let mut v = vec![0x12, 90, 0x0a, 88];
            v.extend_from_slice(&crate::claim::from_hex("3056301006072a8648ce3d020106052b8104000a034200").unwrap());
            v.extend_from_slice(&crate::claim::from_hex(pem_point).unwrap());
            v.insert(0, 0);
            v
        };
        let ck = |n| acct.key(CHAIN_CHANNEL, n).unwrap().public;
        let g = "0479be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8";
        let g33 = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798".to_string();
        let claims = vec![
            coin("@drei", "3", val(&ck(3)), 30),
            coin("@null", "0", val(&ck(0)), 10),
            coin("@weit", "4", val(&ck(45)), 40),
            coin("@alt", "a", der(g), 5),
            coin("@fremd", "f", val(&acct.key(0, 7).unwrap().public), 50),
            coin("video", "b", vec![0, 0x0a, 0], 20),
        ];
        let f = match_channels(&watch, &claims, &[g33.clone()], &[], 99).unwrap();
        let got: Vec<(&str, u32)> = f.new.iter().map(|c| (c.name.as_str(), c.index)).collect();
        assert_eq!(got, vec![("@alt", OLD_KEY), ("@null", 0), ("@drei", 3), ("@weit", 45)]);
        assert_eq!(f.new[0].pubkey, g33);
        assert_eq!(f.missing, vec!["@fremd".to_string()]);
        // Nächste freie Nummer: hinter der höchsten gefundenen, alte Schlüssel zählen nicht mit
        assert_eq!(next_index(&f.new), 46);
        assert_eq!(next_index(&f.new[..1]), 0);
        // Zweiter Lauf: nichts Neues. Ohne den alten Schlüssel wird der Kanal als fehlend gemeldet.
        assert!(match_channels(&watch, &claims, &[g33], &f.new, 99).unwrap().new.is_empty());
        assert_eq!(match_channels(&watch, &claims, &[], &[], 99).unwrap().missing, vec!["@alt".to_string(), "@fremd".to_string()]);
        // Gegenprobe: gleiche Nummer bestätigt, abweichende nicht
        let mut have = vec![f.new[1].clone(), f.new[2].clone()];
        have[1].index = 9;
        assert_eq!(confirmed(&have, &f.new), vec!["@null".to_string()]);
        // Zeilen lassen sich so lesen, wie sie geschrieben werden
        let l = chan_line(&f.new[0]);
        assert_eq!(l.trim_end().split('\t').count(), 7);
        assert_eq!(l.split('\t').nth(2).unwrap().parse::<u32>().unwrap(), OLD_KEY);
    }

    #[test]
    fn senden_bauen_und_abweichung_abbrechen() {
        use crate::lbrykeys::script_for_public;
        use crate::tx::{Coin, DEWIES};
        let phrase = "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";
        let acct = Account::from_phrase(phrase).unwrap();
        let k = acct.key(0, 0).unwrap();
        let ck = acct.key(1, 0).unwrap();
        let ctx = crate::hub::SpendContext {
            server: "x".into(),
            coins: vec![Coin { txid: "44".repeat(32), vout: 0, value: 2 * DEWIES, script: script_for_public(&k.public), chain: 0, index: 0 }],
            change_address: acct.address(1, 0).unwrap(),
            change_script: script_for_public(&ck.public),
            rate: 20,
            fee_source: "Test",
        };
        let to = acct.address(0, 7).unwrap();
        let d = make_draft(&ctx, &to, "0.5").unwrap();
        let (raw, d2) = build_signed(phrase, &ctx, &to, "0.5", d.amount, d.fee).unwrap();
        assert_eq!(d2.fee, d.fee);
        assert!(crate::tx::Tx::parse(&raw).is_ok());
        // Abweichung von der Vorschau
        assert!(build_signed(phrase, &ctx, &to, "0.5", d.amount, d.fee + 1).is_err());
        assert!(build_signed(phrase, &ctx, &to, "0.6", d.amount, d.fee).is_err());
        // falsche Wörter: Schlüssel passt nicht zur Münze
        let other = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        assert!(build_signed(other, &ctx, &to, "0.5", d.amount, d.fee).is_err());
        // ungültige Adresse, Grenze
        assert!(make_draft(&ctx, "bxxx", "0.5").is_err());
        assert!(make_draft(&ctx, &to, "100").is_err());
        let m = make_draft(&ctx, &to, "max").unwrap();
        assert_eq!(m.amount + m.fee, 2 * DEWIES);
        assert_eq!(m.change, 0);
    }
    #[test]
    fn claim_loeschen_bauen_und_pruefen() {
        use crate::lbrykeys::script_for_public;
        use crate::tx::DEWIES;
        let phrase = "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";
        let acct = Account::from_phrase(phrase).unwrap();
        let k = acct.key(0, 0).unwrap();
        let ck = acct.key(1, 0).unwrap();
        let own = script_for_public(&k.public);
        let fh = [7u8; 48];
        let sh = [8u8; 48];
        let msg = crate::publish::stream_message(
            &crate::publish::Source { file_hash: &fh, sd_hash: &sh, file_name: "a.mp4", size: 10, media_type: "video/mp4" },
            &crate::publish::Meta { title: "Titel", description: "", thumbnail_url: "", tags: vec![] },
            1,
        )
        .unwrap();
        let mut value = vec![0u8];
        value.extend_from_slice(&msg);
        let script = crate::channel::claim_name_script("video", &value, &own);
        assert!(crate::tx::spend_hash(&script).is_none());
        assert!(crate::tx::spend_hash_claims(&script).is_some());
        let mk = |value: Vec<u8>, script: Vec<u8>, v: u64| vec![crate::hub::ClaimCoin {
            coin: crate::tx::Coin { txid: "66".repeat(32), vout: 0, value: v, script, chain: 0, index: 0 },
            name: "video".into(),
            claim_id: "cd".repeat(20),
            value,
            height: 9,
        }];
        let claims = mk(value.clone(), script.clone(), DEWIES / 100);
        let ctx = crate::hub::SpendContext { server: "x".into(), coins: vec![], change_address: acct.address(1, 0).unwrap(), change_script: script_for_public(&ck.public), rate: 20, fee_source: "Test" };
        let (d, _) = abandon_draft(&ctx, &claims, &"66".repeat(32), 0).unwrap();
        assert_eq!(d.amount + d.fee, DEWIES / 100);
        let (raw, _, _) = abandon_build_signed(&acct, &ctx, &claims, &"66".repeat(32), 0, d.amount, d.fee).unwrap();
        assert!(crate::tx::Tx::parse(&raw).is_ok());
        // Abweichung von der Vorschau, falscher Eintrag, fremde Wörter
        assert!(abandon_build_signed(&acct, &ctx, &claims, &"66".repeat(32), 0, d.amount, d.fee + 1).is_err());
        assert!(abandon_draft(&ctx, &claims, &"66".repeat(32), 1).is_err());
        let other = Account::from_phrase("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").unwrap();
        assert!(abandon_build_signed(&other, &ctx, &claims, &"66".repeat(32), 0, d.amount, d.fee).is_err());
        // zu kleiner Einsatz
        assert!(abandon_draft(&ctx, &mk(value.clone(), script.clone(), 10_000), &"66".repeat(32), 0).is_err());
        // Kanäle werden nie gelöscht
        let chv = {
            let mut v = vec![0u8];
            v.extend_from_slice(&crate::channel::channel_value(&k.public, "t", "d").unwrap());
            v
        };
        let chscript = crate::channel::claim_name_script("@kanal", &chv, &own);
        let chclaims = mk(chv, chscript, DEWIES);
        assert!(abandon_draft(&ctx, &chclaims, &"66".repeat(32), 0).is_err());
        assert!(own_streams(&chclaims).is_empty());
        assert_eq!(own_streams(&claims).len(), 1);
        // gewöhnliche Signatur lehnt Claim-Eingänge weiterhin ab
        assert!(d.sign(&|c, i| { let k = acct.key(c, i)?; Ok((k.private.ok_or("x")?, k.public)) }).is_err());
    }
    #[test]
    fn claim_aendern_bauen_und_pruefen() {
        use crate::lbrykeys::script_for_public;
        use crate::tx::DEWIES;
        let phrase = "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";
        let acct = Account::from_phrase(phrase).unwrap();
        let k = acct.key(0, 0).unwrap();
        let ck = acct.key(1, 0).unwrap();
        let chk = acct.key(CHAIN_CHANNEL, 0).unwrap();
        let own = script_for_public(&k.public);
        let chan_id = "ee".repeat(20);
        let rec = ChanRec { time: 1, name: "@kanal".into(), index: 0, txid: "11".repeat(32), claim_id: chan_id.clone(), pubkey: crate::claim::to_hex(&chk.public), bid: DEWIES };
        // der Test arbeitet ohne Datei: update_plan fragt die Kanalliste, daher hier Teile einzeln prüfen
        let fh = [7u8; 48];
        let sh = [8u8; 48];
        let msg = crate::publish::stream_message(
            &crate::publish::Source { file_hash: &fh, sd_hash: &sh, file_name: "a.mp4", size: 10, media_type: "video/mp4" },
            &crate::publish::Meta { title: "Alt", description: "x", thumbnail_url: "", tags: vec![] },
            77,
        )
        .unwrap();
        let mut chash = crate::claim::from_hex(&chan_id).unwrap();
        chash.reverse();
        let chash: [u8; 20] = chash.try_into().unwrap();
        let old_txid = "66".repeat(32);
        let digest = crate::publish::signing_digest_outpoint(&crate::tx::txid_bytes(&old_txid).unwrap(), 0, &chash, &msg);
        let sig = crate::lbrykeys::ecdsa_sign_compact(&chk.private.unwrap(), &digest).unwrap();
        let value = crate::publish::signed_value(&chash, &sig, &msg);
        let cid = "cd".repeat(20);
        let script = crate::channel::claim_name_script("video", &value, &own);
        let claim = crate::hub::ClaimCoin {
            coin: crate::tx::Coin { txid: old_txid.clone(), vout: 0, value: DEWIES, script, chain: 0, index: 0 },
            name: "video".into(),
            claim_id: cid.clone(),
            value: value.clone(),
            height: 9,
        };
        let free = crate::tx::Coin { txid: "77".repeat(32), vout: 1, value: DEWIES / 10, script: own.clone(), chain: 0, index: 0 };
        let ctx = crate::hub::SpendContext { server: "x".into(), coins: vec![free], change_address: acct.address(1, 0).unwrap(), change_script: script_for_public(&ck.public), rate: 20, fee_source: "Test" };
        // Nachricht neu bauen, Skript mit Platzhalter, Münzen wählen (ohne Kanalliste)
        let new_msg = crate::publish::edit_message(&claim.value[85..], &crate::publish::Meta { title: "Neu", description: "", thumbnail_url: "", tags: vec![] }).unwrap();
        let ph = crate::channel::update_script("video", &cid, &vec![0u8; crate::publish::signed_len(&new_msg)], &ctx.change_script).unwrap();
        assert_eq!(ph[0], 0xb7);
        let cs = crate::claim::parse_claim_script(&ph).unwrap();
        assert_eq!(cs.kind, crate::claim::ScriptKind::Update);
        let mut back = cs.claim_id.unwrap();
        back.reverse();
        assert_eq!(crate::claim::to_hex(&back), cid);
        assert_eq!(cs.pay, ctx.change_script);
        // Entwurf: Eingang 0 = Claim, Ausgang 0 = Update mit unverändertem Einsatz
        let fee = (crate::tx::estimate_size(2, 2) + (ph.len() as u64 - 25) + 2) * ctx.rate;
        let d = crate::tx::Draft { coins: vec![claim.coin.clone(), ctx.coins[0].clone()], to_script: ph, amount: DEWIES, change: DEWIES / 10 - fee, change_script: ctx.change_script.clone(), fee, data: None };
        d.check().unwrap();
        let keyfn = |chain: u32, index: u32| { let k = acct.key(chain, index)?; Ok((k.private.ok_or("x")?, k.public)) };
        let raw = d.sign_claims(&keyfn).unwrap();
        let tx = crate::claim::parse_tx(&raw).unwrap();
        assert_eq!(tx.outputs[0].value, DEWIES);
        assert_eq!(tx.inputs.len(), 2);
        // normale Signatur verweigert den Claim-Eingang
        assert!(d.sign(&keyfn).is_err());
        // vollständiger Weg: planen, signieren, Gegenprobe
        let req = EditReq { title: "Neu", description: "", tags: "Eins, zwei", fee: None };
        let chans = vec![rec.clone()];
        let (pd, _, _, _) = update_plan(&ctx, &claim, &req, &chans).unwrap();
        assert_eq!(pd.amount, DEWIES);
        assert_eq!(pd.coins.len(), 2);
        assert_eq!(pd.coins[0].txid, old_txid);
        let (raw2, d2, _) = update_build_signed(&acct, &ctx, &[claim.clone()], &chans, &old_txid, 0, &req, pd.fee).unwrap();
        assert_eq!(d2.fee, pd.fee);
        assert!(crate::tx::Tx::parse(&raw2).is_ok());
        let o = &crate::claim::parse_tx(&raw2).unwrap().outputs[0];
        let ncs = crate::claim::parse_claim_script(&o.script).unwrap();
        let ni = crate::claim::decode_value(&ncs.value).unwrap();
        assert_eq!((ni.title.as_str(), ni.tags.len(), ni.sd_hash.as_str()), ("Neu", 2, crate::claim::to_hex(&sh).as_str()));
        // Abweichung bei der Gebühr, falscher Kanal, fremde Wörter, ungültiger Titel
        assert!(update_build_signed(&acct, &ctx, &[claim.clone()], &chans, &old_txid, 0, &req, pd.fee + 1).is_err());
        assert!(update_build_signed(&acct, &ctx, &[claim.clone()], &[], &old_txid, 0, &req, pd.fee).is_err());
        let other = Account::from_phrase("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").unwrap();
        assert!(update_build_signed(&other, &ctx, &[claim.clone()], &chans, &old_txid, 0, &req, pd.fee).is_err());
        assert!(update_build_signed(&acct, &ctx, &[claim.clone()], &chans, &old_txid, 0, &EditReq { title: " ", description: "", tags: "", fee: None }, pd.fee).is_err());
        assert!(update_build_signed(&acct, &ctx, &[claim.clone()], &chans, &old_txid, 1, &req, pd.fee).is_err());
        // ohne freie Münzen keine Gebühr
        let ctx0 = crate::hub::SpendContext { coins: vec![], ..ctx };
        assert!(update_plan(&ctx0, &claim, &req, &chans).is_err());
    }
    #[test]
    fn support_zurueckholen_bauen_und_pruefen() {
        use crate::lbrykeys::script_for_public;
        use crate::tx::DEWIES;
        let phrase = "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";
        let acct = Account::from_phrase(phrase).unwrap();
        let k = acct.key(0, 0).unwrap();
        let ck = acct.key(1, 0).unwrap();
        let own = script_for_public(&k.public);
        let sscript = crate::channel::support_script("video", &"ab".repeat(20), &own).unwrap();
        assert!(crate::tx::spend_hash(&sscript).is_some());
        // fremder Support (Tip an andere) wird nicht als ausgebbar erkannt, wenn Schlüssel nicht passt -> sign() verweigert
        let sup = vec![crate::hub::SupportCoin {
            coin: crate::tx::Coin { txid: "55".repeat(32), vout: 1, value: DEWIES / 100, script: sscript, chain: 0, index: 0 },
            name: "video".into(),
            claim_id: "ab".repeat(20),
            height: 5,
        }];
        let ctx = crate::hub::SpendContext { server: "x".into(), coins: vec![], change_address: acct.address(1, 0).unwrap(), change_script: script_for_public(&ck.public), rate: 20, fee_source: "Test" };
        let (d, _) = unsupport_draft(&ctx, &sup, &"55".repeat(32), 1).unwrap();
        assert_eq!(d.amount + d.fee, DEWIES / 100);
        let (raw, _, _) = unsupport_build_signed(&acct, &ctx, &sup, &"55".repeat(32), 1, d.amount, d.fee).unwrap();
        assert!(crate::tx::Tx::parse(&raw).is_ok());
        assert!(unsupport_build_signed(&acct, &ctx, &sup, &"55".repeat(32), 1, d.amount, d.fee + 1).is_err());
        assert!(unsupport_draft(&ctx, &sup, &"55".repeat(32), 0).is_err());
        let other = Account::from_phrase("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").unwrap();
        assert!(unsupport_build_signed(&other, &ctx, &sup, &"55".repeat(32), 1, d.amount, d.fee).is_err());
        // zu kleiner Support
        let mut tiny = sup.clone();
        tiny[0].coin.value = 10_000;
        assert!(unsupport_draft(&ctx, &tiny, &"55".repeat(32), 1).is_err());
        // Claim-Skript wird nie als ausgebbar anerkannt
        let claim_sc = crate::channel::claim_name_script("@x", b"v", &own);
        assert!(crate::tx::spend_hash(&claim_sc).is_none());
    }

    #[test]
    fn tip_und_support_bauen_und_pruefen() {
        use crate::lbrykeys::script_for_public;
        use crate::tx::{Coin, DEWIES};
        let phrase = "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";
        let acct = Account::from_phrase(phrase).unwrap();
        let k = acct.key(0, 0).unwrap();
        let ck = acct.key(1, 0).unwrap();
        let ctx = crate::hub::SpendContext {
            server: "x".into(),
            coins: vec![Coin { txid: "44".repeat(32), vout: 0, value: 2 * DEWIES, script: script_for_public(&k.public), chain: 0, index: 0 }],
            change_address: acct.address(1, 0).unwrap(),
            change_script: script_for_public(&ck.public),
            rate: 20,
            fee_source: "Test",
        };
        let other = acct.key(0, 5).unwrap();
        let t = crate::hub::TipTarget { name: "video".into(), claim_id: "ab".repeat(20), pay_script: script_for_public(&other.public), amount: 1, height: 1, title: "T".into(), kind: "stream".into(), fee: None };
        let amt = tip_amount("0.01").unwrap();
        assert!(tip_amount("0.0001").is_err() && tip_amount("1000").is_err() && tip_amount("x").is_err());
        assert!(tip_mode("tip").unwrap() && !tip_mode("support").unwrap() && tip_mode("x").is_err());
        for tip in [true, false] {
            let (d, pay) = tip_draft(&ctx, &t, tip, amt).unwrap();
            assert_eq!(pay == t.pay_script, tip);
            let (raw, _) = tip_build_signed(&acct, &ctx, &t, tip, amt, d.amount, d.fee).unwrap();
            assert!(crate::tx::Tx::parse(&raw).is_ok());
            assert!(tip_build_signed(&acct, &ctx, &t, tip, amt, d.amount, d.fee + 1).is_err());
            let size = raw.len() as u64;
            assert!(d.fee >= size * 20 && d.fee <= (size + 40) * 20, "Gebühr {} bei {} Byte", d.fee, size);
        }
        // Empfängeradresse aus dem Skript
        let h = crate::tx::p2pkh_hash(&t.pay_script).unwrap();
        assert_eq!(crate::lbrykeys::address_from_hash(&h), acct.address(0, 5).unwrap());
    }

    #[test]
    fn kanal_bauen_und_abweichung_abbrechen() {
        use crate::lbrykeys::script_for_public;
        use crate::tx::{Coin, DEWIES};
        let phrase = "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";
        let acct = Account::from_phrase(phrase).unwrap();
        let k = acct.key(0, 0).unwrap();
        let ck = acct.key(1, 0).unwrap();
        let ctx = crate::hub::SpendContext {
            server: "x".into(),
            coins: vec![Coin { txid: "44".repeat(32), vout: 0, value: 2 * DEWIES, script: script_for_public(&k.public), chain: 0, index: 0 }],
            change_address: acct.address(1, 0).unwrap(),
            change_script: script_for_public(&ck.public),
            rate: 20,
            fee_source: "Test",
        };
        let bid = parse_bid("0.01").unwrap();
        assert!(parse_bid("0.0001").is_err() && parse_bid("100").is_err());
        let pk = acct.key(CHAIN_CHANNEL, 0).unwrap().public;
        let d = channel_draft(&ctx, &pk, "@yourmum", bid, "Titel", "").unwrap();
        let (raw, d2, pk2) = channel_build_signed(&acct, &ctx, 0, "@yourmum", bid, "Titel", "", d.amount, d.fee).unwrap();
        assert_eq!(pk, pk2);
        assert_eq!(d2.fee, d.fee);
        // Gebühr entspricht der tatsächlichen Größe (Satz 20/Byte, kleine Toleranz nach oben)
        let size = raw.len() as u64;
        assert!(d.fee >= size * 20 && d.fee <= (size + 40) * 20, "Gebühr {} bei {} Byte", d.fee, size);
        assert!(crate::tx::Tx::parse(&raw).is_ok());
        assert!(channel_build_signed(&acct, &ctx, 0, "@yourmum", bid, "Titel", "", d.amount, d.fee + 1).is_err());
        assert!(channel_build_signed(&acct, &ctx, 0, "@yourmum", bid, "Titel", "", d.amount + 1, d.fee).is_err());
        // anderer Schlüsselindex gibt anderen Kanalschlüssel
        let (_, _, pk3) = channel_build_signed(&acct, &ctx, 1, "@yourmum", bid, "Titel", "", d.amount, d.fee).unwrap();
        assert_ne!(pk, pk3);
        // falsche Wörter
        let other = Account::from_phrase("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").unwrap();
        assert!(channel_build_signed(&other, &ctx, 0, "@yourmum", bid, "Titel", "", d.amount, d.fee).is_err());
    }
    #[test]
    fn veroeffentlichen_bauen_und_pruefen() {
        use crate::lbrykeys::script_for_public;
        use crate::tx::{Coin, DEWIES};
        let phrase = "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";
        let acct = Account::from_phrase(phrase).unwrap();
        let k = acct.key(0, 0).unwrap();
        let ck = acct.key(1, 0).unwrap();
        let ctx = crate::hub::SpendContext {
            server: "x".into(),
            coins: vec![Coin { txid: "44".repeat(32), vout: 0, value: 2 * DEWIES, script: script_for_public(&k.public), chain: 0, index: 0 }],
            change_address: acct.address(1, 0).unwrap(),
            change_script: script_for_public(&ck.public),
            rate: 20,
            fee_source: "Test",
        };
        let chk = acct.key(CHAIN_CHANNEL, 0).unwrap();
        let rec = ChanRec { time: 0, name: "@yourmum".into(), index: 0, txid: "55".repeat(32), claim_id: "66".repeat(20), pubkey: crate::claim::to_hex(&chk.public), bid: 1000000 };
        let prep = crate::upload_run::Prepared { sd_hash: "22".repeat(48), name: "film.mp4".into(), size: 1234, file_hash: "11".repeat(48), media_type: "video/mp4".into() };
        let req = PubReq { sd_hash: &prep.sd_hash, channel: "@yourmum", name: "mein-film", title: "Mein Film", desc: "Text", thumb: "", tags: "a,b", bid: "0.01", release: 0, original: 0, extra: Default::default() };
        let (name, msg) = pub_message(&req, &prep, 1760000000).unwrap();
        let bid = parse_bid("0.01").unwrap();
        let d = pub_draft(&ctx, &name, &msg, bid).unwrap();
        let (raw, d2) = publish_build_signed(&acct, &ctx, &rec, &name, &msg, bid, d.amount, d.fee).unwrap();
        assert_eq!(d2.fee, d.fee);
        let size = raw.len() as u64;
        assert!(d.fee >= size * 20 && d.fee <= (size + 40) * 20, "Gebühr {} bei {} Byte", d.fee, size);
        // Abweichung und falsche Wörter
        assert!(publish_build_signed(&acct, &ctx, &rec, &name, &msg, bid, d.amount, d.fee + 1).is_err());
        let other = Account::from_phrase("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").unwrap();
        assert!(publish_build_signed(&other, &ctx, &rec, &name, &msg, bid, d.amount, d.fee).is_err());
        // falscher gespeicherter Kanalschlüssel
        let mut bad = ChanRec { pubkey: "02".to_string() + &"ab".repeat(32), ..rec };
        assert!(publish_build_signed(&acct, &ctx, &bad, &name, &msg, bid, d.amount, d.fee).is_err());
        bad.pubkey = String::new();
        assert!(publish_build_signed(&acct, &ctx, &bad, &name, &msg, bid, d.amount, d.fee).is_err());
    }
    #[test]
    fn kanal_signatur_pruefbar() {
        let phrase = "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";
        let acct = Account::from_phrase(phrase).unwrap();
        let chk = acct.key(CHAIN_CHANNEL, 3).unwrap();
        let rec = ChanRec { time: 0, name: "@yourmum".into(), index: 3, txid: "55".repeat(32), claim_id: "66".repeat(20), pubkey: crate::claim::to_hex(&chk.public), bid: 1 };
        let s = sign_with(&acct, &rec, "Hallo Welt".as_bytes(), "1760000000").unwrap();
        assert_eq!(s.channel_id, rec.claim_id);
        let sig: [u8; 64] = crate::claim::from_hex(&s.signature).unwrap().try_into().unwrap();
        let d = crate::comments::sign_digest("1760000000", &[0x66u8; 20], "Hallo Welt".as_bytes());
        assert!(crate::lbrykeys::ecdsa_verify_compact(&chk.public, &d, &sig));
        let d2 = crate::comments::sign_digest("1760000001", &[0x66u8; 20], "Hallo Welt".as_bytes());
        assert!(!crate::lbrykeys::ecdsa_verify_compact(&chk.public, &d2, &sig));
        // falscher Schlüsselindex im Eintrag
        let bad = ChanRec { index: 4, ..rec };
        assert!(sign_with(&acct, &bad, b"x", "1").is_err());
    }
}
