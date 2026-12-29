//! Austausch zwischen dem Node und der Android-App über zwei kleine Dateien im privaten Ordner der App. Eine Brücke über die Webansicht
//! (`addJavascriptInterface`) kam auf dem Testgerät nie an, dieser Weg hängt nicht von der Webansicht ab.
//! Die App schreibt `android_status.txt`, drei Ziffern: Akku-Ausnahme erteilt, Benachrichtigung erlaubt, Mobilnetz (Netz mit Datenlimit).
//! Sie führt aus, was in `android_cmd.txt` steht: "battery", "notif" oder "app" öffnen je ein Android-Fenster.
//! Den Ordner nennt die Umgebungsvariable LBRY_BRIDGE_DIR. Ohne sie (PC, Server, Termux) ist alles aus.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub battery: bool,
    pub notif: bool,
    pub metered: bool,
}

fn dir() -> Option<String> {
    std::env::var("LBRY_BRIDGE_DIR").ok().filter(|d| !d.is_empty())
}

fn parse(t: &str) -> Option<State> {
    let b = t.trim().as_bytes();
    if b.len() != 3 || b.iter().any(|c| *c != b'0' && *c != b'1') {
        return None;
    }
    Some(State { battery: b[0] == b'1', notif: b[1] == b'1', metered: b[2] == b'1' })
}

/// Läuft der Node in der Android-App?
pub fn on() -> bool {
    dir().is_some()
}

/// Was die App zuletzt gemeldet hat. `None`: keine App (oder sie hat noch nichts geschrieben).
pub fn state() -> Option<State> {
    parse(&std::fs::read_to_string(format!("{}/android_status.txt", dir()?)).ok()?)
}

fn mark(st: Option<State>, android: bool) -> String {
    match st {
        Some(s) => format!("a{}{}{}", s.battery as u8, s.notif as u8, s.metered as u8),
        None if android => "t".into(),
        None => String::new(),
    }
}

/// Für die Seite, schon beim Laden bekannt: leer = kein Handy, "t" = Node in Termux, "a101" = App mit ihrem Stand.
pub fn meta() -> String {
    mark(state(), crate::limits::is_android())
}

pub fn json() -> String {
    format!("{{\"ok\":true,\"v\":\"{}\"}}", meta())
}

/// Wunsch an die App. Nur bekannte Wörter.
pub fn ask(what: &str) -> String {
    if !matches!(what, "battery" | "notif" | "app") {
        return "{\"ok\":false,\"error\":\"unbekannt\"}".into();
    }
    let Some(d) = dir() else { return "{\"ok\":false,\"error\":\"nur in der Android-App\"}".into() };
    match std::fs::write(format!("{d}/android_cmd.txt"), what) {
        Ok(_) => "{\"ok\":true}".into(),
        Err(_) => "{\"ok\":false,\"error\":\"Die App nimmt den Wunsch nicht an\"}".into(),
    }
}

/// Im Mobilnetz lädt der Node von sich aus nichts (Abos, seltene Inhalte), außer es ist in der Stufe "Performance" erlaubt.
/// Was der Nutzer selbst antippt, ist davon nicht betroffen.
pub fn hold() -> bool {
    dir().is_some() && crate::settings::get("mobile_data").as_deref() != Some("1") && state().map_or(false, |s| s.metered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_wird_streng_gelesen() {
        assert_eq!(parse("101\n"), Some(State { battery: true, notif: false, metered: true }));
        assert_eq!(parse("000"), Some(State { battery: false, notif: false, metered: false }));
        for t in ["", "1", "1011", "1x1", "{\"bat\":1}"] {
            assert_eq!(parse(t), None, "{t}");
        }
    }

    #[test]
    fn kennung_fuer_die_seite() {
        assert_eq!(mark(None, false), "");
        assert_eq!(mark(None, true), "t");
        assert_eq!(mark(parse("011"), true), "a011");
    }
}
