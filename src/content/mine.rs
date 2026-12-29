//! Antwort auf „Meine Inhalte“. Die Abfrage beim Wallet-Server geht jede Adresse einzeln durch und dauert je nach Server
//! 10 bis 20 Sekunden. Deshalb:
//!  * Die letzte Antwort gilt einige Minuten weiter, solange dieser Node nichts Neues gesendet hat.
//!  * Mehrere Seiten, die zugleich fragen, warten auf dieselbe Abfrage.
//!  * Was dieser Node gerade gesendet hat (neu, geändert, geteilt), steht sofort unter `pending`, bis es bestätigt ist.
//!
//! Nur Anzeige: Ändern, Löschen und Bezahlen lesen den Stand der Wallet weiterhin selbst und frisch.

use crate::stats::json_str;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const KEEP: Duration = Duration::from_secs(300);
/// Solange etwas unbestätigt ist, wird öfter nachgesehen (ein Block dauert im Schnitt 2,5 Minuten).
const KEEP_PENDING: Duration = Duration::from_secs(45);
/// So alt darf eine Antwort sein, die sofort gezeigt und im Hintergrund erneuert wird.
const STALE_MAX: Duration = Duration::from_secs(6 * 3600);
/// Wird etwas in dieser Zeit nicht bestätigt, verschwindet es wieder aus der Liste.
const PENDING_MAX: Duration = Duration::from_secs(2 * 3600);
const PENDING_N: usize = 200;

struct Pending {
    xpub: String,
    txid: String,
    claim_id: String,
    at: Instant,
    json: String,
}

struct Cached {
    xpub: String,
    sends: u64,
    at: Instant,
    text: String,
}

static SENDS: AtomicU64 = AtomicU64::new(0);
static PEND: Mutex<Vec<Pending>> = Mutex::new(Vec::new());
static CACHE: Mutex<Option<Cached>> = Mutex::new(None);
static SCAN: Mutex<()> = Mutex::new(());
static RENEW: AtomicBool = AtomicBool::new(false);
/// Warum das Erneuern zuletzt nicht ging (leer = kein Fehler)
static FAIL: Mutex<String> = Mutex::new(String::new());

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Einträge (Claim-ID, JSON) einer gesendeten Transaktion: Videos, Dateien, Beiträge, Reposts und Playlists (`list`). Kanäle, Supports und
/// Zahlungen nicht.
fn entries(raw: &[u8], now: u64) -> Vec<(String, String)> {
    let Ok(tx) = crate::tx::Tx::parse(raw) else { return Vec::new() };
    let txid = crate::tx::txid_of(raw);
    let Ok(own) = crate::tx::txid_bytes(&txid) else { return Vec::new() };
    let mut v = Vec::new();
    for (n, o) in tx.outputs.iter().enumerate() {
        if !matches!(o.script.first(), Some(0xb5) | Some(0xb7)) {
            continue;
        }
        let Ok(cs) = crate::claim::parse_claim_script(&o.script) else { continue };
        let Ok(i) = crate::claim::decode_value(&cs.value) else { continue };
        let list = i.kind == "collection";
        if i.kind != "stream" && !list && i.reposted_claim_id.is_none() {
            continue;
        }
        let update = cs.claim_id.is_some();
        let cid = match cs.claim_id {
            Some(mut id) => {
                id.reverse();
                crate::claim::to_hex(&id)
            }
            None => crate::claim::claim_id_hex(&own, n as u32),
        };
        let json = format!(
            "{{\"name\":{},\"claim_id\":{},\"txid\":{},\"vout\":{n},\"bid\":{},\"height\":0,\"title\":{},\"description\":{},\"tags\":{},\"media_type\":{},\"size\":{},\"release_time\":{},\"fee\":{},\"of\":{},\"update\":{update},\"sent\":{now},\"sd_hash\":{},\"file_name\":{},\"duration\":{},\"thumbnail\":{},\"channel_id\":{},\"license\":{},\"lic\":{},\"list\":{list},\"ids\":{}}}",
            json_str(&cs.name),
            json_str(&cid),
            json_str(&txid),
            o.value,
            json_str(&i.title),
            json_str(&i.description),
            json_str(&i.tags.join(", ")),
            json_str(&i.media_type),
            i.size,
            i.release_time,
            crate::claim::Fee::json(i.fee.as_ref()),
            json_str(i.reposted_claim_id.as_deref().unwrap_or("")),
            json_str(&i.sd_hash),
            json_str(&i.file_name),
            i.duration,
            json_str(&i.thumbnail_url),
            json_str(i.channel_id.as_deref().unwrap_or("")),
            json_str(&i.license),
            json_str(crate::publish::license_key(&i.license)),
            json_str(&i.collection_ids.join(","))
        );
        v.push((cid, json));
    }
    v
}

/// Nach jeder angenommenen Transaktion: Der gemerkte Stand gilt nicht mehr, neue Einträge stehen ab jetzt unter `pending`.
pub fn sent(raw: &[u8]) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    if let Ok(xpub) = crate::wallet_run::xpub_of_wallet() {
        note(&mut lock(&PEND), &xpub, &crate::tx::txid_of(raw), entries(raw, now));
    }
    SENDS.fetch_add(1, Ordering::SeqCst);
}

fn note(p: &mut Vec<Pending>, xpub: &str, txid: &str, list: Vec<(String, String)>) {
    for (claim_id, json) in list {
        p.retain(|x| x.claim_id != claim_id || x.xpub != xpub);
        p.push(Pending { xpub: xpub.into(), txid: txid.into(), claim_id, at: Instant::now(), json });
    }
    let n = p.len();
    if n > PENDING_N {
        p.drain(..n - PENDING_N);
    }
}

/// Bestätigt ist, was der Wallet-Server mit derselben Transaktion auflistet (Unbestätigtes lässt die Abfrage weg).
fn settle(p: &mut Vec<Pending>, xpub: &str, base: &str) {
    p.retain(|x| x.at.elapsed() < PENDING_MAX && (x.xpub != xpub || !base.contains(&format!("\"txid\":\"{}\"", x.txid))));
}

fn with_pending(base: &str, p: &[Pending], xpub: &str, age: u64, stale: Option<&str>) -> String {
    let l: Vec<&str> = p.iter().rev().filter(|x| x.xpub == xpub).map(|x| x.json.as_str()).collect();
    let tail = format!("\"age\":{age},\"note\":{},\"stale\":{}", json_str(stale.unwrap_or("")), stale.is_some());
    format!("{},\"pending\":[{}],{tail}}}", base.trim_end().strip_suffix('}').unwrap_or(base), l.join(","))
}

fn fresh(c: &Cached, xpub: &str, sends: u64, pending: bool) -> bool {
    c.xpub == xpub && c.sends == sends && c.at.elapsed() < if pending { KEEP_PENDING } else { KEEP }
}

fn cached(xpub: &str, quick: bool) -> Option<String> {
    let p = lock(&PEND);
    let g = lock(&CACHE);
    let c = g.as_ref().filter(|c| c.xpub == xpub)?;
    if fresh(c, xpub, SENDS.load(Ordering::SeqCst), p.iter().any(|x| x.xpub == xpub)) {
        return Some(with_pending(&c.text, &p, xpub, c.at.elapsed().as_secs(), None));
    }
    (quick && c.at.elapsed() < STALE_MAX).then(|| with_pending(&c.text, &p, xpub, c.at.elapsed().as_secs(), Some(&lock(&FAIL))))
}

fn scan(xpub: &str) -> Result<String, String> {
    let _one = lock(&SCAN);
    if let Some(t) = cached(xpub, false) {
        return Ok(t); // eine andere Anfrage hat gerade abgefragt
    }
    let sends = SENDS.load(Ordering::SeqCst);
    let r = crate::wallet_run::claims_mine_json();
    *lock(&FAIL) = r.as_ref().err().cloned().unwrap_or_default();
    let text = r?;
    let mut p = lock(&PEND);
    settle(&mut p, xpub, &text);
    let out = with_pending(&text, &p, xpub, 0, None);
    *lock(&CACHE) = Some(Cached { xpub: xpub.into(), sends, at: Instant::now(), text });
    Ok(out)
}

/// `quick`: sofort den letzten Stand geben (`stale`) und im Hintergrund erneuern, statt auf den Wallet-Server zu warten.
pub fn json(quick: bool) -> Result<String, String> {
    let xpub = crate::wallet_run::xpub_of_wallet()?;
    let Some(t) = cached(&xpub, quick) else { return scan(&xpub) };
    if quick && t.ends_with("\"stale\":true}") && !RENEW.swap(true, Ordering::SeqCst) {
        crate::thr::spawn(move || {
            let _ = scan(&xpub);
            RENEW.store(false, Ordering::SeqCst);
        });
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pend(x: &str, t: &str, c: &str) -> Vec<Pending> {
        let mut p = Vec::new();
        note(&mut p, x, t, vec![(c.into(), format!("{{\"txid\":\"{t}\"}}"))]);
        p
    }

    #[test]
    fn unbestaetigtes_bleibt_bis_zur_bestaetigung() {
        let mut p = pend("w1", "aa", "c1");
        let base = "{\"ok\":true,\"claims\":[{\"txid\":\"bb\"}],\"reposts\":[]}";
        settle(&mut p, "w1", base);
        assert_eq!(p.len(), 1);
        let t = with_pending(base, &p, "w1", 7, None);
        assert!(crate::hub::parse_json(&t).is_ok(), "{t}");
        assert!(t.ends_with("\"pending\":[{\"txid\":\"aa\"}],\"age\":7,\"note\":\"\",\"stale\":false}"), "{t}");
        // eine andere Wallet sieht davon nichts
        assert!(with_pending(base, &p, "w2", 9, Some("weg")).ends_with("\"pending\":[],\"age\":9,\"note\":\"weg\",\"stale\":true}"));
        settle(&mut p, "w1", "{\"ok\":true,\"claims\":[{\"txid\":\"aa\"}]}");
        assert!(p.is_empty());
    }

    #[test]
    fn neue_fassung_ersetzt_die_alte() {
        let mut p = pend("w1", "aa", "c1");
        note(&mut p, "w1", "bb", vec![("c1".into(), "{}".into()), ("c2".into(), "{}".into())]);
        assert_eq!(p.iter().map(|x| (x.txid.as_str(), x.claim_id.as_str())).collect::<Vec<_>>(), [("bb", "c1"), ("bb", "c2")]);
    }

    #[test]
    fn gemerkte_antwort_gilt_nur_ohne_neues_und_fuer_dieselbe_wallet() {
        let c = Cached { xpub: "w1".into(), sends: 3, at: Instant::now(), text: String::new() };
        assert!(fresh(&c, "w1", 3, false) && fresh(&c, "w1", 3, true));
        assert!(!fresh(&c, "w1", 4, false) && !fresh(&c, "w2", 3, false));
        if let Some(at) = Instant::now().checked_sub(Duration::from_secs(60)) {
            let c = Cached { at, ..c };
            assert!(fresh(&c, "w1", 3, false) && !fresh(&c, "w1", 3, true));
        }
    }

    #[test]
    fn eintraege_aus_der_eigenen_transaktion() {
        use crate::tx::{Tx, TxIn, TxOut};
        let (fh, sd) = ([1u8; 48], [2u8; 48]);
        let src = crate::publish::Source { file_hash: &fh, sd_hash: &sd, file_name: "film.mp4", size: 5, media_type: "video/mp4" };
        let msg = crate::publish::stream_message(&src, &crate::publish::Meta { title: "Mein \"Film\"", description: "Text", thumbnail_url: "", tags: vec!["a".into()] }, 1_760_000_000).unwrap();
        let val = |m: &[u8]| [&[0u8][..], m].concat();
        let rm = crate::publish::repost_message(&"ab".repeat(20)).unwrap();
        // Änderung eines bestehenden Eintrags: OP_UPDATE_CLAIM <name> <claim_id> <wert>
        let mut upd = vec![0xb7u8, 1, b'x', 20];
        upd.extend_from_slice(&[7u8; 20]);
        let v = val(&msg);
        assert!(v.len() < 256);
        upd.extend_from_slice(&[0x4c, v.len() as u8]);
        upd.extend_from_slice(&v);
        upd.extend_from_slice(&[0x6d, 0x6d, 0x76, 0xa9]);
        let tx = Tx {
            version: 1,
            inputs: vec![TxIn { prev_txid: [3; 32], vout: 0, script_sig: vec![], sequence: 0xffff_ffff }],
            outputs: vec![
                TxOut { value: 1_000_000, script: crate::channel::claim_name_script("mein-film", &v, &[0x76, 0xa9]) },
                TxOut { value: 5, script: vec![0x76, 0xa9] },
                TxOut { value: 10, script: crate::channel::claim_name_script("geteilt", &val(&rm), &[0x76, 0xa9]) },
                TxOut { value: 20, script: upd },
            ],
            locktime: 0,
        };
        let raw = tx.serialize();
        let e = entries(&raw, 9);
        assert_eq!(e.len(), 3);
        let own = crate::tx::txid_bytes(&crate::tx::txid_of(&raw)).unwrap();
        assert_eq!(e[0].0, crate::claim::claim_id_hex(&own, 0));
        assert_eq!(e[2].0, "07".repeat(20));
        let j: Vec<_> = e.iter().map(|x| crate::hub::parse_json(&x.1).unwrap()).collect();
        let g = |i: usize, k: &str| j[i].get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        assert_eq!((g(0, "title"), g(0, "sd_hash"), g(0, "of")), ("Mein \"Film\"".into(), "02".repeat(48), String::new()));
        assert_eq!((g(1, "name"), g(1, "of")), ("geteilt".into(), "ab".repeat(20)));
        let pl = crate::publish::collection_message(&["ab".repeat(20), "cd".repeat(20)], &crate::publish::Meta { title: "Liste", description: "", thumbnail_url: "", tags: vec![] }).unwrap();
        let tx = Tx { outputs: vec![TxOut { value: 7, script: crate::channel::claim_name_script("liste", &val(&pl), &[0x76, 0xa9]) }], ..tx };
        let l = entries(&tx.serialize(), 9);
        assert!(l.len() == 1 && l[0].1.contains("\"list\":true") && l[0].1.contains(&format!("\"ids\":\"{},{}\"", "ab".repeat(20), "cd".repeat(20))) && e[0].1.contains("\"list\":false"), "{l:?}");
        assert!(e[0].1.contains("\"height\":0") && e[0].1.contains("\"update\":false") && e[2].1.contains("\"update\":true"));
    }

    #[test]
    fn keine_eintraege_aus_muell() {
        assert!(entries(b"", 1).is_empty() && entries(&[1, 2, 3], 1).is_empty());
    }
}
