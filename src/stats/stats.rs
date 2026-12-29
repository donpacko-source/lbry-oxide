//! Zähler und Messwerte für die Weboberfläche. Nur std, keine Abhängigkeiten.
//! Alles liegt im Speicher und beginnt bei jedem Start bei null. Was über einen Neustart hinweg gelten soll, kommt aus `served.rs`.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[derive(Default, Clone)]
struct PeerStat {
    sessions: u64,
    /// Fragen nach Videos
    valid: u64,
    /// Frage, die nur andere LBRY Oxide stellen: "feed" (Einstieg in den Feed) oder "census" (Zensus), sonst leer
    oxide: &'static str,
    blobs: u64,
    bytes: u64,
    /// wollte etwas, das hier nicht liegt
    missed: u64,
    /// hat mitten im Stück aufgehört, zum Beispiel weil eine andere Quelle schneller war
    cut: u64,
    last: u64,
}

/// Wer war da? Ein Scanner stellt keine Frage, der eigene Node (Umweg über die eigene Internet-Adresse) zählt nicht mit.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Who {
    Peer,
    Oxide,
    Scanner,
    Own,
}

struct Reach {
    at: u64,
    state: &'static str, // ok | fehlt | keine_sd | aus
    detail: String,
}

struct Job {
    hash: String,
    state: String,
    at: u64,
    running: bool,
    /// So viele von `total` Stücken sind da. `total` 0: Die Beschreibung des Videos fehlt noch.
    have: usize,
    total: usize,
}

#[derive(Default)]
struct Inner {
    started: u64,
    sessions_total: u64,
    sessions_peer: u64,
    sessions_scanner: u64,
    blobs_sent: u64,
    bytes_sent: u64,
    blobs_missed: u64,
    last_delivery: u64,
    peers: HashMap<String, PeerStat>,
    announce_at: u64,
    announce_ok_total: u64,
    announce_last_batch: (u64, u64),
    announce_wanted: u64,
    announce_open: u64,
    reach: Option<Reach>,
    jobs: Vec<Job>,
}

static S: OnceLock<Mutex<Inner>> = OnceLock::new();

fn with<R>(f: impl FnOnce(&mut Inner) -> R) -> R {
    let m = S.get_or_init(|| Mutex::new(Inner { started: now(), ..Default::default() }));
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut g)
}

/// Adresse ohne Port. Auch für IPv6 (`[2001:db8::1]:4444`), und IPv4 im IPv6-Kleid (`[::ffff:1.2.3.4]:4444`) wird wieder IPv4.
fn ip_only(addr: &str) -> String {
    if let Some((v6, _)) = addr.strip_prefix('[').and_then(|a| a.split_once(']')) {
        return v6.strip_prefix("::ffff:").filter(|a| a.contains('.')).unwrap_or(v6).to_string();
    }
    match addr.rfind(':') {
        Some(i) if addr.matches(':').count() == 1 => addr[..i].to_string(),
        _ => addr.to_string(),
    }
}

fn prune_peers(i: &mut Inner) {
    while i.peers.len() > 500 {
        let oldest = i.peers.iter().min_by_key(|(_, p)| p.last).map(|(k, _)| k.clone());
        match oldest {
            Some(k) => {
                i.peers.remove(&k);
            }
            None => break,
        }
    }
}

/// Eine eingehende TCP-Verbindung wurde angenommen.
pub fn session_open(addr: &str) {
    let ip = ip_only(addr);
    with(|i| {
        i.sessions_total += 1;
        let p = i.peers.entry(ip).or_default();
        p.sessions += 1;
        p.last = now();
        prune_peers(i);
    });
}

fn peer(addr: &str, f: impl FnOnce(&mut PeerStat)) {
    let ip = ip_only(addr);
    with(|i| {
        let p = i.peers.entry(ip).or_default();
        p.last = now();
        f(p);
    });
}

/// Die erste Frage nach einem Video in dieser Verbindung (Blob oder Verfügbarkeit).
pub fn session_valid(addr: &str) {
    peer(addr, |p| p.valid += 1);
}

/// Ein anderes LBRY Oxide fragt nach dem Einstieg in den Feed ("feed") oder nach dem Zensus-Bericht ("census").
pub fn session_oxide(addr: &str, what: &'static str) {
    peer(addr, |p| p.oxide = what);
}

/// Die Verbindung wurde beendet.
pub fn session_close(who: Who) {
    with(|i| match who {
        Who::Peer => i.sessions_peer += 1,
        Who::Scanner => i.sessions_scanner += 1,
        Who::Oxide | Who::Own => {}
    });
}

pub fn blob_sent(addr: &str, bytes: u64) {
    let ip = ip_only(addr);
    let t = now();
    with(|i| {
        i.blobs_sent += 1;
        i.bytes_sent += bytes;
        i.last_delivery = t;
        let p = i.peers.entry(ip).or_default();
        p.blobs += 1;
        p.bytes += bytes;
        p.last = t;
    });
}

/// Summe aller gesendeten Blob-Bytes seit dem Start.
pub fn bytes_sent_total() -> u64 {
    with(|i| i.bytes_sent)
}

/// Zähler seit Programmstart: [Blobs, Bytes, echte Verbindungen, Scanner, nicht vorhanden].
pub fn totals() -> [u64; 5] {
    with(|i| [i.blobs_sent, i.bytes_sent, i.sessions_peer, i.sessions_scanner, i.blobs_missed])
}

/// Jemand wollte ein Stück, das hier nicht liegt.
pub fn blob_missed(addr: &str) {
    peer(addr, |p| p.missed += 1);
    with(|i| i.blobs_missed += 1);
}

/// Jemand hat mitten im Stück aufgehört.
pub fn blob_cut(addr: &str) {
    peer(addr, |p| p.cut += 1);
}

/// Wann zuletzt etwas ausgeliefert wurde, 0 = seit dem Start noch nichts.
pub fn last_delivery() -> u64 {
    with(|i| i.last_delivery)
}

/// Ergebnis eines Ankündigungs-Durchgangs.
pub fn announced(ok: u64, batch: u64, wanted: u64, open: u64) {
    with(|i| {
        i.announce_at = now();
        i.announce_ok_total += ok;
        i.announce_last_batch = (ok, batch);
        i.announce_wanted = wanted;
        i.announce_open = open;
    });
}

pub fn reach_set(state: &'static str, detail: &str) {
    with(|i| i.reach = Some(Reach { at: now(), state, detail: detail.to_string() }));
}

/// Startet einen Download-Auftrag. `false`, wenn für diesen Hash schon einer läuft oder der Nutzer ihn angehalten hat.
pub fn job_start(hash: &str) -> bool {
    if crate::pause::is(hash) {
        return false;
    }
    with(|i| {
        if i.jobs.iter().any(|j| j.hash == hash && j.running) {
            return false;
        }
        i.jobs.retain(|j| j.hash != hash);
        i.jobs.push(Job { hash: hash.to_string(), state: "gestartet".into(), at: now(), running: true, have: 0, total: 0 });
        // Nur beendete fallen heraus: Was noch lädt, soll die Oberfläche auch bei 30 Downloads zugleich zeigen
        while i.jobs.len() > 10 {
            let Some(old) = i.jobs.iter().position(|j| !j.running) else { break };
            i.jobs.remove(old);
        }
        true
    })
}

/// Hashes aller Downloads, die gerade laufen.
pub fn running_hashes() -> Vec<String> {
    with(|i| i.jobs.iter().filter(|j| j.running).map(|j| j.hash.clone()).collect())
}

pub fn job_state(hash: &str, state: &str, running: bool) {
    with(|i| {
        if let Some(j) = i.jobs.iter_mut().find(|j| j.hash == hash) {
            j.state = state.to_string();
            j.at = now();
            j.running = running;
        }
    });
}

/// Wie weit ein Download ist, für den Knopf in der Oberfläche.
pub fn job_part(hash: &str, have: usize, total: usize) {
    with(|i| {
        if let Some(j) = i.jobs.iter_mut().find(|j| j.hash == hash) {
            (j.have, j.total) = (have, total);
        }
    });
}

/// Ein Stück mehr ist da.
pub fn job_got(hash: &str) {
    with(|i| {
        if let Some(j) = i.jobs.iter_mut().find(|j| j.hash == hash) {
            j.have = (j.have + 1).min(j.total);
        }
    });
}

/// Das Video wurde gelöscht.
pub fn job_drop(hash: &str) {
    with(|i| i.jobs.retain(|j| j.hash != hash));
}

pub fn json_str(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Alle Zähler als JSON-Objektinhalt (ohne äußere Klammern), zum Einbetten in /api/status.
pub fn snapshot_fields() -> String {
    let day = crate::served::day();
    let hours: Vec<String> = day.hours.iter().map(|h| format!("[{},{}]", h[0], h[1])).collect();
    let own: Vec<String> = crate::dht::own_ips().iter().map(|a| a.to_string()).collect();
    let held = crate::pause::jobs();
    with(|i| {
        let t = now();
        // Der eigene Node steht nur da, wenn er wirklich etwas geholt hat (ein zweites Gerät am selben Anschluss)
        let mut peers: Vec<(&String, &PeerStat)> = i.peers.iter().filter(|(ip, p)| p.blobs > 0 || !own.contains(ip)).collect();
        peers.sort_by_key(|(_, p)| std::cmp::Reverse(p.last));
        let peers_json: Vec<String> = peers
            .iter()
            .take(12)
            .map(|(ip, p)| {
                format!(
                    "{{\"ip\":{},\"role\":\"{}\",\"oxide\":\"{}\",\"sessions\":{},\"blobs\":{},\"bytes\":{},\"missed\":{},\"cut\":{},\"ago\":{}}}",
                    json_str(ip),
                    if p.valid > 0 { "peer" } else if !p.oxide.is_empty() { "oxide" } else { "scanner" },
                    p.oxide,
                    p.sessions,
                    p.blobs,
                    p.bytes,
                    p.missed,
                    p.cut,
                    t.saturating_sub(p.last)
                )
            })
            .collect();
        let reach = match &i.reach {
            Some(r) => format!(
                "{{\"state\":{},\"detail\":{},\"ago\":{}}}",
                json_str(r.state),
                json_str(&r.detail),
                t.saturating_sub(r.at)
            ),
            None => "{\"state\":\"offen\",\"detail\":\"\",\"ago\":0}".to_string(),
        };
        let jobs: Vec<String> = i
            .jobs
            .iter()
            .rev()
            .map(|j| {
                format!(
                    "{{\"hash\":{},\"state\":{},\"running\":{},\"have\":{},\"total\":{},\"ago\":{}}}",
                    json_str(&j.hash),
                    json_str(&j.state),
                    j.running,
                    j.have,
                    j.total,
                    t.saturating_sub(j.at)
                )
            })
            .chain(held)
            .collect();
        format!(
            "\"uptime\":{},\"traffic\":{{\"sessions\":{},\"peers\":{},\"scanner\":{},\"blobs\":{},\"bytes\":{},\"missed\":{},\"last_delivery_ago\":{},\"day\":{},\"hours\":[{}],\"peer_list\":[{}]}},\"announce\":{{\"ago\":{},\"ok_total\":{},\"last_ok\":{},\"last_batch\":{},\"wanted\":{},\"open\":{}}},\"reach\":{},\"jobs\":[{}]",
            t.saturating_sub(i.started),
            i.sessions_total,
            i.sessions_peer,
            i.sessions_scanner,
            i.blobs_sent,
            i.bytes_sent,
            i.blobs_missed,
            if day.last == 0 { -1 } else { t.saturating_sub(day.last) as i64 },
            day.json(),
            hours.join(","),
            peers_json.join(","),
            if i.announce_at == 0 { -1 } else { t.saturating_sub(i.announce_at) as i64 },
            i.announce_ok_total,
            i.announce_last_batch.0,
            i.announce_last_batch.1,
            i.announce_wanted,
            i.announce_open,
            reach,
            jobs.join(",")
        )
    })
}

// ---- Auslieferungen je Blob (für den Herzschlag der Videos) ----

const DELIV_MAX: usize = 6000;
static DELIV: Mutex<Option<std::collections::HashMap<String, (u32, u64, u64)>>> = Mutex::new(None);

/// Merkt, dass `hash` gerade an jemanden ausgeliefert wurde: (Anzahl im Fenster, Fensterstart, zuletzt).
pub fn blob_hash_sent(hash: &str) {
    let t = now();
    if let Ok(mut g) = DELIV.lock() {
        let m = g.get_or_insert_with(Default::default);
        if m.len() >= DELIV_MAX && !m.contains_key(hash) {
            let cut = t.saturating_sub(3600);
            m.retain(|_, v| v.2 >= cut);
            if m.len() >= DELIV_MAX {
                m.clear();
            }
        }
        let e = m.entry(hash.to_string()).or_insert((0, t, t));
        if t.saturating_sub(e.1) > 3600 {
            *e = (0, t, t);
        }
        e.0 += 1;
        e.2 = t;
    }
}

/// Anzahl Auslieferungen in der letzten Stunde (ungefähr) und Sekunden seit der letzten, je Blob.
pub fn deliveries_of(hash: &str) -> Option<(u32, u64)> {
    let t = now();
    let g = DELIV.lock().ok()?;
    let e = g.as_ref()?.get(hash)?;
    if t.saturating_sub(e.2) > 3600 {
        return None;
    }
    Some((e.0, t.saturating_sub(e.2)))
}

/// Alle Blobs mit Auslieferung in der letzten Stunde: (Hash, Anzahl, Sekunden seit der letzten).
pub fn deliveries_recent() -> Vec<(String, u32, u64)> {
    let t = now();
    let Ok(g) = DELIV.lock() else { return Vec::new() };
    let Some(m) = g.as_ref() else { return Vec::new() };
    m.iter().filter(|(_, e)| t.saturating_sub(e.2) <= 3600).map(|(h, e)| (h.clone(), e.0, t.saturating_sub(e.2))).collect()
}

pub fn deliveries_any() -> bool {
    DELIV.lock().map(|g| g.as_ref().map(|m| !m.is_empty()).unwrap_or(false)).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adressen_ohne_port() {
        for (a, b) in [("1.2.3.4:4444", "1.2.3.4"), ("[2001:db8::1]:4444", "2001:db8::1"), ("[::ffff:1.2.3.4]:5", "1.2.3.4"), ("[::1]:5", "::1"), ("1.2.3.4", "1.2.3.4")] {
            assert_eq!(ip_only(a), b);
        }
    }

    #[test]
    fn wer_nur_den_feed_sucht_ist_kein_peer() {
        let row = |ip: &str| snapshot_fields().split("{\"ip\":").find(|r| r.starts_with(&json_str(ip))).map(str::to_string).unwrap_or_default();
        let vor = totals();
        for (n, ip) in ["203.0.113.1:1", "203.0.113.2:1", "203.0.113.3:1", "203.0.113.4:1"].into_iter().enumerate() {
            session_open(ip);
            match n {
                0 => session_oxide(ip, "feed"),
                1 => (session_valid(ip), blob_missed(ip)).0,
                2 => (session_valid(ip), blob_cut(ip)).0,
                _ => {}
            }
            session_close([Who::Oxide, Who::Peer, Who::Peer, Who::Scanner][n]);
        }
        session_close(Who::Own);
        assert!(row("203.0.113.1").contains("\"role\":\"oxide\",\"oxide\":\"feed\""), "{}", row("203.0.113.1"));
        assert!(row("203.0.113.2").contains("\"role\":\"peer\",\"oxide\":\"\",\"sessions\":1,\"blobs\":0,\"bytes\":0,\"missed\":1,\"cut\":0"), "{}", row("203.0.113.2"));
        assert!(row("203.0.113.3").contains("\"missed\":0,\"cut\":1"));
        assert!(row("203.0.113.4").contains("\"role\":\"scanner\""));
        let nach = totals();
        assert_eq!((nach[2] - vor[2], nach[3] - vor[3], nach[4] - vor[4]), (2, 1, 1), "Feed-Fragen und der eigene Node zählen weder als Peer noch als Scanner");
    }

    #[test]
    fn downloads_zeigen_ihren_stand_und_laufende_bleiben_in_der_liste() {
        let h = |i: usize| format!("{i:096x}");
        let of = |hash: &str| with(|s| s.jobs.iter().find(|j| j.hash == hash).map(|j| (j.running, j.have, j.total)));
        assert!((0..15).all(|i| job_start(&h(i))));
        assert!(!job_start(&h(3)), "läuft schon");
        assert!((0..15).all(|i| of(&h(i)) == Some((true, 0, 0))), "laufende fallen nicht heraus");
        job_part(&h(0), 2, 4);
        (0..5).for_each(|_| job_got(&h(0)));
        assert_eq!(of(&h(0)), Some((true, 4, 4)));
        job_state(&h(0), "fertig", false);
        assert!(snapshot_fields().contains(&format!("{{\"hash\":\"{}\",\"state\":\"fertig\",\"running\":false,\"have\":4,\"total\":4,", h(0))));
        assert!(job_start(&h(15)));
        assert_eq!((of(&h(0)), of(&h(15))), (None, Some((true, 0, 0))), "zuerst gehen die beendeten");
        (1..16).for_each(|i| job_drop(&h(i)));
        assert!((0..16).all(|i| of(&h(i)).is_none()));
    }
}
