//! Was kann dieses Gerät? Eine Stelle entscheidet, die Oberfläche zeigt nur an.
//! Grundlage: Bauart (iroh drin?), Portfreigabe, Selbstprüfung (`selfcheck.rs`: Brücken gefunden, Rückruf-Probe, Platz), Handy oder nicht.
//! Grundsatz: Jedes Gerät bekommt nach der Prüfung nur die Rollen zur Auswahl, die es wirklich kann. Ist etwas nicht messbar,
//! heißt es „ungeprüft“ und bleibt wählbar, mit Hinweis.

fn q(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Grund, warum eine Rolle nicht geht. Leer, wenn sie geht. Die Oberfläche übersetzt die Kennung in Text.
pub struct Caps {
    pub iroh: bool,
    pub android: bool,
    pub public: bool,
    pub checking: bool,
    pub kind: String,
    pub seed_why: &'static str,
    pub serve_why: &'static str,
}

/// Ergebnis der Selbstprüfung für die Entscheidung.
pub struct Probe {
    pub checked: bool,
    pub bridges: usize,
    /// None = nicht messbar
    pub reach: Option<bool>,
}

/// Reine Entscheidungslogik, ohne Zugriff auf den Zustand des Nodes (testbar).
pub fn decide(iroh: bool, android: bool, facts: Option<(bool, String, String)>, pr: &Probe) -> Caps {
    let (local_public, v4, kind) = facts.clone().unwrap_or((false, String::new(), String::new()));
    // Die Probe zählt mehr als das, was Router oder Netzkarte melden: Auch ein Server mit öffentlicher Adresse kann hinter einer Firewall stehen.
    let public = pr.reach.unwrap_or(local_public || v4 == "ok");
    let checking = pr.reach.is_none() && !public && (!pr.checked || facts.is_none() || v4 == "suche");
    let seed_why = if !iroh {
        "no_iroh"
    } else if pr.checked && pr.bridges == 0 && !public {
        "no_bridge" // wer von außen erreichbar ist, braucht keine
    } else {
        ""
    };
    let serve_why = if !iroh {
        "no_iroh"
    } else if public {
        ""
    } else if android {
        "android"
    } else if checking {
        "checking"
    } else if kind == "cgnat" || kind == "dslite" {
        "shared_address"
    } else if pr.reach == Some(false) {
        if kind == "privat" { "router_blocks" } else { "unreachable" }
    } else {
        // Weder Freigabe erkannt noch eine Brücke, die von außen zurückrufen konnte: nicht messbar.
        "unverified"
    };
    Caps { iroh, android, public, checking, kind, seed_why, serve_why }
}

pub fn json() -> String {
    let ck = crate::selfcheck::get();
    let known = crate::way::reach();
    let pr = Probe { checked: ck.at.is_some() && ck.dht, bridges: ck.bridges, reach: known };
    let c = decide(true, crate::limits::is_android(), crate::portmap::facts(), &pr);
    let age = ck.at.map(|t| t.elapsed().as_secs() as i64).unwrap_or(-1);
    let reach = match known {
        Some(true) => "ok",
        Some(false) => "no",
        None => "unknown",
    };
    format!(
        "{{\"ok\":true,\"iroh\":{},\"android\":{},\"public\":{},\"checking\":{},\"kind\":{},\"seed\":{{\"ok\":{},\"why\":{}}},\"serve\":{{\"ok\":{},\"why\":{}}},\"check\":{{\"running\":{},\"age\":{},\"bridges\":{},\"reach\":{},\"disk_free_gb\":{},\"dht\":{}}},\"way\":{}}}",
        c.iroh, c.android, c.public, c.checking, q(&c.kind), c.seed_why.is_empty(), q(c.seed_why), c.serve_why.is_empty(), q(c.serve_why),
        ck.running, age, ck.bridges, q(reach), ck.disk_free_gb, ck.dht, crate::way::json()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn f(lp: bool, v4: &str, kind: &str) -> Option<(bool, String, String)> {
        Some((lp, v4.to_string(), kind.to_string()))
    }
    fn p(checked: bool, bridges: usize, reach: Option<bool>) -> Probe {
        Probe { checked, bridges, reach }
    }

    #[test]
    fn oeffentlicher_server_darf_bruecke() {
        let c = decide(true, false, f(true, "aus", ""), &p(true, 1, None));
        assert!(c.public && c.serve_why.is_empty() && c.seed_why.is_empty());
    }

    #[test]
    fn handy_im_mobilfunk_keine_bruecke() {
        let c = decide(true, true, f(false, "kein_router", ""), &p(true, 1, Some(false)));
        assert_eq!(c.serve_why, "android");
        assert!(c.seed_why.is_empty());
    }

    #[test]
    fn cgnat_und_router_gruende() {
        assert_eq!(decide(true, false, f(false, "abgelehnt", "cgnat"), &p(true, 1, None)).serve_why, "shared_address");
        assert_eq!(decide(true, false, f(false, "unwirksam", "privat"), &p(true, 1, Some(false))).serve_why, "router_blocks");
        assert_eq!(decide(true, false, f(false, "abgelehnt", ""), &p(true, 1, Some(false))).serve_why, "unreachable");
    }

    #[test]
    fn nicht_messbar_ist_ungeprueft_nicht_gesperrt() {
        // Handfreigabe am Router, keine Brücke konnte zurückrufen: die Sackgasse soll es nicht geben.
        assert_eq!(decide(true, false, f(false, "unwirksam", "privat"), &p(true, 0, None)).serve_why, "unverified");
        assert_eq!(decide(true, false, f(false, "kein_router", ""), &p(true, 2, None)).serve_why, "unverified");
    }

    #[test]
    fn die_probe_zaehlt_mehr_als_die_adresse() {
        let c = decide(true, false, f(true, "aus", "oeffentlich"), &p(true, 1, Some(false)));
        assert!(!c.public);
        assert_eq!(c.serve_why, "unreachable");
        assert!(decide(true, false, f(false, "abgelehnt", ""), &p(true, 1, Some(true))).public);
    }

    #[test]
    fn pruefung_laeuft_noch() {
        assert_eq!(decide(true, false, None, &p(false, 0, None)).serve_why, "checking");
        assert_eq!(decide(true, false, f(false, "suche", ""), &p(true, 1, None)).serve_why, "checking");
        assert_eq!(decide(true, false, f(false, "kein_router", ""), &p(false, 0, None)).serve_why, "checking");
    }

    #[test]
    fn rueckruf_probe_zaehlt_laufende_bruecke_nicht() {
        assert!(decide(true, false, f(false, "kein_router", ""), &p(true, 1, Some(true))).serve_why.is_empty());
        assert_eq!(decide(true, false, f(false, "kein_router", ""), &p(true, 1, None)).serve_why, "unverified");
    }

    #[test]
    fn seeder_ohne_offenen_port_braucht_eine_bruecke() {
        assert_eq!(decide(true, false, f(false, "abgelehnt", ""), &p(true, 0, None)).seed_why, "no_bridge");
        assert_eq!(decide(true, false, f(false, "abgelehnt", ""), &p(false, 0, None)).seed_why, "");
        assert_eq!(decide(true, false, f(false, "ok", ""), &p(true, 0, None)).seed_why, "", "erreichbar: braucht keine Brücke");
        assert!(decide(true, false, f(false, "ok", ""), &p(true, 2, None)).seed_why.is_empty());
    }

    #[test]
    fn ohne_iroh_weder_seeder_noch_bruecke() {
        let c = decide(false, false, f(true, "ok", "oeffentlich"), &p(true, 1, None));
        assert_eq!((c.seed_why, c.serve_why), ("no_iroh", "no_iroh"));
    }
}
