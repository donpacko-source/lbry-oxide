//! Gibt es eine neuere Version von LBRY Oxide? Der Node sieht einmal am Tag nach und sagt es weiter. Er lädt und installiert nichts.
//!
//!  * Zuerst im LBRY-Netz: die Einträge des Projekts im Kanal des Entwicklers. Es zählt nur, was dieser Kanal unterschrieben hat.
//!  * Steht dort nichts: die Adresse „neueste Version“ bei GitHub. Gelesen wird nur die Nummer in der Weiterleitung.
//!  * Abschaltbar (`update_hint`). Nodes aus Update-Paketen (Nummer wie „m109“) sind den Veröffentlichungen voraus und fragen nicht.
//!
//! Der Stand steht in `newver.tsv`, damit ein Neustart nicht jedes Mal neu fragt.

use crate::stats::json_str as q;
use std::cmp::Ordering;
use std::sync::Mutex;
use std::time::Duration;

const FILE: &str = "newver.tsv";
const PROJECT: &str = "LBRY Oxide";
const REPO: &str = "donpacko-source/lbry-oxide";
/// Kanal, in dem LBRY Oxide erscheint (Claim-ID). Leer: Es gibt dort noch nichts, gefragt wird nur GitHub.
const CHANNEL: &str = "";
const DAY: u64 = 86_400;
const RETRY: u64 = 6 * 3600;

#[derive(Clone, Default, Debug, PartialEq)]
struct State {
    /// neueste bekannte Version und woher sie kommt: "lbry" oder "github"
    version: String,
    via: String,
    /// zuletzt erfolgreich nachgesehen, und zuletzt versucht
    checked: u64,
    tried: u64,
}

static ST: Mutex<Option<State>> = Mutex::new(None);

fn parse(t: &str) -> State {
    let f: Vec<&str> = t.trim_end_matches(['\n', '\r']).split('\t').collect();
    if f.len() != 4 {
        return State::default();
    }
    State { version: f[0].into(), via: f[1].into(), checked: f[2].parse().unwrap_or(0), tried: f[3].parse().unwrap_or(0) }
}

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(|| parse(&std::fs::read_to_string(FILE).unwrap_or_default())))
}

fn save(s: &State) {
    let tmp = format!("{FILE}.tmp");
    let _ = std::fs::write(&tmp, format!("{}\t{}\t{}\t{}\n", s.version, s.via, s.checked, s.tried)).and_then(|_| std::fs::rename(&tmp, FILE));
}

/// Nummer einer fertigen Version: „0.7.8“ oder „v0.7.8“. Vorabversionen wie „0.8.0-rc1“ gelten nicht.
fn number(v: &str) -> Option<Vec<u64>> {
    let v = v.trim();
    let p: Vec<u64> = v.strip_prefix(['v', 'V']).unwrap_or(v).split('.').map(|x| x.parse().ok().filter(|_| x.len() < 7)).collect::<Option<_>>()?;
    (2..=4).contains(&p.len()).then_some(p)
}

fn compare(a: &[u64], b: &[u64]) -> Ordering {
    let at = |v: &[u64], i: usize| v.get(i).copied().unwrap_or(0);
    (0..a.len().max(b.len())).map(|i| at(a, i).cmp(&at(b, i))).find(|o| o.is_ne()).unwrap_or(Ordering::Equal)
}

fn newer(v: &str, than: &str) -> bool {
    matches!((number(v), number(than)), (Some(a), Some(b)) if compare(&a, &b) == Ordering::Greater)
}

/// Die eigene Version, wenn dieser Node aus einer Veröffentlichung stammt.
fn own() -> Option<&'static str> {
    Some(crate::resources::version().0).filter(|v| number(v).is_some())
}

/// Version aus der Beschreibung eines Eintrags (Block „--- Release ---“, siehe docs/RELEASES), wenn er zu unserem Projekt gehört und nicht
/// zurückgezogen ist. Einträge mit `Type:` sind README oder Quellcode.
fn release_of(description: &str) -> Option<String> {
    let block = description.rsplit_once("--- Release ---")?.1;
    let get = |k: &str| {
        block.lines().take_while(|l| !l.trim().eq_ignore_ascii_case("changes:")).find_map(|l| l.split_once(':').filter(|(a, _)| a.trim().eq_ignore_ascii_case(k)).map(|(_, v)| v.trim().to_string()))
    };
    let key = |s: &str| s.to_lowercase().split(|c: char| c == '-' || c == '_' || c.is_whitespace()).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
    if key(&get("Project")?) != key(PROJECT) || get("Type").is_some_and(|t| !t.is_empty()) || get("Status").is_some_and(|s| s.eq_ignore_ascii_case("withdrawn")) {
        return None;
    }
    get("Version").filter(|v| number(v).is_some())
}

fn newest(v: impl Iterator<Item = String>) -> Option<String> {
    v.filter_map(|v| Some((number(&v)?, v))).max_by(|a, b| compare(&a.0, &b.0)).map(|(_, v)| v)
}

fn from_lbry() -> Result<Option<String>, String> {
    if CHANNEL.is_empty() {
        return Ok(None);
    }
    let a = crate::hub::channel_page_t(CHANNEL, 0, crate::hub::MAX_SEARCH, "release_time", 0, "files")?;
    Ok(newest(a.items.iter().filter(|r| crate::hub::signed(r)).filter_map(|r| release_of(&r.info.description))))
}

/// `…/releases/latest` leitet auf `…/releases/tag/v0.7.8` weiter. Mehr als diese Adresse wird nicht gelesen.
fn from_github() -> Result<Option<String>, String> {
    let test = crate::relbatch::test_base();
    let base = test.as_deref().unwrap_or("https://github.com");
    let url = format!("{base}/{REPO}/releases/latest");
    let mut r = crate::http::Request::get(&url);
    r.method = "HEAD";
    r.timeout = Duration::from_secs(20);
    r.allow_http = test.is_some();
    r.headers.push(("User-Agent", "lbry-oxide".into()));
    let a = crate::http::send(&r)?;
    let to = a.head.header("location").unwrap_or("");
    match a.head.status {
        301 | 302 | 307 | 308 => Ok(to.rsplit_once("/releases/tag/").map(|x| x.1.trim_start_matches(['v', 'V']).to_string()).filter(|v| number(v).is_some())),
        s => Err(format!("GitHub antwortet mit {s}")),
    }
}

/// Jetzt nachsehen. Antwortet nur eine der beiden Stellen, reicht das.
fn look() -> Result<(), String> {
    let lbry = from_lbry();
    let (found, via) = match lbry {
        Ok(Some(v)) => (Ok(Some(v)), "lbry"),
        _ => (from_github(), "github"),
    };
    let now = crate::stats::now();
    with(|s| {
        s.tried = now;
        let r = found.map(|v| {
            s.checked = now;
            if let Some(v) = v {
                s.version = v;
                s.via = via.into();
            }
        });
        save(s);
        r
    })
}

pub fn enabled() -> bool {
    crate::settings::get("update_hint").as_deref() != Some("0")
}

/// Wann wieder nachgesehen wird: einen Tag nach dem letzten Mal, nach einem Fehlversuch nach sechs Stunden.
fn due(s: &State, now: u64) -> bool {
    // Eine Uhr, die zurückgestellt wurde, soll die Prüfung nicht für immer anhalten
    let past = |t: u64, d: u64| now < t || now - t >= d;
    past(s.checked, DAY) && past(s.tried, RETRY)
}

/// Eigene Version, falls sie eine richtige Nummer hat, und die neuere, falls es eine gibt.
pub fn numbers() -> (Option<String>, Option<String>) {
    let own = own();
    let v = with(|s| s.version.clone());
    let new = own.is_some_and(|o| newer(&v, o));
    (own.map(|o| o.to_string()), new.then_some(v))
}

pub fn start() {
    if own().is_none() {
        return;
    }
    crate::thr::spawn(|| {
        // Nicht mitten im Start, und nicht alle Nodes zur selben Zeit
        std::thread::sleep(Duration::from_secs(120 + crate::stats::now() % 180));
        loop {
            if enabled() && due(&with(|s| s.clone()), crate::stats::now()) {
                let _ = look();
            }
            std::thread::sleep(Duration::from_secs(1800));
        }
    });
}

pub fn json() -> String {
    let s = with(|s| s.clone());
    let own = own();
    let new = own.is_some_and(|o| newer(&s.version, o));
    // Auf LBRY führt der Weg zur Projektseite in der App, sonst zur Seite bei GitHub
    let lbry = s.via == "lbry";
    format!(
        "{{\"ok\":true,\"on\":{},\"own\":{},\"version\":{},\"newer\":{},\"via\":{},\"checked\":{},\"project\":{},\"channel\":{},\"url\":{}}}",
        enabled() && own.is_some(),
        q(own.unwrap_or("")),
        q(&s.version),
        enabled() && new,
        q(&s.via),
        s.checked,
        q(PROJECT),
        q(if lbry { CHANNEL } else { "" }),
        q(&if lbry { String::new() } else { format!("https://github.com/{REPO}/releases/latest") })
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nur_eine_fertige_hoehere_nummer_ist_neuer() {
        for (a, b, want) in [("0.7.8", "0.7.7", true), ("v0.7.10", "0.7.9", true), ("0.8", "0.7.9", true), ("1.0.0", "0.9.9", true), ("0.7.7", "0.7.7", false), ("0.7", "0.7.0", false), ("0.7.6", "0.7.7", false), ("0.8.0-rc1", "0.7.7", false), ("", "0.7.7", false), ("9999999999.1", "0.7.7", false), ("0.7.8", "m109", false)] {
            assert_eq!(newer(a, b), want, "{a} gegen {b}");
        }
        assert_eq!(newest(["0.7.9", "0.7.10", "0.8.0-beta", "Unsinn"].map(String::from).into_iter()).as_deref(), Some("0.7.10"));
    }

    #[test]
    fn eintraege_im_kanal() {
        let d = |x: &str| format!("Text\n--- Release --- im Text\n\n--- Release ---\n{x}\nChanges:\nVersion: 9.9.9");
        assert_eq!(release_of(&d("Project: LBRY Oxide\nVersion: 0.7.8\nOS: Windows")).as_deref(), Some("0.7.8"));
        assert_eq!(release_of(&d("Project: lbry-oxide\nVersion: v0.7.8")).as_deref(), Some("v0.7.8"));
        for x in ["Project: Anderes\nVersion: 1.0", "Project: LBRY Oxide\nVersion: 0.7.8\nStatus: withdrawn", "Project: LBRY Oxide\nVersion: 0.7.8\nType: Source", "Project: LBRY Oxide", "Version: 0.7.8"] {
            assert_eq!(release_of(&d(x)), None, "{x}");
        }
        assert_eq!(release_of("Project: LBRY Oxide\nVersion: 0.7.8"), None, "ohne Block");
    }

    #[test]
    fn einmal_am_tag_und_nach_einem_fehler_nach_sechs_stunden() {
        let s = |checked, tried| State { checked, tried, ..State::default() };
        assert!(due(&s(0, 0), 1_000_000));
        assert!(!due(&s(1_000_000, 1_000_000), 1_000_000 + DAY - 1) && due(&s(1_000_000, 1_000_000), 1_000_000 + DAY));
        assert!(!due(&s(0, 1_000_000), 1_000_000 + RETRY - 1) && due(&s(0, 1_000_000), 1_000_000 + RETRY));
        assert!(due(&s(2_000_000, 2_000_000), 1_000_000), "Uhr zurückgestellt");
        let a = State { version: "0.7.8".into(), via: "github".into(), checked: 5, tried: 6 };
        assert_eq!(parse(&format!("{}\t{}\t{}\t{}\n", a.version, a.via, a.checked, a.tried)), a);
        assert_eq!(parse("kaputt"), State::default());
    }
}
