//! Auf welchem Weg gibt dieser Node seine Videos ab: direkt oder über eine Brücke? Eine Stelle entscheidet, alle anderen fragen hier.
//!
//! | Rolle | von außen erreichbar | nicht erreichbar | nicht prüfbar |
//! |---|---|---|---|
//! | keine (nur direkt) | direkt | von Haus zu Haus, wenn erlaubt | direkt, dazu von Haus zu Haus, wenn erlaubt |
//! | Seeder | direkt, ohne Brücke | von Haus zu Haus und über eine Brücke | direkt, wenn der Router den Port bestätigt hat, sonst wie nicht erreichbar |
//! | Seeder, „immer über eine Brücke“ | Brücke | Brücke | Brücke |
//! | Brücke | direkt | direkt (mit Warnung) | direkt |
//!
//! Ein Handy (limits::phone) trägt sich nie für den TCP-Port ein: als Seeder gibt es von Haus zu Haus und über eine Brücke ab, ohne Rolle
//! nur von Haus zu Haus, und auch das nur im WLAN. Im Zuschauer-Modus gilt dasselbe wie ohne Rolle.
//!
//! „Von Haus zu Haus“ (mesh.rs) ist die direkte Verbindung über iroh, die ohne offenen Port auskommt. Nur andere LBRY Oxide können
//! sie nutzen, die übrigen LBRY-Apps erreicht der Seeder über eine Brücke. Es gibt sie nur, wenn der Nutzer sie erlaubt hat: der Seeder mit
//! `seed_direct`, alle anderen mit `share_watched` („Was du schaust, auch weitergeben?“).
//!
//! „Direkt“ heißt: Der Node trägt seine eigene Adresse als Anbieter ins LBRY-Netz ein. Eine Adresse, die niemand erreicht, kostet
//! andere nur Zeit und steht deshalb nicht mehr dort. Ob der Node erreichbar ist, sagen die Rückruf-Probe einer Brücke und
//! Verbindungen, die wirklich von außen ankommen.

use std::sync::Mutex;
use std::time::{Duration, Instant};

/// So lange beweist eine Verbindung von außen, dass der Port offen ist, auch wenn eine Probe etwas anderes sagt.
const PROOF: Duration = Duration::from_secs(1800);
/// War der Node schon erreichbar, zählen erst so viele Fehlproben in Folge (alle 10 Minuten eine).
const FAILS: u32 = 3;

#[derive(Default)]
struct Obs {
    last: Option<bool>,
    was_ok: bool,
    fails: u32,
    inbound: Option<Instant>,
}

static OBS: Mutex<Obs> = Mutex::new(Obs { last: None, was_ok: false, fails: 0, inbound: None });

fn obs() -> std::sync::MutexGuard<'static, Obs> {
    OBS.lock().unwrap_or_else(|e| e.into_inner())
}

impl Obs {
    fn probe(&mut self, ok: bool) {
        self.last = Some(ok);
        self.was_ok |= ok;
        self.fails = if ok { 0 } else { self.fails.saturating_add(1) };
        if self.fails >= FAILS {
            self.was_ok = false;
        }
    }

    fn reach(&self) -> Option<bool> {
        if self.inbound.is_some_and(|t| t.elapsed() < PROOF) {
            return Some(true);
        }
        self.last.map(|ok| ok || self.was_ok)
    }
}

/// Ergebnis einer Rückruf-Probe.
pub fn probe(ok: bool) {
    obs().probe(ok);
}

/// Ist das eine Adresse aus dem Internet? Heimnetz, eigenes Gerät und geteilte Adressen (CGNAT) beweisen nichts.
fn outside(ip: &str) -> bool {
    match ip.trim_matches(|c| c == '[' || c == ']').parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(v)) => outside4(v),
        Ok(std::net::IpAddr::V6(v)) => v.to_ipv4_mapped().map(outside4).unwrap_or(false),
        Err(_) => false,
    }
}

pub fn outside4(v: std::net::Ipv4Addr) -> bool {
    let o = v.octets();
    !(v.is_private() || v.is_loopback() || v.is_link_local() || v.is_unspecified() || v.is_broadcast() || v.is_documentation() || o[0] == 100 && (o[1] & 0xc0) == 64)
}

/// Am Blob-Port ist eine Verbindung angekommen. `own`: die eigene öffentliche Adresse, falls bekannt (Umweg über den eigenen Router).
pub fn inbound(ip: &str, own: &str) {
    if outside(ip) && ip != own {
        obs().inbound = Some(Instant::now());
    }
}

/// Von außen erreichbar? `None`: konnte noch niemand prüfen. `LBRY_REACH=yes` oder `no` übersteuert die Prüfung, zum Beispiel wenn
/// ein Server erreichbar ist, aber keine Brücke ihn zurückrufen kann.
pub fn reach() -> Option<bool> {
    match std::env::var("LBRY_REACH").as_deref() {
        Ok("yes") => Some(true),
        Ok("no") => Some(false),
        _ => obs().reach(),
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Plain,
    Seed,
    Serve,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Way {
    pub direct: bool,
    pub bridge: bool,
    pub mesh: bool,
}

/// Reine Entscheidung (Tabelle oben). `hint`: Der Router hat den Port freigegeben und seine Adresse ist öffentlich.
/// `mesh`: Der Nutzer erlaubt den Weg von Haus zu Haus.
pub fn decide(role: Role, always: bool, mesh: bool, reach: Option<bool>, hint: bool) -> Way {
    match role {
        Role::Serve => Way { direct: true, bridge: false, mesh: false },
        Role::Plain => Way { direct: reach != Some(false), bridge: false, mesh: mesh && reach != Some(true) },
        Role::Seed => {
            let direct = !always && reach.unwrap_or(hint);
            Way { direct, bridge: !direct, mesh: !direct && !always && mesh }
        }
    }
}

/// Gibt der Nutzer weiter, was er schaut? Nur, wenn er die Frage danach mit Ja beantwortet hat. Gilt für zwei Sekunden.
pub fn shares() -> bool {
    static C: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
    let mut c = C.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, y)) = c.filter(|(t, _)| t.elapsed() < Duration::from_secs(2)) {
        return y;
    }
    let y = !crate::anon::on() && crate::settings::get("share_watched").as_deref() == Some("1");
    *c = Some((Instant::now(), y));
    y
}

/// Erlaubt der Nutzer andere LBRY Oxide bei sich, über iroh und mit seiner Adresse? Dazu muss der Node auch sichtbar sein. Den Schalter
/// dafür gibt es auf dem Handy nicht. Auch das gilt für zwei Sekunden.
pub fn mesh_allowed() -> bool {
    static C: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
    let mut c = C.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, y)) = c.filter(|(t, _)| t.elapsed() < Duration::from_secs(2)) {
        return y;
    }
    let phone = crate::limits::phone();
    let y = !crate::anon::on()
        && crate::settings::node_on()
        && (phone || crate::settings::viewer() || crate::dht::visible())
        && match crate::bridge_iroh::role() {
            Role::Serve => false,
            Role::Seed => !always_bridge() && crate::settings::get("seed_direct").as_deref() == Some("1"),
            Role::Plain => shares() && !crate::droid::hold(),
        };
    *c = Some((Instant::now(), y));
    y
}

fn on_phone(role: Role, mesh: bool) -> Way {
    Way { direct: false, bridge: role == Role::Seed, mesh: role != Role::Serve && mesh }
}

/// „Immer über eine Brücke“. Ohne Angabe gilt es, sobald eine feste Brücke eingetragen ist: Wer seine eigene Brücke nennt, will sie nutzen.
pub fn always_bridge() -> bool {
    match crate::settings::get("seed_way").as_deref() {
        Some("bridge") => true,
        Some("auto") => false,
        _ => crate::settings::get("bridge_id").is_some_and(|i| !i.is_empty()),
    }
}

pub fn hint() -> bool {
    crate::portmap::facts().is_some_and(|(local_public, v4, _)| local_public || v4 == "ok")
}

/// Der Weg, der gerade gilt. Höchstens alle zwei Sekunden neu bestimmt, weil dafür die Einstellungen gelesen werden.
pub fn now() -> Way {
    static C: Mutex<Option<(Instant, Way)>> = Mutex::new(None);
    let mut c = C.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, w)) = c.filter(|(t, _)| t.elapsed() < Duration::from_secs(2)) {
        return w;
    }
    let w = compute();
    *c = Some((Instant::now(), w));
    w
}

fn compute() -> Way {
    let role = crate::bridge_iroh::role();
    let mesh = mesh_allowed();
    if crate::settings::viewer() {
        return Way { direct: false, bridge: false, mesh };
    }
    if crate::limits::phone() {
        return on_phone(role, mesh);
    }
    if role == Role::Plain && std::env::var("LBRY_DHT_ANNOUNCE").as_deref() == Ok("1") {
        return Way { direct: true, bridge: false, mesh: false }; // ausdrücklich verlangt
    }
    decide(role, always_bridge(), mesh, reach(), hint())
}

/// Lage in einem Wort. Die Oberfläche macht daraus genau einen Satz.
struct Mode {
    viewer: bool,
    on: bool,
    visible: bool,
    phone: bool,
}

fn giving(m: Mode, role: Role, w: Way, reach: Option<bool>, linked: bool) -> &'static str {
    if m.viewer {
        if w.mesh { "share" } else { "viewer" }
    } else if !m.on {
        "off"
    } else if w.bridge {
        // Über eine Brücke geht es auch, wenn der Node selbst nirgends eingetragen ist
        if linked {
            "bridge"
        } else if w.mesh {
            "mesh"
        } else {
            "search"
        }
    } else if m.phone {
        if w.mesh { "share" } else { "phone" }
    } else if !m.visible {
        "hidden"
    } else if role == Role::Serve {
        if reach == Some(false) { "serve_closed" } else { "serve" }
    } else if w.mesh {
        "share"
    } else if !w.direct {
        "closed"
    } else if reach.is_none() {
        "direct_unknown"
    } else {
        "direct"
    }
}

pub fn json() -> String {
    let (role, w, r) = (crate::bridge_iroh::role(), now(), reach());
    let phone = crate::limits::phone();
    let m = Mode { viewer: crate::settings::viewer(), on: crate::settings::node_on(), visible: crate::dht::visible(), phone };
    let g = giving(m, role, w, r, crate::bridge_iroh::linked());
    let reach = match r {
        Some(true) => "yes",
        Some(false) => "no",
        None => "unknown",
    };
    format!(
        "{{\"role\":\"{}\",\"giving\":\"{g}\",\"reach\":\"{reach}\",\"viewer\":{},\"phone\":{phone},\"always\":{},\"pinned\":{},\"access\":{},\"mesh\":{},\"share\":{},\"mobile\":{}}}",
        match role {
            Role::Plain => "plain",
            Role::Seed => "seed",
            Role::Serve => "serve",
        },
        crate::settings::viewer(),
        always_bridge(),
        crate::settings::get("bridge_id").is_some_and(|i| !i.is_empty()),
        crate::stats::json_str(crate::settings::get("bridge_access").as_deref().unwrap_or("")),
        crate::mesh::json(),
        crate::seen::json(),
        crate::droid::hold()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    const D: Way = Way { direct: true, bridge: false, mesh: false };
    const B: Way = Way { direct: false, bridge: true, mesh: false };
    const M: Way = Way { direct: false, bridge: true, mesh: true };
    const NONE: Way = Way { direct: false, bridge: false, mesh: false };

    #[test]
    fn jede_lage_hat_genau_einen_weg() {
        for (hint, mesh) in [(false, false), (true, false), (false, true), (true, true)] {
            // Rolle, immer Brücke, erreichbar
            let go = |role, always, reach| decide(role, always, mesh, reach, hint);
            assert_eq!(go(Role::Plain, false, Some(true)), D);
            assert_eq!(go(Role::Plain, false, Some(false)), Way { mesh, ..NONE });
            assert_eq!(go(Role::Plain, false, None), Way { mesh, ..D }, "solange der Port ungeprüft ist, beides");
            assert_eq!(go(Role::Seed, false, Some(true)), D);
            assert_eq!(go(Role::Seed, false, Some(false)), if mesh { M } else { B });
            for r in [None, Some(true), Some(false)] {
                assert_eq!(go(Role::Seed, true, r), B, "immer über eine Brücke heißt: niemand sieht die eigene Adresse");
                assert_eq!(go(Role::Serve, false, r), D);
            }
        }
        assert_eq!(decide(Role::Seed, false, true, None, true), D);
        assert_eq!(decide(Role::Seed, false, true, None, false), M);
        assert_eq!(decide(Role::Seed, false, false, None, false), B);
    }

    #[test]
    fn eine_fehlprobe_schaltet_nicht_um_drei_schon() {
        let mut o = Obs::default();
        assert_eq!(o.reach(), None);
        o.probe(true);
        o.probe(false);
        o.probe(false);
        assert_eq!(o.reach(), Some(true));
        o.probe(false);
        assert_eq!(o.reach(), Some(false));
        o.probe(true);
        assert_eq!(o.reach(), Some(true));
        // nie erreichbar gewesen: die erste Probe entscheidet
        let mut o = Obs::default();
        o.probe(false);
        assert_eq!(o.reach(), Some(false));
        // eine echte Verbindung von außen zählt mehr als die Probe
        o.inbound = Some(Instant::now());
        assert_eq!(o.reach(), Some(true));
    }

    #[test]
    fn nur_fremde_adressen_beweisen_erreichbarkeit() {
        for ip in ["8.8.8.8", "::ffff:8.8.8.8"] {
            assert!(outside(ip), "{ip}");
        }
        for ip in ["192.168.1.5", "10.0.0.1", "127.0.0.1", "100.70.1.1", "169.254.1.1", "::1", "[::1]", "fe80::1", "quatsch"] {
            assert!(!outside(ip), "{ip}");
        }
    }

    #[test]
    fn lage_in_einem_wort() {
        let m = |viewer, on, visible, phone| Mode { viewer, on, visible, phone };
        let g = |role, w, r, l| giving(m(false, true, true, false), role, w, r, l);
        assert_eq!(g(Role::Seed, D, Some(true), false), "direct");
        assert_eq!(g(Role::Seed, B, Some(false), true), "bridge");
        assert_eq!(g(Role::Seed, B, Some(false), false), "search");
        assert_eq!(g(Role::Plain, NONE, Some(false), false), "closed");
        assert_eq!(g(Role::Plain, D, None, false), "direct_unknown");
        assert_eq!(g(Role::Serve, D, Some(false), false), "serve_closed");
        assert_eq!(giving(m(true, true, true, false), Role::Plain, D, None, false), "viewer");
        assert_eq!(giving(m(false, false, true, false), Role::Serve, D, None, false), "off");
        assert_eq!(giving(m(false, true, false, false), Role::Serve, D, None, false), "hidden");
        // Handy: nie direkt, als Seeder über die Brücke, auch wenn die Sichtbarkeit aus ist
        for role in [Role::Plain, Role::Seed, Role::Serve] {
            assert!(!on_phone(role, true).direct);
            assert_eq!(on_phone(role, true).mesh, role != Role::Serve);
            assert!(!on_phone(role, false).mesh);
        }
        let p = |role, mesh, linked| giving(m(false, true, false, true), role, on_phone(role, mesh), None, linked);
        assert_eq!(p(Role::Plain, false, false), "phone");
        assert_eq!(p(Role::Plain, true, false), "share");
        assert_eq!(p(Role::Seed, false, true), "bridge");
        assert_eq!(p(Role::Seed, false, false), "search");
        assert_eq!(p(Role::Seed, true, false), "mesh");
        assert_eq!(p(Role::Seed, true, true), "bridge");
        assert_eq!(g(Role::Seed, M, Some(false), false), "mesh");
        // Weitergeben, was man schaut: ohne Rolle bei geschlossenem oder ungeprüftem Port, und im Zuschauer-Modus
        let s = |reach| decide(Role::Plain, false, true, reach, false);
        assert_eq!(g(Role::Plain, s(Some(false)), Some(false), false), "share");
        assert_eq!(g(Role::Plain, s(None), None, false), "share");
        assert_eq!(g(Role::Plain, s(Some(true)), Some(true), false), "direct");
        assert_eq!(giving(m(true, true, false, false), Role::Plain, Way { mesh: true, ..NONE }, None, false), "share");
        assert_eq!(giving(m(true, true, false, false), Role::Plain, NONE, None, false), "viewer");
    }
}
