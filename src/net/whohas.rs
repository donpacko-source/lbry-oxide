//! „Wer hat das noch?“: Wer ein Video nicht laden kann, fragt im Gossip-Thema des Kanals nach.
//! Nodes, die das Video haben und Direktverbindungen ausdrücklich erlauben (Seeder, „Direktverbindung erlaubt“),
//! antworten mit ihrer iroh-ID. Die Antworten helfen nur, wenn der Fragende die Direktabholung eingeschaltet hat:
//! Dann probiert der Node diese Seeder direkt, bevor er eine Brücke fragt. Beide Seiten sehen dabei die IP-Adresse des anderen.
//! Nichts wird gespeichert, Anfragen und Antworten sind unsigniert und leben nur im Arbeitsspeicher.

use std::collections::HashMap;
use std::sync::Mutex;

const TTL: u64 = 3600;
const MAX_ANS: usize = 100;
const ASK_EVERY: u64 = 30;
const ANSWER_EVERY: u64 = 300;

/// (Video-SD-Hash, Seeder-ID, Zeit)
static ANS: Mutex<Vec<(String, String, u64)>> = Mutex::new(Vec::new());
/// SD-Hash -> Zeitpunkt meiner letzten Frage / meiner letzten Antwort
static ASKED: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);
static ANSWERED: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn is_hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn map_get(m: &Mutex<Option<HashMap<String, u64>>>, k: &str) -> Option<u64> {
    m.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|h| h.get(k).copied())
}

fn map_set(m: &Mutex<Option<HashMap<String, u64>>>, k: &str) {
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    let h = g.get_or_insert_with(HashMap::new);
    if h.len() > 500 {
        let t = now();
        h.retain(|_, v| t.saturating_sub(*v) < 3600);
    }
    h.insert(k.to_string(), now());
}

/// Nachfragen (Kanal-ID = Gossip-Thema, in dem Leute sind, die das Video wahrscheinlich haben).
pub fn ask(sd: &str, ch: &str) -> Result<(), String> {
    let (sd, ch) = (sd.trim().to_ascii_lowercase(), ch.trim().to_ascii_lowercase());
    if !is_hex(&sd, 96) || !is_hex(&ch, 40) {
        return Err("Video oder Kanal ungültig".into());
    }
    if !crate::feed_net::enabled() {
        return Err("Der Feed ist ausgeschaltet (Einstellung „Feed“ einschalten)".into());
    }
    if now().saturating_sub(map_get(&ASKED, &sd).unwrap_or(0)) < ASK_EVERY {
        return Ok(()); // läuft gerade, nicht noch einmal rufen
    }
    map_set(&ASKED, &sd);
    let line = format!("{{\"rq\":1,\"sd\":\"{sd}\",\"ch\":\"{ch}\",\"ts\":{}}}", now());
    crate::feed_net::publish(&ch, &line);
    Ok(())
}

/// Zeile aus dem Gossip: Frage (beantworten, wenn wir das Video haben und Direktabholung anbieten) oder Antwort.
pub fn accept(line: &str) -> Result<bool, String> {
    let j = crate::hub::parse_json(line)?;
    let gs = |k: &str| j.get(k).and_then(|x| x.as_str()).unwrap_or("").to_ascii_lowercase();
    let sd = gs("sd");
    let ts = j.get("ts").and_then(|x| x.as_f64()).unwrap_or(0.0) as u64;
    let t = now();
    if !is_hex(&sd, 96) || ts > t + 120 || t.saturating_sub(ts) > 120 {
        return Err("Rescue: Zeile ungültig oder zu alt".into());
    }
    if line.starts_with("{\"rq\":1") {
        let ch = gs("ch");
        if !is_hex(&ch, 40) || crate::modlist::is_blocked(&ch) {
            return Ok(false);
        }
        if t.saturating_sub(map_get(&ANSWERED, &sd).unwrap_or(0)) < ANSWER_EVERY {
            return Ok(false);
        }
        let Some(own) = crate::bridge_iroh::direct_offer() else { return Ok(false) };
        if !crate::network::Network::have(&sd) {
            return Ok(false);
        }
        map_set(&ANSWERED, &sd);
        crate::feed_net::publish(&ch, &format!("{{\"ra\":1,\"sd\":\"{sd}\",\"id\":\"{own}\",\"ts\":{t}}}"));
        return Ok(false);
    }
    // Antwort: nur, wenn wir selbst gefragt haben
    let id = gs("id");
    if !is_hex(&id, 64) || t.saturating_sub(map_get(&ASKED, &sd).unwrap_or(0)) > 900 {
        return Ok(false);
    }
    if crate::feed_net::endpoint_id().as_deref() == Some(id.as_str()) {
        return Ok(false);
    }
    let mut g = ANS.lock().unwrap_or_else(|e| e.into_inner());
    g.retain(|x| t.saturating_sub(x.2) < TTL);
    if let Some(e) = g.iter_mut().find(|x| x.0 == sd && x.1 == id) {
        e.2 = t;
        return Ok(false);
    }
    if g.len() >= MAX_ANS {
        g.remove(0);
    }
    g.push((sd, id, t));
    Ok(true)
}

/// Seeder, die auf unsere Fragen geantwortet haben (neueste zuerst, höchstens fünf, ohne Doppel).
pub fn seeders() -> Vec<String> {
    let t = now();
    let g = ANS.lock().unwrap_or_else(|e| e.into_inner());
    let mut v: Vec<&(String, String, u64)> = g.iter().filter(|x| t.saturating_sub(x.2) < TTL).collect();
    v.sort_by(|a, b| b.2.cmp(&a.2));
    let mut out: Vec<String> = Vec::new();
    for x in v {
        if !out.contains(&x.1) {
            out.push(x.1.clone());
        }
        if out.len() >= 5 {
            break;
        }
    }
    out
}

pub fn json(sd: &str) -> String {
    let sd = sd.trim().to_ascii_lowercase();
    let t = now();
    let ids: Vec<String> = ANS.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|x| x.0 == sd && t.saturating_sub(x.2) < TTL).map(|x| crate::hub::jstr(&x.1[..16])).collect();
    let asked = t.saturating_sub(map_get(&ASKED, &sd).unwrap_or(0)) < 900 && map_get(&ASKED, &sd).is_some();
    format!(
        "{{\"ok\":true,\"asked\":{asked},\"found\":{},\"ids\":[{}],\"direct\":{}}}",
        ids.len(),
        ids.join(","),
        crate::settings::get("direct_client").as_deref() == Some("1")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn antworten_nur_nach_eigener_frage() {
        let sd = "ab".repeat(48);
        let id = "cd".repeat(32);
        let line = format!("{{\"ra\":1,\"sd\":\"{sd}\",\"id\":\"{id}\",\"ts\":{}}}", now());
        assert_eq!(accept(&line).unwrap(), false);
        assert!(seeders().is_empty());
        map_set(&ASKED, &sd);
        assert_eq!(accept(&line).unwrap(), true);
        assert_eq!(seeders(), vec![id.clone()]);
        assert_eq!(accept(&line).unwrap(), false, "Doppel");
        let alt = format!("{{\"ra\":1,\"sd\":\"{sd}\",\"id\":\"{id}\",\"ts\":1}}");
        assert!(accept(&alt).is_err());
        ANS.lock().unwrap().clear();
    }
}
