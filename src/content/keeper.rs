//! Seltenes sichern: Der Node füllt einen festen Anteil seines Speichers mit Videos, die sonst kaum jemand anbietet.
//!
//!  * Quellen (`rescue_src`): `subs` = Kanäle, denen du folgst; `list` = eigene Liste `rescue_list.csv` (Format von
//!    `--rescue-list`); `top` = am stärksten unterstützte Inhalte des ganzen Netzes.
//!  * Je 20 Einträge fragt er das DHT, wie viele Nodes das Video anbieten, und lädt die mit den wenigsten zuerst. Bieten es mehr
//!    als `rescue_max` an, lässt er es aus (außer bei der eigenen Liste, die holt er ganz). Server, die sich nicht im DHT melden (zum Beispiel die von Odysee), zählen nicht mit.
//!  * Grenzen: `rescue_gb` insgesamt (0 = aus), `rescue_day_gb` am Tag. Das Speicher-Limit gilt immer, für Seltenes wird nie
//!    etwas anderes gelöscht. Geladenes steht in `rescued.tsv` und bleibt, wenn man die Funktion ausschaltet.
//!  * Was der Nutzer von Hand gelöscht hat, holt er nicht zurück.

use crate::stats::json_str;
use std::collections::HashMap;
use std::io::Write;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Mutex;
use std::time::Duration;

const FILE: &str = "rescued.tsv";
const LIST: &str = "rescue_list.csv";
const GB: u64 = 1 << 30;
const PAGE: usize = 20;
/// Einzelne Riesen sollen nicht das ganze Kontingent nehmen.
const MAX_ONE: u64 = 8 * GB;
/// So lange gilt die Antwort des DHT zu einem Video.
const ASK_AGAIN: u64 = 7 * 86_400;

static PORT: AtomicU16 = AtomicU16::new(0);

#[derive(Clone, Debug, PartialEq)]
struct Cand {
    sd: String,
    size: u64,
    title: String,
}

#[derive(Default, Clone)]
struct State {
    note: String,
    current: String,
    asked: u64,
    common: u64,
    failed: u64,
    day: u64,
    day_bytes: u64,
}

static ST: Mutex<Option<State>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    f(ST.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(State::default))
}

fn note(s: &str) {
    with(|x| {
        x.note = s.to_string();
        x.current.clear();
    });
}

fn num(key: &str, default: u64) -> u64 {
    crate::settings::get_u64(key).unwrap_or(default)
}

fn budget() -> u64 {
    if crate::settings::viewer() || !crate::settings::node_on() || crate::droid::hold() {
        return 0;
    }
    num("rescue_gb", 0) * GB
}

struct Saved {
    at: u64,
    sd: String,
    bytes: u64,
    holders: u64,
    title: String,
}

fn parse_saved(t: &str) -> Vec<Saved> {
    t.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.splitn(5, '\t').collect();
            (p.len() == 5 && crate::streams::is_hash(p[1])).then(|| Saved { at: p[0].parse().unwrap_or(0), sd: p[1].into(), bytes: p[2].parse().unwrap_or(0), holders: p[3].parse().unwrap_or(0), title: p[4].into() })
        })
        .collect()
}

/// Was die Funktion geladen hat und noch da ist.
fn saved() -> Vec<Saved> {
    let t = std::fs::read(FILE).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    parse_saved(&t).into_iter().filter(|s| crate::shelf::exists(&s.sd)).collect()
}

/// Alles je Geholte für die Liste „Gesichert“: Zeit, Hash, Bytes, andere Anbieter damals, Titel. Ob es noch da ist, prüft der Aufrufer.
pub fn rows() -> Vec<(u64, String, u64, u64, String)> {
    let t = std::fs::read(FILE).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    parse_saved(&t).into_iter().map(|s| (s.at, s.sd, s.bytes, s.holders, s.title)).collect()
}

/// Alles, was die Funktion geladen hat. Der Node löscht es nie von selbst (siehe pins.rs).
pub fn held() -> Vec<String> {
    let t = std::fs::read(FILE).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    parse_saved(&t).into_iter().map(|s| s.sd).collect()
}

/// Seltenste zuerst, bei Gleichstand das kleinere; was mehr als `max` Nodes haben oder nicht mehr passt, fällt weg.
fn choose(mut v: Vec<(u64, Cand)>, max: u64, mut room: u64) -> Vec<(u64, Cand)> {
    v.retain(|(h, c)| *h <= max && c.size > 0 && c.size <= MAX_ONE);
    v.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.size.cmp(&b.1.size)).then(a.1.sd.cmp(&b.1.sd)));
    v.retain(|(_, c)| {
        let ok = c.size <= room;
        if ok {
            room -= c.size;
        }
        ok
    });
    v
}

/// Eine Zeile aus `rescue_list.csv`: Spalte 4 = Größe, 9 = SD-Hash, ab 10 = "name","titel".
fn list_line(l: &str) -> Option<Cand> {
    let p: Vec<&str> = l.splitn(10, ',').collect();
    let sd = p.get(8)?.trim().to_ascii_lowercase();
    if !crate::streams::is_hash(&sd) {
        return None;
    }
    let title = p.get(9).and_then(|r| r.rsplit_once(",\"")).map(|x| x.1.trim().trim_end_matches('"').replace("\"\"", "\"")).unwrap_or_default();
    Some(Cand { sd, size: p[3].trim().parse().ok()?, title })
}

/// Neue eigene Liste. Übernommen werden nur gültige Zeilen, neu geschrieben im bekannten Format.
pub fn set_list(text: &str) -> Result<usize, String> {
    let mut seen = std::collections::HashSet::new();
    let v: Vec<Cand> = text.lines().filter_map(list_line).filter(|c| c.size > 0 && seen.insert(c.sd.clone())).take(200_000).collect();
    if v.is_empty() {
        return Err("In dieser Liste steht kein Video".into());
    }
    let mut t = String::from(crate::inventory::HEAD);
    for c in &v {
        t.push_str(&format!("0,0,0,{},0,0,,,{},\"\",{}\n", c.size, c.sd, crate::inventory::quoted(&c.title)));
    }
    std::fs::write("rescue_list.csv.tmp", t).and_then(|_| std::fs::rename("rescue_list.csv.tmp", LIST)).map_err(|e| format!("Liste schreiben: {e}"))?;
    Ok(v.len())
}

#[derive(Clone)]
enum Source {
    /// Kanal, bis zu welchem Zeitpunkt (0: von heute an), und der älteste Eintrag, der seitdem kam
    Channel(String, u64, u64),
    List,
    Top(u64, u64),
}

fn sources() -> Vec<Source> {
    let s = crate::settings::get("rescue_src").unwrap_or_else(|| "subs".into());
    let mut v = Vec::new();
    for k in s.split(',') {
        match k {
            "subs" => v.extend(crate::subs_run::ids().into_iter().filter(|i| !crate::modlist::is_blocked(i)).map(|i| Source::Channel(i, 0, 0))),
            "list" => v.push(Source::List),
            "top" => {
                // Halbe Jahre von heute rückwärts bis 2017, damit nicht nur die ganz Großen drankommen
                let mut to = now();
                while to > 1_483_228_800 {
                    v.push(Source::Top(to - 182 * 86_400, to));
                    to -= 182 * 86_400;
                }
            }
            _ => {}
        }
    }
    v
}

fn now() -> u64 {
    crate::blobtrack::now()
}

/// Wo es in einer Quelle weitergeht.
type Place = (Source, usize);

/// Eine Seite einer Quelle, und wo es danach weitergeht (`None`: zu Ende). Der Server prüft nichts, deshalb filtert der Node selbst.
fn page(s: &Source, off: usize) -> Result<(Vec<Cand>, Option<Place>), String> {
    let a = match s {
        Source::List => {
            let t = std::fs::read(LIST).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
            let v: Vec<Cand> = t.lines().filter_map(list_line).skip(off).take(PAGE).collect();
            let next = (!v.is_empty()).then(|| (s.clone(), off + PAGE));
            return Ok((v, next));
        }
        Source::Channel(id, before, _) => crate::hub::passing(|| crate::hub::channel_page(id, off as u64, PAGE, "release_time", *before))?,
        Source::Top(a, b) if off < 400 => crate::hub::passing(|| crate::hub::top_by_amount(*a, *b, off as u64, PAGE))?,
        Source::Top(..) => return Ok((Vec::new(), None)),
    };
    let (empty, to) = (a.items.is_empty(), off + PAGE);
    let next = match s {
        Source::Channel(id, before, old) => {
            let old = a.items.iter().map(|r| r.info.release_time).filter(|t| *t > 0).min().unwrap_or(*old);
            if crate::hub::cut_off(a.total, if empty { off } else { to } as u64, empty) {
                // Weiter reicht die Liste des Suchservers nicht: ab dem ältesten Eintrag neu fragen
                (old > 0 && (*before == 0 || old + 1 < *before)).then(|| (Source::Channel(id.clone(), old + 1, 0), 0))
            } else {
                (!empty && (to as u64) < a.total).then(|| (Source::Channel(id.clone(), *before, old), to))
            }
        }
        _ => (!empty).then(|| (s.clone(), to)),
    };
    let own = matches!(s, Source::Channel(..));
    let v = a
        .items
        .iter()
        .filter(|r| {
            // Aus fremden Kanälen nichts Gesperrtes und nichts für Erwachsene, von Kanälen, denen du folgst, alles
            own || (!r.info.channel_id.as_deref().map(crate::modlist::is_blocked).unwrap_or(true) && !crate::feed_cards::adult(&r.info.tags))
        })
        .filter(|r| r.info.fee.is_none() && r.info.size > 0)
        .map(|r| Cand { sd: r.info.sd_hash.to_ascii_lowercase(), size: r.info.size, title: r.info.title.clone() })
        .filter(|c| crate::streams::is_hash(&c.sd))
        .collect();
    Ok((v, next))
}

/// Freier Platz für diese Funktion: Kontingent, Tagesmenge und Speicher-Limit (mit 1 % Abstand, damit nie Platz gemacht werden muss).
fn room() -> Result<u64, &'static str> {
    let b = budget();
    let have: u64 = saved().iter().map(|s| s.bytes).sum();
    if have >= b {
        return Err("Dein Anteil ist voll");
    }
    let d = now() / 86_400;
    let today = with(|s| {
        if s.day != d {
            (s.day, s.day_bytes) = (d, 0);
        }
        s.day_bytes
    });
    let day = num("rescue_day_gb", 20) * GB;
    if today >= day {
        return Err("Tagesmenge erreicht, morgen geht es weiter");
    }
    let lim = crate::config::NodeConfig::limit_gb() * GB;
    let used = crate::seen::used_by_others();
    let free = (lim - lim / 100).saturating_sub(used);
    if free < 64 << 20 || !crate::resources::room_for(free.min(GB)) {
        return Err("Speicher ist voll. Es wird nichts anderes dafür gelöscht");
    }
    Ok((b - have).min(day - today).min(free))
}

fn wait(secs: u64) {
    for _ in 0..secs {
        if budget() == 0 {
            return;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn work(asked: &mut HashMap<String, (u64, u64)>, cands: Vec<Cand>, all: bool) -> Result<(), &'static str> {
    // Eine eigene Liste ist ausdrücklich gewünscht: alles daraus holen, nur die Seltenen zuerst
    let max = if all { u64::MAX - 1 } else { num("rescue_max", 2) };
    let t = now();
    let mut seen = crate::dellog::by_hand();
    let mut v = Vec::new();
    for c in cands {
        if budget() == 0 {
            return Ok(());
        }
        if !seen.insert(c.sd.clone()) || matches!(crate::streams::info(&c.sd), Some(i) if i.complete()) {
            continue;
        }
        let h = match asked.get(&c.sd) {
            Some((at, h)) if at + ASK_AGAIN > t => {
                if *h == u64::MAX {
                    continue; // neulich vergeblich versucht
                }
                *h
            }
            _ => {
                with(|s| {
                    s.note = "Fragt, wie viele das Video haben".into();
                    s.current = c.title.chars().take(100).collect();
                    s.asked += 1;
                });
                if !crate::dht::wait_ready(Duration::from_secs(60)) {
                    return Err("Wartet auf das DHT");
                }
                let h = crate::dht::count_peers(&c.sd) as u64;
                asked.insert(c.sd.clone(), (t, h));
                if h > max {
                    with(|s| s.common += 1);
                }
                std::thread::sleep(Duration::from_secs(1));
                h
            }
        };
        v.push((h, c));
    }
    for (h, c) in choose(v, max, room()?) {
        if budget() == 0 {
            return Ok(());
        }
        if c.size > room()? || !crate::stats::job_start(&c.sd) {
            continue;
        }
        with(|s| {
            s.note = "Lädt".into();
            s.current = c.title.chars().take(100).collect();
        });
        crate::network::download_job(PORT.load(Ordering::Relaxed), c.sd.clone());
        match crate::streams::info(&c.sd) {
            Some(i) if i.complete() => {
                with(|s| s.day_bytes += i.size);
                let title: String = c.title.chars().map(|x| if x.is_control() { ' ' } else { x }).take(160).collect();
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(FILE) {
                    let _ = writeln!(f, "{}\t{}\t{}\t{h}\t{title}", now(), c.sd, i.size);
                }
            }
            _ => {
                asked.insert(c.sd.clone(), (t, u64::MAX));
                with(|s| s.failed += 1);
            }
        }
    }
    Ok(())
}

pub fn start(port: u16) {
    PORT.store(port, Ordering::Relaxed);
    crate::thr::spawn(|| {
        let mut asked: HashMap<String, (u64, u64)> = HashMap::new();
        loop {
            if budget() == 0 {
                std::thread::sleep(Duration::from_secs(3));
                continue;
            }
            // Alle Quellen reihum, je eine Seite: Kein großer Kanal verdrängt die kleinen.
            let mut src: Vec<(Source, usize)> = sources().into_iter().map(|s| (s, 0)).collect();
            if src.is_empty() {
                note("Folge zuerst einem Kanal oder wähle eine andere Quelle");
                wait(30);
                continue;
            }
            let sig = settings_sig();
            while !src.is_empty() && budget() > 0 && sig == settings_sig() {
                let mut keep = Vec::new();
                for (s, off) in src {
                    if budget() == 0 || sig != settings_sig() {
                        break;
                    }
                    if let Err(e) = room() {
                        note(e);
                        wait(600);
                        keep.push((s, off));
                        continue;
                    }
                    match page(&s, off) {
                        Ok((c, next)) => {
                            let r = work(&mut asked, c, matches!(s, Source::List));
                            if let Err(e) = r {
                                note(e);
                                wait(60);
                                keep.push((s, off)); // dieselbe Seite noch einmal
                            } else {
                                keep.extend(next);
                            }
                        }
                        Err(_) => {
                            note("Der Suchserver antwortet nicht");
                            wait(60);
                            keep.push((s, off));
                        }
                    }
                }
                src = keep;
                asked.retain(|_, (t, _)| *t + ASK_AGAIN > now());
            }
            if budget() > 0 && sig == settings_sig() {
                note("Alles durchgesehen, nächste Runde in 6 Stunden");
                for _ in 0..720 {
                    if budget() == 0 || sig != settings_sig() {
                        break;
                    }
                    std::thread::sleep(Duration::from_secs(30));
                }
            }
        }
    });
}

fn settings_sig() -> String {
    format!("{:?}{}", crate::settings::get("rescue_src"), num("rescue_max", 2))
}

pub fn json() -> String {
    let s = with(|s| s.clone());
    let v = saved();
    let rows: Vec<String> = v.iter().rev().take(50).map(|x| format!("{{\"t\":{},\"sd\":\"{}\",\"bytes\":{},\"holders\":{},\"title\":{}}}", x.at, x.sd, x.bytes, x.holders, json_str(&x.title))).collect();
    format!(
        "{{\"ok\":true,\"gb\":{},\"day_gb\":{},\"max\":{},\"src\":{},\"off\":{},\"list\":{},\"note\":{},\"current\":{},\"asked\":{},\"common\":{},\"failed\":{},\"day_bytes\":{},\"count\":{},\"bytes\":{},\"items\":[{}]}}",
        num("rescue_gb", 0),
        num("rescue_day_gb", 20),
        num("rescue_max", 2),
        json_str(&crate::settings::get("rescue_src").unwrap_or_else(|| "subs".into())),
        crate::settings::viewer() || !crate::settings::node_on(),
        std::path::Path::new(LIST).exists(),
        json_str(&s.note),
        json_str(&s.current),
        s.asked,
        s.common,
        s.failed,
        if s.day == now() / 86_400 { s.day_bytes } else { 0 },
        v.len(),
        v.iter().map(|x| x.bytes).sum::<u64>(),
        rows.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(sd: &str, size: u64) -> Cand {
        Cand { sd: sd.into(), size, title: String::new() }
    }

    #[test]
    fn seltenste_zuerst_und_nie_ueber_die_grenze() {
        let v = vec![(1, c("a", 50)), (0, c("b", 70)), (9, c("c", 1)), (0, c("d", 40)), (2, c("e", 10)), (0, c("g", MAX_ONE + 1)), (0, c("n", 0))];
        let r: Vec<String> = choose(v.clone(), 2, 1000).into_iter().map(|x| x.1.sd).collect();
        assert_eq!(r, ["d", "b", "a", "e"]);
        // Platz für 60: d (40) passt, b und a nicht mehr, e (10) noch
        let r: Vec<String> = choose(v, 2, 60).into_iter().map(|x| x.1.sd).collect();
        assert_eq!(r, ["d", "e"]);
    }

    #[test]
    fn liste_lesen() {
        let sd = "ab".repeat(48);
        let l = format!("1,2.00,3.00,12345,0.01,1600000000,{},{},{sd},\"name\",\"Ein \"\"Titel\"\", mit Komma\"", "1".repeat(40), "2".repeat(40));
        assert_eq!(list_line(&l), Some(Cand { sd: sd.clone(), size: 12345, title: "Ein \"Titel\", mit Komma".into() }));
        assert_eq!(list_line("rank,support_lbc,own_plus_support_lbc,size_bytes,cum_gb,release_time,claim_id,channel_id,sd_hash,name,title"), None);
        assert_eq!(list_line("kaputt"), None);
        assert_eq!(parse_saved(&format!("5\t{sd}\t7\t1\tT\nx\n")).len(), 1);
    }
}
