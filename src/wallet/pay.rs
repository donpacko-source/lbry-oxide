//! Bezahlte Inhalte und Reposts, im selben Format wie das lbry-sdk.
//! Kauf: Ausgang 0 = Zahlung an den Anbieter, Ausgang 1 = Kaufbeleg (OP_RETURN), danach Wechselgeld.
//! Jede Zahlung verlangt das Passwort. Gekauftes wird in `<wallet>.buys` gemerkt (öffentliche Daten, keine Geheimnisse).
use crate::claim::Fee;
use crate::hub::{SpendContext, TipTarget};
use crate::lbrykeys::Account;
use crate::vault;
use crate::wallet_run as w;
use std::sync::Mutex;

/// Erlaubte Abweichung zwischen Vorschau und Senden bei Preisen in US-Dollar (Kurs bewegt sich).
const USD_DRIFT_PERCENT: u64 = 3;

static LOCK: Mutex<()> = Mutex::new(());

fn file() -> String {
    format!("{}.buys", w::file())
}

fn js(s: &str) -> String {
    crate::stats::json_str(s)
}

/// Zeilen `Zeit \t Claim-ID \t txid \t Betrag`.
fn read(text: &str) -> Vec<[String; 4]> {
    text.lines()
        .filter_map(|l| {
            let v: Vec<String> = l.split('\t').map(String::from).collect();
            v.try_into().ok()
        })
        .filter(|r: &[String; 4]| r[1].len() == 40)
        .collect()
}

fn rows() -> Vec<[String; 4]> {
    read(&std::fs::read_to_string(file()).unwrap_or_default())
}

/// Gekauft ist gekauft, egal mit welchem Wallet dieses Nodes.
pub fn bought(claim_id: &str) -> bool {
    w::every(".buys").iter().any(|t| read(t).iter().any(|r| r[1].eq_ignore_ascii_case(claim_id)))
}

/// Merkt einen Kauf (nach dem Senden oder beim Lesen des Verlaufs, z. B. nach einer Wiederherstellung).
pub fn note(claim_id: &str, txid: &str, amount: u64) {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if rows().iter().any(|r| r[2] == txid) {
        return;
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file()) {
        use std::io::Write;
        let _ = writeln!(f, "{}\t{}\t{}\t{}", crate::stats::now(), claim_id, txid, amount);
    }
}

pub fn list_json() -> String {
    let v: Vec<String> = rows().iter().map(|r| format!("{{\"time\":{},\"claim_id\":{},\"txid\":{},\"amount\":{}}}", r[0].parse::<u64>().unwrap_or(0), js(&r[1]), js(&r[2]), r[3].parse::<u64>().unwrap_or(0))).collect();
    format!("{{\"ok\":true,\"buys\":[{}]}}", v.join(","))
}

/// Preis in Dewies. US-Dollar wird mit dem LBC-Kurs umgerechnet und aufgerundet.
fn dewies(f: &Fee, usd: Option<f64>) -> Result<u64, String> {
    let d = match f.currency {
        1 => f.amount,
        3 => {
            let rate = usd.ok_or("Der Preis ist in US-Dollar angegeben, aber der LBC-Kurs ist gerade nicht erreichbar")?;
            let v = f.amount as f64 / 100.0 / rate * crate::tx::DEWIES as f64;
            if !v.is_finite() || v > 1e16 {
                return Err("Umrechnung in LBC unplausibel".into());
            }
            v.ceil() as u64
        }
        2 => return Err("Der Preis ist in Bitcoin angegeben. Das kann dieser Node noch nicht umrechnen.".into()),
        _ => return Err("Der Preis hat eine unbekannte Währung".into()),
    };
    if d < crate::tx::DUST {
        return Err("Der Preis liegt unter dem kleinsten überweisbaren Betrag".into());
    }
    if d > w::max_send() {
        return Err(format!("Der Preis ({:.4} LBC) liegt über der Grenze von {} LBC pro Zahlung (änderbar unter Einstellungen)", d as f64 / crate::tx::DEWIES as f64, w::max_send() / crate::tx::DEWIES));
    }
    Ok(d)
}

/// Empfänger: Zahladresse aus dem Preis, sonst die Adresse des Claims (wie im lbry-sdk).
fn pay_to(f: &Fee, claim_pay: &[u8]) -> Result<Vec<u8>, String> {
    if f.address.is_empty() {
        return Ok(claim_pay.to_vec());
    }
    if f.address.len() != 25 {
        return Err("Die Zahladresse im Angebot ist beschädigt".into());
    }
    let a = crate::lbrykeys::b58check_encode(&f.address[..21]);
    if crate::lbrykeys::b58check_decode(&a).ok().as_deref() != Some(&f.address[..21]) || crate::claim::sha256d(&f.address[..21])[..4] != f.address[21..] {
        return Err("Die Zahladresse im Angebot ist beschädigt".into());
    }
    crate::tx::script_for_address(&a)
}

fn target(name: &str, id: &str) -> Result<(TipTarget, Fee, Vec<u8>), String> {
    let t = crate::hub::tip_target(name, id)?;
    let fee = t.fee.clone().ok_or("Dieser Beitrag ist kostenlos")?;
    if bought(&t.claim_id) {
        return Err("Schon gekauft. Du kannst ihn einfach abspielen.".into());
    }
    let to = pay_to(&fee, &t.pay_script)?;
    Ok((t, fee, to))
}

fn buy_draft(ctx: &SpendContext, claim_id: &str, to: Vec<u8>, amount: u64) -> Result<crate::tx::Draft, String> {
    let data = crate::tx::purchase_script(claim_id)?;
    let mut d = crate::tx::plan_extra(&ctx.coins, to, Some(amount), ctx.rate, ctx.change_script.clone(), data.len() as u64 + 9)?;
    d.data = Some(data);
    d.check()?;
    Ok(d)
}

fn xpub() -> Result<String, String> {
    w::xpub_of_wallet()
}

pub fn buy_preview(name: &str, id: &str) -> Result<String, String> {
    let xpub = xpub()?;
    let (t, fee, to) = target(name, id)?;
    let amount = dewies(&fee, if fee.currency == 3 { crate::price::usd() } else { None })?;
    let ctx = crate::hub::spend_context(&xpub)?;
    let d = buy_draft(&ctx, &t.claim_id, to, amount)?;
    let addr = crate::tx::p2pkh_hash(&d.to_script).map(|h| crate::lbrykeys::address_from_hash(&h)).unwrap_or_default();
    Ok(format!(
        "{{\"ok\":true,\"name\":{},\"claim_id\":{},\"title\":{},\"to\":{},\"price\":{},\"amount\":{},\"fee\":{},\"rate\":{},\"fee_source\":{}}}",
        js(&t.name), js(&t.claim_id), js(&t.title), js(&addr), Fee::json(Some(&fee)), d.amount, d.fee, ctx.rate, js(ctx.fee_source)
    ))
}

fn keyfn(acct: &Account) -> impl Fn(u32, u32) -> Result<([u8; 32], [u8; 33]), String> + '_ {
    move |chain, index| {
        let k = acct.key(chain, index)?;
        Ok((k.private.ok_or("kein privater Schlüssel")?, k.public))
    }
}

/// Baut und signiert den Kauf und liest ihn zur Gegenprobe noch einmal aus der fertigen Transaktion.
fn buy_signed(acct: &Account, ctx: &SpendContext, claim_id: &str, to: &[u8], amount: u64, expect_fee: u64) -> Result<(Vec<u8>, crate::tx::Draft), String> {
    let d = buy_draft(ctx, claim_id, to.to_vec(), amount)?;
    if d.fee != expect_fee {
        return Err("Die Zahlung hat sich seit der Vorschau geändert (Guthaben oder Gebühr). Bitte neu prüfen.".into());
    }
    let raw = d.sign(&keyfn(acct))?;
    let tx = crate::tx::Tx::parse(&raw)?;
    let o = tx.outputs.first().ok_or("Transaktion ohne Ausgabe")?;
    if o.value != amount || o.script != to || crate::tx::purchase_id(&tx).as_deref() != Some(claim_id) {
        return Err("interne Prüfung des Kaufs fehlgeschlagen".into());
    }
    Ok((raw, d))
}

/// Passwort prüfen, Konto öffnen, Aktion ausführen. Es läuft immer nur eine Zahlung.
fn with_account(pw: &str, f: impl FnOnce(&Account, &SpendContext) -> Result<String, String>) -> Result<String, String> {
    w::begin_send()?;
    let res = (|| {
        let phrase = w::check_password(pw)?;
        let out = (|| {
            let acct = Account::from_phrase(&phrase)?;
            let x = acct.xpub();
            if xpub()? != x {
                return Err("Tresor und Schlüssel passen nicht zusammen".to_string());
            }
            let ctx = crate::hub::spend_context(&x)?;
            f(&acct, &ctx)
        })();
        vault::wipe_string(phrase);
        out
    })();
    w::end_send();
    res
}

pub fn buy_send(pw: &str, name: &str, id: &str, expect_amount: u64, expect_fee: u64) -> Result<String, String> {
    with_account(pw, |acct, ctx| {
        let (t, fee, to) = target(name, id)?;
        let now = dewies(&fee, if fee.currency == 3 { crate::price::usd() } else { None })?;
        let ok = if fee.currency == 3 { now.abs_diff(expect_amount) <= now / 100 * USD_DRIFT_PERCENT } else { now == expect_amount };
        if !ok {
            return Err("Der Preis hat sich seit der Vorschau geändert. Bitte neu prüfen.".into());
        }
        let (raw, d) = buy_signed(acct, ctx, &t.claim_id, &to, expect_amount, expect_fee)?;
        let txid = crate::hub::broadcast(&raw)?;
        note(&t.claim_id, &txid, d.amount + d.fee);
        w::sent_note(&txid, &format!("Kauf {}#{}", t.name, &t.claim_id[..8]), d.amount, d.fee);
        println!("wallet: Kauf {}#{} {} Dewies (Gebühr {}) tx {}", t.name, &t.claim_id[..8], d.amount, d.fee, txid);
        Ok(format!("{{\"ok\":true,\"txid\":{}}}", js(&txid)))
    })
}

// ------------------------------------------------------------------ Reposts
struct Rp {
    rec: w::ChanRec,
    name: String,
    msg: Vec<u8>,
    bid: u64,
    title: String,
}

fn repost_plan(channel: &str, name: &str, id: &str, bid: &str) -> Result<Rp, String> {
    let bid = w::parse_bid(bid)?;
    let rec = w::channel_rec(channel)?;
    let t = crate::hub::tip_target("", id)?;
    if t.kind != "stream" {
        return Err("Reposten lassen sich hier nur Videos und Beiträge".into());
    }
    let name = crate::publish::stream_name(if name.trim().is_empty() { &t.name } else { name })?;
    let msg = crate::publish::repost_message(&t.claim_id)?;
    w::check_channel_on_chain(&rec)?;
    if !crate::hub::resolve(&format!("{}/{}", rec.name, name))?.items.is_empty() {
        return Err(format!("Unter {} gibt es schon einen Eintrag mit dem Namen {}. Wähle einen anderen Namen.", rec.name, name));
    }
    Ok(Rp { rec, name, msg, bid, title: t.title })
}

pub fn repost_preview(channel: &str, name: &str, id: &str, bid: &str) -> Result<String, String> {
    let xpub = xpub()?;
    let r = repost_plan(channel, name, id, bid)?;
    let ctx = crate::hub::spend_context(&xpub)?;
    let d = w::pub_draft(&ctx, &r.name, &r.msg, r.bid)?;
    Ok(format!(
        "{{\"ok\":true,\"url\":{},\"name\":{},\"title\":{},\"amount\":{},\"fee\":{},\"rate\":{},\"fee_source\":{}}}",
        js(&format!("lbry://{}/{}", r.rec.name, r.name)), js(&r.name), js(&r.title), d.amount, d.fee, ctx.rate, js(ctx.fee_source)
    ))
}

pub fn repost_send(pw: &str, channel: &str, name: &str, id: &str, bid: &str, expect_bid: u64, expect_fee: u64) -> Result<String, String> {
    with_account(pw, |acct, ctx| {
        let r = repost_plan(channel, name, id, bid)?;
        let (raw, d) = w::publish_build_signed_k(acct, ctx, &r.rec, &r.name, &r.msg, r.bid, expect_bid, expect_fee, "repost")?;
        let txid = crate::hub::broadcast(&raw)?;
        println!("wallet: Repost {}/{} (Einsatz {} Dewies, Gebühr {}) tx {}", r.rec.name, r.name, d.amount, d.fee, txid);
        Ok(format!("{{\"ok\":true,\"txid\":{},\"url\":{}}}", js(&txid), js(&format!("lbry://{}/{}", r.rec.name, r.name))))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lbrykeys::script_for_public;
    use crate::tx::{Coin, DEWIES};

    // Vergleichswerte: mit den Protobuf-Klassen des lbry-sdk 0.113.0 erzeugt
    const CID: &str = "0123456789abcdef0123456789abcdef01234567";
    const USD: &str = "0a301201412880e2cfaa06322008031219000102030405060708090a0b0c0d0e0f10111213141516171818fa015a03088005420154";
    const FREE: &str = "0a0e1201412880e2cfaa065a03088005420154";
    const LBC: &str = "0a171201412880e2cfaa06320708011880a3c3475a03088005420154";

    fn same(a: &[u8], b: &[u8]) -> bool {
        // Feldreihenfolge ist in Protobuf frei, deshalb Inhalt statt Bytes vergleichen
        let mut v = vec![0u8];
        v.extend_from_slice(a);
        let mut w = vec![0u8];
        w.extend_from_slice(b);
        let (x, y) = (crate::claim::decode_value(&v).unwrap(), crate::claim::decode_value(&w).unwrap());
        a.len() == b.len() && x.fee == y.fee && x.title == y.title && x.width == y.width && x.author == y.author && x.release_time == y.release_time
    }

    #[test]
    fn formate_wie_im_sdk() {
        let hex = |h: &str| crate::claim::from_hex(h).unwrap();
        assert_eq!(crate::tx::purchase_script(CID).unwrap(), hex("6a17500a1467452301efcdab8967452301efcdab8967452301"));
        assert_eq!(crate::publish::repost_message(CID).unwrap(), hex("22160a1467452301efcdab8967452301efcdab8967452301"));
        let mut v = vec![0u8];
        v.extend(hex(USD));
        let f = crate::claim::decode_value(&v).unwrap().fee.unwrap();
        assert_eq!((f.currency, f.amount, f.address.len()), (3, 250, 25));
        assert!(crate::claim::decode_value(&[&[0u8][..], &hex(FREE)].concat()).unwrap().fee.is_none());
        // Preis entfernen, setzen, tauschen
        let lbc = crate::publish::parse_fee("lbc", "1,5").unwrap().unwrap();
        assert_eq!(crate::publish::with_fee(&hex(USD), None).unwrap(), hex(FREE));
        assert!(same(&crate::publish::with_fee(&hex(FREE), Some(&lbc)).unwrap(), &hex(LBC)));
        assert!(same(&crate::publish::with_fee(&hex(USD), Some(&lbc)).unwrap(), &hex(LBC)));
        assert!(crate::publish::with_fee(&crate::publish::repost_message(CID).unwrap(), None).is_err());
        assert_eq!(crate::publish::parse_fee("lbc", "2.50").unwrap().unwrap().amount, 250_000_000);
        assert!(crate::publish::parse_fee("usd", "2.50").is_err()); // neue Preise nur in LBC
        assert!(crate::publish::parse_fee("", "").unwrap().is_none());
        for (c, a) in [("usd", "0.001"), ("usd", "0"), ("lbc", "0"), ("lbc", "x"), ("eur", "1"), ("usd", "99999")] {
            assert!(crate::publish::parse_fee(c, a).is_err(), "{c} {a}");
        }
    }

    #[test]
    fn preis_und_empfaenger() {
        let f = |currency, amount| Fee { currency, amount, address: vec![] };
        assert_eq!(dewies(&f(1, 5 * DEWIES), None).unwrap(), 5 * DEWIES);
        assert_eq!(dewies(&f(3, 10), Some(0.01)).unwrap(), 10 * DEWIES);
        assert!(dewies(&f(3, 10), None).is_err());
        assert!(dewies(&f(2, 10), Some(1.0)).is_err() && dewies(&f(9, 10), Some(1.0)).is_err());
        assert!(dewies(&f(1, w::max_send() + 1), None).is_err(), "Zahlungsgrenze");
        // Zahladresse: gültig, beschädigt, leer
        let mut a = vec![0x55u8];
        a.extend_from_slice(&[7u8; 20]);
        let c = crate::claim::sha256d(&a);
        a.extend_from_slice(&c[..4]);
        let claim = vec![1u8, 2, 3];
        let good = Fee { currency: 1, amount: 1, address: a.clone() };
        assert_eq!(crate::tx::p2pkh_hash(&pay_to(&good, &claim).unwrap()), Some([7u8; 20]));
        a[3] ^= 1;
        assert!(pay_to(&Fee { currency: 1, amount: 1, address: a }, &claim).is_err());
        assert!(pay_to(&Fee { currency: 1, amount: 1, address: vec![1; 5] }, &claim).is_err());
        assert_eq!(pay_to(&f(1, 1), &claim).unwrap(), claim);
    }

    #[test]
    fn kauf_bauen() {
        let acct = Account::from_phrase("carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent").unwrap();
        let (k, ck, sell) = (acct.key(0, 0).unwrap(), acct.key(1, 0).unwrap(), acct.key(0, 5).unwrap());
        let own = script_for_public(&k.public);
        let ctx = SpendContext {
            server: "x".into(),
            coins: vec![Coin { txid: "44".repeat(32), vout: 0, value: 2 * DEWIES, script: own.clone(), chain: 0, index: 0 }],
            change_address: acct.address(1, 0).unwrap(),
            change_script: script_for_public(&ck.public),
            rate: 20,
            fee_source: "Test",
        };
        let to = script_for_public(&sell.public);
        let d = buy_draft(&ctx, CID, to.clone(), DEWIES).unwrap();
        let (raw, _) = buy_signed(&acct, &ctx, CID, &to, DEWIES, d.fee).unwrap();
        assert!(buy_signed(&acct, &ctx, CID, &to, DEWIES, d.fee + 1).is_err());
        let tx = crate::tx::Tx::parse(&raw).unwrap();
        // Reihenfolge wie im lbry-sdk: Zahlung, Beleg, Wechselgeld
        assert_eq!((tx.outputs.len(), tx.outputs[0].value, tx.outputs[1].value, tx.outputs[2].value), (3, DEWIES, 0, DEWIES - d.fee));
        assert_eq!(crate::tx::purchase_id(&tx).as_deref(), Some(CID));
        assert!(d.fee >= raw.len() as u64 * 20 && d.fee <= (raw.len() as u64 + 40) * 20, "Gebühr {} bei {} Byte", d.fee, raw.len());
        // Verlauf: Käufer sieht einen Kauf, Anbieter einen Verkauf
        let mut known = crate::tx::Known::new();
        known.insert(crate::tx::txid_bytes(&"44".repeat(32)).unwrap(), vec![crate::tx::TxOut { value: 2 * DEWIES, script: own.clone() }]);
        let b: std::collections::HashSet<_> = [own, script_for_public(&ck.public)].into();
        assert_eq!(crate::tx::summarize(&tx, &b, &known).kind, "Kauf");
        assert_eq!(crate::tx::summarize(&tx, &[to].into(), &crate::tx::Known::new()).kind, "Verkauf");
    }
}
