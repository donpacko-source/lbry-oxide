//! Auf welchem Weg gibt dieser Node seine Videos ab: direkt oder über eine Brücke? Eine Stelle entscheidet, alle anderen fragen hier.
//!
//! | Rolle | von außen erreichbar | nicht erreichbar | nicht prüfbar |
//! |---|---|---|---|
//! | keine (nur direkt) | direkt | gar nicht | direkt |
//! | Seeder | direkt, ohne Brücke | über eine Brücke | direkt, wenn der Router den Port bestätigt hat, sonst Brücke |
//! | Seeder, „immer über eine Brücke“ | Brücke | Brücke | Brücke |
//! | Brücke | direkt | direkt (mit Warnung) | direkt |
//!
//! Ein Handy (limits::phone) gibt nie direkt ab: ohne Rolle gar nicht, als Seeder über eine Brücke.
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
}

/// Reine Entscheidung (Tabelle oben). `hint`: Der Router hat den Port freigegeben und seine Adresse ist öffentlich.
pub fn decide(role: Role, always: bool, reach: Option<bool>, hint: bool) -> Way {
    match role {
        Role::Serve => Way { direct: true, bridge: false },
        Role::Plain => Way { direct: reach != Some(false), bridge: false },
        Role::Seed => {
            let direct = !always && reach.unwrap_or(hint);
            Way { direct, bridge: !direct }
        }
    }
}

fn on_phone(role: Role) -> Way {
    Way { direct: false, bridge: role == Role::Seed }
}

/// „Immer über eine Brücke“. Ohne Angabe gilt es, sobald eine feste Brücke eingetragen ist: Wer seine eigene Brücke nennt, will sie nutzen.
pub fn always_bridge() -> bool {
    match crate::settings::get("seed_way").as_deref() {
        Some("bridge") => true,
        Some("auto") => false,
        _ => crate::settings::get("bridge_id").is_some_and(|i| !i.is_empty()),
    }
}

fn hint() -> bool {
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
    if crate::limits::phone() {
        return on_phone(role);
    }
    if role == Role::Plain && std::env::var("LBRY_DHT_ANNOUNCE").as_deref() == Ok("1") {
        return Way { direct: true, bridge: false }; // ausdrücklich verlangt
    }
    decide(role, always_bridge(), reach(), hint())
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
        "viewer"
    } else if !m.on {
        "off"
    } else if w.bridge {
        // Über eine Brücke geht es auch, wenn der Node selbst nirgends eingetragen ist
        if linked { "bridge" } else { "search" }
    } else if m.phone {
        "phone"
    } else if !m.visible {
        "hidden"
    } else if role == Role::Serve {
        if reach == Some(false) { "serve_closed" } else { "serve" }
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
        "{{\"role\":\"{}\",\"giving\":\"{g}\",\"reach\":\"{reach}\",\"phone\":{phone},\"always\":{},\"pinned\":{},\"access\":{}}}",
        match role {
            Role::Plain => "plain",
            Role::Seed => "seed",
            Role::Serve => "serve",
        },
        always_bridge(),
        crate::settings::get("bridge_id").is_some_and(|i| !i.is_empty()),
        crate::stats::json_str(crate::settings::get("bridge_access").as_deref().unwrap_or(""))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    const D: Way = Way { direct: true, bridge: false };
    const B: Way = Way { direct: false, bridge: true };
    const NONE: Way = Way { direct: false, bridge: false };

    #[test]
    fn jede_lage_hat_genau_einen_weg() {
        for hint in [false, true] {
            // Rolle, immer Brücke, erreichbar
            assert_eq!(decide(Role::Plain, false, Some(true), hint), D);
            assert_eq!(decide(Role::Plain, false, Some(false), hint), NONE);
            assert_eq!(decide(Role::Plain, false, None, hint), D);
            assert_eq!(decide(Role::Seed, false, Some(true), hint), D);
            assert_eq!(decide(Role::Seed, false, Some(false), hint), B);
            for r in [None, Some(true), Some(false)] {
                assert_eq!(decide(Role::Seed, true, r, hint), B);
                assert_eq!(decide(Role::Serve, false, r, hint), D);
            }
        }
        assert_eq!(decide(Role::Seed, false, None, true), D);
        assert_eq!(decide(Role::Seed, false, None, false), B);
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
            assert!(!on_phone(role).direct);
        }
        assert_eq!(giving(m(false, true, false, true), Role::Plain, on_phone(Role::Plain), None, false), "phone");
        assert_eq!(giving(m(false, true, false, true), Role::Seed, on_phone(Role::Seed), None, true), "bridge");
        assert_eq!(giving(m(false, true, false, true), Role::Seed, on_phone(Role::Seed), None, false), "search");
    }
}
