//! Sperrliste für Kanäle: eigene Sperren und Sperren, die ein selbst gewählter Moderator-Kanal veröffentlicht.
//! Ein Moderator schreibt dazu einen normalen, signierten Feed-Beitrag mit "#sperre <Kanal-ID> [Grund]"
//! (aufheben mit "#entsperre <Kanal-ID>"). Es zählt nur, wenn du den Moderator-Kanal ausdrücklich eingetragen hast.
//! Eigene Entscheidungen haben Vorrang: Was du selbst freigegeben hast, sperrt ein Moderator nicht wieder.

use std::collections::HashMap;
use std::sync::Mutex;

const FILE: &str = "blocked.tsv";
const MAX_ENTRIES: usize = 5000;

#[derive(Clone)]
struct Entry {
    name: String,
    ts: u64,
    /// 'b' = gesperrt, 'u' = von dir freigegeben (merkt sich, dass Moderatoren das nicht überstimmen)
    state: char,
    /// "me" oder die Kanal-ID des Moderators
    source: String,
    reason: String,
}

static M: Mutex<Option<HashMap<String, Entry>>> = Mutex::new(None);

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_string()
}

fn is_ch(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn load() -> HashMap<String, Entry> {
    let mut m = HashMap::new();
    for l in std::fs::read_to_string(FILE).unwrap_or_default().lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() >= 6 && is_ch(f[0]) {
            m.insert(
                f[0].to_string(),
                Entry { name: f[1].to_string(), ts: f[2].parse().unwrap_or(0), state: if f[3] == "u" { 'u' } else { 'b' }, source: f[4].to_string(), reason: f[5].to_string() },
            );
        }
    }
    m
}

fn save(m: &HashMap<String, Entry>) {
    let mut v: Vec<(&String, &Entry)> = m.iter().collect();
    v.sort_by(|a, b| a.1.ts.cmp(&b.1.ts));
    let txt: String = v.iter().map(|(k, e)| format!("{k}\t{}\t{}\t{}\t{}\t{}\n", e.name, e.ts, e.state, e.source, e.reason)).collect();
    let tmp = format!("{FILE}.tmp");
    if std::fs::write(&tmp, txt).is_ok() {
        let _ = std::fs::rename(&tmp, FILE);
    }
}

fn with<R>(f: impl FnOnce(&mut HashMap<String, Entry>) -> R) -> R {
    let mut g = M.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(load);
    f(m)
}

pub fn is_blocked(ch: &str) -> bool {
    with(|m| m.get(&ch.to_ascii_lowercase()).map(|e| e.state == 'b').unwrap_or(false))
}

/// Kanal sperren. `source` = "me" oder Kanal-ID eines Moderators.
pub fn block(ch: &str, name: &str, reason: &str, source: &str) -> Result<(), String> {
    let ch = ch.trim().to_ascii_lowercase();
    if !is_ch(&ch) {
        return Err("Kanal-ID ungültig (40 Hex-Zeichen)".into());
    }
    let changed = with(|m| {
        if let Some(e) = m.get(&ch) {
            // Moderatoren überstimmen weder eine eigene Freigabe noch eine eigene Sperre
            if source != "me" && (e.state == 'u' || e.source == "me") {
                return false;
            }
        }
        if m.len() >= MAX_ENTRIES && !m.contains_key(&ch) {
            return false;
        }
        let old_name = m.get(&ch).map(|e| e.name.clone()).unwrap_or_default();
        let name = if name.trim().is_empty() { old_name } else { clean(name, 100) };
        m.insert(ch.clone(), Entry { name, ts: now(), state: 'b', source: clean(source, 40), reason: clean(reason, 200) });
        save(m);
        true
    });
    if changed {
        crate::plive::purge_channel(&ch);
    }
    Ok(())
}

/// Eigene Freigabe (oder Rücknahme einer Moderator-Sperre durch dich).
pub fn unblock(ch: &str) -> Result<(), String> {
    let ch = ch.trim().to_ascii_lowercase();
    if !is_ch(&ch) {
        return Err("Kanal-ID ungültig (40 Hex-Zeichen)".into());
    }
    with(|m| {
        let name = m.get(&ch).map(|e| e.name.clone()).unwrap_or_default();
        m.insert(ch, Entry { name, ts: now(), state: 'u', source: "me".into(), reason: String::new() });
        save(m);
    });
    Ok(())
}

pub fn list_json() -> String {
    use crate::hub::jstr;
    let items: Vec<String> = with(|m| {
        let mut v: Vec<(&String, &Entry)> = m.iter().filter(|(_, e)| e.state == 'b').collect();
        v.sort_by(|a, b| b.1.ts.cmp(&a.1.ts));
        v.iter().map(|(k, e)| format!("{{\"ch\":{},\"name\":{},\"ts\":{},\"source\":{},\"reason\":{}}}", jstr(k), jstr(&e.name), e.ts, jstr(&e.source), jstr(&e.reason))).collect()
    });
    format!("{{\"ok\":true,\"items\":[{}],\"mods\":{}}}", items.join(","), jstr(&crate::settings::get("mod_follow").unwrap_or_default()))
}

/// Text eines Moderator-Beitrags lesen: (sperren?, Kanal-ID, Grund)
pub fn parse_mod_text(text: &str) -> Option<(bool, String, String)> {
    let t = text.trim();
    let (block, rest) = if let Some(r) = t.strip_prefix("#sperre ") {
        (true, r)
    } else if let Some(r) = t.strip_prefix("#entsperre ") {
        (false, r)
    } else {
        return None;
    };
    let mut it = rest.trim().splitn(2, char::is_whitespace);
    let id = it.next().unwrap_or("").to_ascii_lowercase();
    if !is_ch(&id) {
        return None;
    }
    Some((block, id, it.next().unwrap_or("").trim().to_string()))
}

/// Ein neu angenommener Feed-Beitrag: gilt er als Sperre eines eingetragenen Moderators?
pub fn apply_mod_post(author_ch: &str, text: &str) {
    let author = author_ch.to_ascii_lowercase();
    let mods = crate::settings::get("mod_follow").unwrap_or_default();
    if !mods.split(|c: char| c == ',' || c.is_whitespace()).any(|x| x == author) {
        return;
    }
    let Some((blk, id, reason)) = parse_mod_text(text) else { return };
    if blk {
        let _ = block(&id, "", &reason, &author);
    } else {
        let mine = with(|m| m.get(&id).map(|e| e.state == 'b' && e.source == author).unwrap_or(false));
        if mine {
            let _ = unblock_by_mod(&id);
        }
    }
}

fn unblock_by_mod(ch: &str) -> Result<(), String> {
    with(|m| {
        m.remove(ch);
        save(m);
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moderator_text() {
        let id = "0102030405060708090a0b0c0d0e0f1011121314";
        assert_eq!(parse_mod_text(&format!("#sperre {id} Spam")), Some((true, id.into(), "Spam".into())));
        assert_eq!(parse_mod_text(&format!("  #entsperre {}", id.to_uppercase())), Some((false, id.into(), String::new())));
        assert_eq!(parse_mod_text("#sperre abc"), None);
        assert_eq!(parse_mod_text("hallo"), None);
    }
}
