//! Einstellungen, die der Node selbst braucht (Zahlungsgrenze, Sperrzeit, Server). Datei `node_settings.tsv`
//! (Schlüssel, Tab, Wert). Vorrang: Einstellung > Umgebungsvariable > Standard. Leerer Wert = zurück auf Standard.
//! Alles wird beim Speichern geprüft, nichts davon darf Wallet-Geheimnisse enthalten.

use crate::stats::json_str;
use std::collections::BTreeMap;

pub struct Spec {
    pub key: &'static str,
    pub default: &'static str,
}

pub const SPECS: &[Spec] = &[
    Spec { key: "pay_limit_lbc", default: "50" },
    Spec { key: "lock_min", default: "0" },
    Spec { key: "reflector_upstream", default: "reflector.lbry.com:5566" },
    Spec { key: "hubs", default: "a-hub1.odysee.com:50001,hub.lbry.grin.io:50001" },
    Spec { key: "hubs_auto", default: "" },
    Spec { key: "comment_url", default: "https://comments.odysee.com/api/v2" },
    Spec { key: "evict_oldest", default: "0" },
    Spec { key: "reflector_public", default: "" },
    Spec { key: "reflector_auto", default: "1" },
    Spec { key: "app_name", default: "LBRY Oxide" },
    Spec { key: "peer_daily_gb", default: "4" },
    Spec { key: "portmap", default: "1" },
    Spec { key: "iroh_udp_port", default: "7843" },
    Spec { key: "node_on", default: "1" },
    Spec { key: "views_public", default: "0" },
    Spec { key: "viewer_mode", default: "0" },
    Spec { key: "viewer_keep_min", default: "360" },
    Spec { key: "export_gb", default: "2" },
    Spec { key: "census_public", default: "1" },
    Spec { key: "upload_part_gb", default: "20" },
    Spec { key: "upload_max_gb", default: "200" },
    Spec { key: "bridge_mode", default: "off" },
    Spec { key: "bridge_access", default: "open" },
    Spec { key: "bridge_log_days", default: "365" },
    Spec { key: "bridge_seeder_timeout", default: "25" },
    Spec { key: "bridge_id", default: "" },
    Spec { key: "feed", default: "0" },
    Spec { key: "feed_peers", default: "" },
    Spec { key: "feed_follow", default: "" },
    Spec { key: "mod_follow", default: "" },
    Spec { key: "live_unknown", default: "0" },
    Spec { key: "live_relay", default: "2" },
    Spec { key: "live_direct", default: "5" },
    Spec { key: "live_helper", default: "0" },
    Spec { key: "agent_on", default: "0" },
    Spec { key: "agent_budget", default: "0" },
    Spec { key: "up_measured", default: "" },
    Spec { key: "up_ts", default: "" },
    Spec { key: "up_manual", default: "0" },
    Spec { key: "up_share", default: "60" },
    Spec { key: "up_auto", default: "0" },
    Spec { key: "speed_peer", default: "" },
    Spec { key: "speed_serve", default: "1" },
    Spec { key: "max_sessions", default: "0" },
    Spec { key: "mobile_data", default: "0" },
    Spec { key: "seed_mb_day", default: "2048" },
    Spec { key: "seed_scope", default: "angeboten" },
    Spec { key: "seed_way", default: "" },
    Spec { key: "offer_seed", default: "" },
    // Direkt von Haus zu Haus (mesh.rs): selbst abgeben (leer = noch nicht gefragt) und bei solchen Seedern laden
    Spec { key: "seed_direct", default: "" },
    Spec { key: "load_direct", default: "1" },
    // Was jemand schaut, auch weitergeben (seen.rs)? Leer = noch nicht gefragt
    Spec { key: "share_watched", default: "" },
    Spec { key: "offer_dir", default: "" },
    Spec { key: "offer_onramp", default: "" },
    Spec { key: "onramp_mb_day", default: "20480" },
    Spec { key: "onramp_keep", default: "0" },
    Spec { key: "onramp_prefetch", default: "4" },
    Spec { key: "onramp_prefetch_mb", default: "256" },
    Spec { key: "onramp_cache_days", default: "7" },
    Spec { key: "onramp_cache_gb", default: "20" },
    Spec { key: "bridge_max_seeders", default: "256" },
    Spec { key: "bridge_cap_hashes", default: "1000000" },
    Spec { key: "bridge_bw_kbit", default: "0" },
    Spec { key: "bridge_seed_bw_kbit", default: "0" },
    Spec { key: "bridge_bw_pct", default: "0" },
    Spec { key: "bridge_seed_bw_pct", default: "0" },
    Spec { key: "line_up_kbit", default: "0" },
    Spec { key: "line_down_kbit", default: "0" },
    Spec { key: "line_at", default: "0" },
    Spec { key: "blob_index_min", default: "50000" },
    // Bestandsprüfung: Tage je Durchgang, 0 = aus (Handy: aus, wegen des Akkus)
    Spec { key: "scrub_days", default: if cfg!(target_os = "android") { "0" } else { "90" } },
    // Seltenes sichern (keeper.rs): Anteil in GB (0 = aus), höchstens je Tag, höchstens so viele andere Anbieter, Quellen
    Spec { key: "rescue_gb", default: "0" },
    Spec { key: "rescue_day_gb", default: "20" },
    Spec { key: "rescue_max", default: "2" },
    Spec { key: "rescue_src", default: "subs" },
    Spec { key: "kdf_max_lbc", default: "0" },
    Spec { key: "market_gossip", default: "1" },
    // Auf neue Versionen hinweisen (newver.rs)
    Spec { key: "update_hint", default: "1" },
    Spec { key: "notes_off", default: "" },
    Spec { key: "anon_mode", default: "0" },
    Spec { key: "iroh_dht", default: "1" },
    Spec { key: "anon_socks", default: "127.0.0.1:9050" },
];

pub fn path() -> String {
    std::env::var("LBRY_SETTINGS_FILE").unwrap_or_else(|_| "node_settings.tsv".to_string())
}

/// Host:Port prüfen (Port Pflicht, Zeichen eng begrenzt). Kein Schema, kein Pfad.
pub fn valid_hostport(a: &str) -> bool {
    let a = a.trim();
    let Some((host, port)) = a.rsplit_once(':') else { return false };
    let port_ok = port.parse::<u16>().map(|p| p > 0).unwrap_or(false);
    let host_ok = !host.is_empty()
        && host.len() <= 253
        && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        && !host.starts_with(['.', '-'])
        && !host.ends_with(['.', '-']);
    port_ok && host_ok
}

fn valid_https_url(u: &str) -> bool {
    let Some(rest) = u.strip_prefix("https://") else { return false };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host_ok = !host.is_empty()
        && host.len() <= 253
        && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == ':')
        && !host.starts_with(['.', '-'])
        && !host.ends_with(['.', '-']);
    host_ok && u.len() <= 200 && path.chars().all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c))
}

/// Prüft und bereinigt einen Wert. Leer bedeutet "Standard".
pub fn validate(key: &str, val: &str) -> Result<String, String> {
    let v = val.trim();
    if v.is_empty() {
        return Ok(String::new());
    }
    match key {
        "pay_limit_lbc" => match v.parse::<u64>() {
            Ok(n) if (1..=10_000_000).contains(&n) => Ok(n.to_string()),
            _ => Err("Zahlungsgrenze: ganze Zahl von 1 bis 10000000 LBC".into()),
        },
        "kdf_max_lbc" => match v.parse::<u64>() {
            Ok(n) if n <= 100_000_000 => Ok(n.to_string()),
            _ => Err("Handelsgrenze: ganze Zahl von 0 (keine Grenze) bis 100000000 LBC je Order".into()),
        },
        "blob_index_min" => match v.parse::<u64>() {
            Ok(n) if (1_000..=1_000_000_000).contains(&n) => Ok(n.to_string()),
            _ => Err("Blob-Index Schwelle: ganze Zahl von 1000 bis 1000000000 Blobs".into()),
        },
        "rescue_gb" => match v.parse::<u64>() {
            Ok(n) if n <= 100_000 => Ok(n.to_string()),
            _ => Err("Seltenes sichern: 0 (aus) bis 100000 GB".into()),
        },
        "rescue_day_gb" => match v.parse::<u64>() {
            Ok(n) if (1..=10_000).contains(&n) => Ok(n.to_string()),
            _ => Err("Seltenes sichern, je Tag: 1 bis 10000 GB".into()),
        },
        "rescue_max" => match v.parse::<u64>() {
            Ok(n) if n <= 50 => Ok(n.to_string()),
            _ => Err("Seltenes sichern: 0 bis 50 andere Anbieter".into()),
        },
        "rescue_src" => {
            let l: Vec<&str> = v.split(',').map(|x| x.trim()).collect();
            if l.iter().all(|x| matches!(*x, "subs" | "list" | "top")) {
                Ok(l.join(","))
            } else {
                Err("Seltenes sichern: Quellen sind subs, list und top".into())
            }
        }
        "scrub_days" => match v.parse::<u64>() {
            Ok(n) if n == 0 || (7..=365).contains(&n) => Ok(n.to_string()),
            _ => Err("Bestandsprüfung: 0 (aus) oder 7 bis 365 Tage je Durchgang".into()),
        },
        "evict_oldest" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Älteste Videos löschen: 0 (aus) oder 1 (an)".into()),
        },
        "lock_min" => match v.parse::<u64>() {
            Ok(n) if n <= 240 => Ok(n.to_string()),
            _ => Err("Sperrzeit: ganze Zahl von 0 (nie) bis 240 Minuten".into()),
        },
        "reflector_upstream" => {
            if valid_hostport(v) {
                Ok(v.to_string())
            } else {
                Err("Reflector-Adresse: Host:Port, zum Beispiel reflector.lbry.com:5566".into())
            }
        }
        "app_name" => {
            let t = v.trim();
            if t.is_empty() || t.chars().count() > 40 || t.chars().any(|c| c.is_control() || c == '<' || c == '>' || c == '"' || c == '&' || c == '\\') {
                Err("Anzeigename: 1 bis 40 Zeichen, ohne < > \" & und Backslash".into())
            } else {
                Ok(t.to_string())
            }
        }
        "peer_daily_gb" => match v.parse::<u64>() {
            Ok(n) if n <= 100_000 => Ok(n.to_string()),
            _ => Err("Datenmenge pro Peer und Tag: ganze Zahl in GB, 0 = unbegrenzt".into()),
        },
        "seed_way" => match v {
            "auto" | "bridge" => Ok(v.to_string()),
            _ => Err("Weg beim Abgeben: auto (direkt, wenn von außen erreichbar) oder bridge (immer über eine Brücke)".into()),
        },
        "bridge_access" => match v {
            "open" | "invited" => Ok(v.to_string()),
            _ => Err("Zugang zur Brücke: open (jeder Seeder) oder invited (nur Eingeladene)".into()),
        },
        "bridge_seeder_timeout" => match v.parse::<u64>() {
            Ok(n) if (5..=40).contains(&n) => Ok(n.to_string()),
            _ => Err("Wartezeit auf einen Seeder: ganze Zahl von 5 bis 40 Sekunden".into()),
        },
        "bridge_log_days" => match v.parse::<u64>() {
            Ok(n) if (1..=1095).contains(&n) => Ok(n.to_string()),
            _ => Err("Aufbewahrung des Brücken-Protokolls: ganze Zahl von 1 bis 1095 Tagen".into()),
        },
        "bridge_mode" => match v {
            "off" | "seed" | "serve" => Ok(v.to_string()),
            _ => Err("Brücke: off, seed oder serve".into()),
        },
        "bridge_id" => {
            // ID oder ID@IP:PORT (die Adresse hilft, wenn die n0-Server nicht erreichbar sind)
            crate::bridge_iroh::split_pinned(v)?;
            Ok(v.trim().to_ascii_lowercase())
        }
        "offer_seed" | "offer_dir" | "offer_onramp" | "seed_direct" | "load_direct" | "share_watched" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Angebot: 0 (aus) oder 1 (an)".into()),
        },
        "onramp_keep" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Zwischenspeicher: 0 (nicht behalten) oder 1 (behalten)".into()),
        },
        "onramp_prefetch_mb" => match v.parse::<u64>() {
            Ok(n) if n <= 4096 => Ok(n.to_string()),
            _ => Err("Puffer fürs Vorabladen: ganze Zahl in MB, 0 bis 4096".into()),
        },
        "onramp_prefetch" => match v.parse::<u64>() {
            Ok(n) if n <= 16 => Ok(n.to_string()),
            _ => Err("Vorabladen: Anzahl Blobs im Voraus, 0 (aus) bis 16".into()),
        },
        "onramp_cache_days" => match v.parse::<u64>() {
            Ok(n) if n <= 3650 => Ok(n.to_string()),
            _ => Err("Tage: ganze Zahl von 0 bis 3650, 0 = kein Ablauf".into()),
        },
        "onramp_cache_gb" => match v.parse::<u64>() {
            Ok(n) if n <= 100_000 => Ok(n.to_string()),
            _ => Err("GB: ganze Zahl von 0 bis 100000, 0 = keine Grenze".into()),
        },
        "bridge_max_seeders" => match v.parse::<u64>() {
            Ok(n) if (1..=10_000).contains(&n) => Ok(n.to_string()),
            _ => Err("Höchstzahl Seeder: ganze Zahl von 1 bis 10000".into()),
        },
        "bridge_cap_hashes" => match v.parse::<u64>() {
            Ok(n) if (1..=50_000_000).contains(&n) => Ok(n.to_string()),
            _ => Err("Obergrenze je Seeder: ganze Zahl von 1 bis 50000000".into()),
        },
        "bridge_bw_pct" | "bridge_seed_bw_pct" => match v.parse::<u64>() {
            Ok(n) if n <= 100 => Ok(n.to_string()),
            _ => Err("Anteil: ganze Zahl von 0 bis 100 Prozent, 0 = aus".into()),
        },
        "line_up_kbit" | "line_down_kbit" | "line_at" => match v.parse::<u64>() {
            Ok(n) if n <= 100_000_000_000 => Ok(n.to_string()),
            _ => Err("Messwert: ganze Zahl".into()),
        },
        "bridge_bw_kbit" | "bridge_seed_bw_kbit" => match v.parse::<u64>() {
            Ok(n) if n <= 10_000_000 => Ok(n.to_string()),
            _ => Err("Bandbreite: ganze Zahl in kbit/s, 0 = unbegrenzt".into()),
        },
        "onramp_mb_day" => match v.parse::<u64>() {
            Ok(n) if n <= 100_000_000 => Ok(n.to_string()),
            _ => Err("Tageslimit der Auslieferung: ganze Zahl in MB, 0 = unbegrenzt".into()),
        },
        "seed_scope" => match v {
            "angeboten" | "uploads" | "alles" => Ok(v.to_string()),
            _ => Err("Meldeumfang: angeboten, uploads oder alles".into()),
        },
        "max_sessions" => match v.parse::<u64>() {
            Ok(n) if n <= 100_000 => Ok(n.to_string()),
            _ => Err("Gleichzeitige Verbindungen: ganze Zahl, 0 = automatisch nach Gerät".into()),
        },
        "seed_mb_day" => match v.parse::<u64>() {
            Ok(n) if n <= 10_000_000 => Ok(n.to_string()),
            _ => Err("Tageslimit des Seeders: ganze Zahl in MB, 0 = unbegrenzt".into()),
        },
        "upload_part_gb" => match v.parse::<u64>() {
            Ok(n) if (1..=20).contains(&n) => Ok(n.to_string()),
            _ => Err("Größe eines Teils beim Hochladen: ganze Zahl in GB von 1 bis 20 (mehr passt nicht in einen Stream)".into()),
        },
        "upload_max_gb" => match v.parse::<u64>() {
            Ok(n) if (1..=5000).contains(&n) => Ok(n.to_string()),
            _ => Err("Größte Datei beim Hochladen: ganze Zahl in GB von 1 bis 5000".into()),
        },
        "export_gb" => match v.parse::<u64>() {
            Ok(n) if n <= 100_000 => Ok(n.to_string()),
            _ => Err("Größe von export/ in GB: ganze Zahl, 0 = unbegrenzt".into()),
        },
        "viewer_mode" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Nur Zuschauer: 0 (aus) oder 1 (an), wirkt nach Neustart".into()),
        },
        "viewer_keep_min" => match v.parse::<u64>() {
            Ok(n) if (5..=10_080).contains(&n) => Ok(n.to_string()),
            _ => Err("Zuschauer-Modus, Absicherung: Minuten von 5 bis 10080, nach denen ein nicht mehr benutzter Stream gelöscht wird".into()),
        },
        "census_public" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Zensus (Kennzahlen und Abdeckung für andere Nodes): 0 (aus) oder 1 (an)".into()),
        },
        "views_public" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Aufrufzahlen öffentlich: 0 (aus) oder 1 (an)".into()),
        },
        "node_on" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Node: 0 (aus) oder 1 (an)".into()),
        },
        "iroh_udp_port" => match v.parse::<u32>() {
            Ok(0) => Ok("0".into()),
            Ok(n) if (1024..=65535).contains(&n) => Ok(n.to_string()),
            _ => Err("iroh-UDP-Port: 0 (zufällig) oder 1024 bis 65535, wirkt nach Neustart".into()),
        },
        "anon_mode" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Anonym-Modus: 0 (aus) oder 1 (an), wirkt nach Neustart".into()),
        },
        "anon_socks" => {
            if crate::anon::valid_hostport(v) {
                Ok(v.to_string())
            } else {
                Err("SOCKS5-Adresse: Rechner:Port, zum Beispiel 127.0.0.1:9050".into())
            }
        }
        "iroh_dht" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("iroh-Adresse im DHT: 0 (aus) oder 1 (an)".into()),
        },
        "update_hint" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Hinweis auf neue Versionen: 0 (aus) oder 1 (an)".into()),
        },
        // Bereiche, die in den Benachrichtigungen nicht erscheinen sollen, mit Komma getrennt
        "notes_off" => {
            let l: Vec<&str> = v.split(',').map(|x| x.trim()).filter(|x| !x.is_empty()).collect();
            if l.iter().all(|x| crate::notes::KINDS.contains(x)) {
                Ok(l.join(","))
            } else {
                Err("Benachrichtigungen: unbekannter Bereich".into())
            }
        }
        "market_gossip" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Markt-Ankündigungen: 0 (aus) oder 1 (an)".into()),
        },
        "feed" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Feed: 0 (aus) oder 1 (an)".into()),
        },
        "feed_peers" => {
            let mut out: Vec<String> = Vec::new();
            for t in v.split(|c: char| c == ',' || c.is_whitespace()).filter(|x| !x.is_empty()) {
                crate::bridge_iroh::split_pinned(t)?;
                out.push(t.to_ascii_lowercase());
            }
            if out.len() > 8 {
                return Err("Feed-Kontakte: höchstens 8".into());
            }
            Ok(out.join(","))
        }
        "live_relay" => match v.parse::<u32>() {
            Ok(n) if n <= 50 => Ok(n.to_string()),
            _ => Err("Live weitergeben: 0 (aus) bis 50 Plätze".into()),
        },
        "up_measured" | "up_manual" => match v.parse::<f64>() {
            Ok(x) if (0.0..=100_000.0).contains(&x) => Ok(format!("{x:.2}")),
            _ => Err("Upload: Zahl in Mbit/s".into()),
        },
        "up_ts" => match v.parse::<u64>() {
            Ok(x) => Ok(x.to_string()),
            _ => Err("Zeitstempel erwartet".into()),
        },
        "up_share" => match v.parse::<u32>() {
            Ok(x) if (10..=95).contains(&x) => Ok(x.to_string()),
            _ => Err("Anteil für Streams: 10 bis 95 Prozent".into()),
        },
        "up_auto" | "speed_serve" | "agent_on" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("0 (aus) oder 1 (an)".into()),
        },
        "agent_budget" => match v.parse::<u64>() {
            Ok(n) if n <= 1_000_000 => Ok(n.to_string()),
            _ => Err("Tagesbudget: ganze Zahl von 0 (keine Grenze) bis 1000000 LBC".into()),
        },
        "speed_peer" => {
            let x = v.trim().to_ascii_lowercase();
            if x.is_empty() || (x.len() == 64 && x.bytes().all(|c| c.is_ascii_hexdigit())) {
                Ok(x)
            } else {
                Err("Messpartner: Node-ID mit 64 Hex-Zeichen".into())
            }
        }
        "live_helper" => match v.parse::<u32>() {
            Ok(n) if n <= 3 => Ok(n.to_string()),
            _ => Err("Helfer-Modus: 0 (aus) bis 3 Streams".into()),
        },
        "live_direct" => match v.parse::<u32>() {
            Ok(n) if (1..=100).contains(&n) => Ok(n.to_string()),
            _ => Err("Direkte Zuschauer beim Senden: 1 bis 100".into()),
        },
        "live_unknown" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Streams unbekannter Kanäle: 0 (ausblenden) oder 1 (anzeigen)".into()),
        },
        "mod_follow" => {
            let mut out: Vec<String> = Vec::new();
            for t in v.split(|c: char| c == ',' || c.is_whitespace()).filter(|x| !x.is_empty()) {
                if !crate::subs::is_hex40(t) {
                    return Err("Moderator-Kanäle: Kanal-IDs (40 Hex-Zeichen), durch Komma getrennt".into());
                }
                out.push(t.to_ascii_lowercase());
            }
            if out.len() > 20 {
                return Err("Moderator-Kanäle: höchstens 20".into());
            }
            Ok(out.join(","))
        }
        "feed_follow" => {
            let mut out: Vec<String> = Vec::new();
            for t in v.split(|c: char| c == ',' || c.is_whitespace()).filter(|x| !x.is_empty()) {
                if !crate::subs::is_hex40(t) {
                    return Err("Feed-Kanäle: Kanal-IDs (40 Hex-Zeichen), durch Komma getrennt".into());
                }
                out.push(t.to_ascii_lowercase());
            }
            if out.len() > 100 {
                return Err("Feed-Kanäle: höchstens 100".into());
            }
            Ok(out.join(","))
        }
        "mobile_data" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Im Mobilnetz von selbst laden: 0 (nein) oder 1 (ja)".into()),
        },
        "portmap" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Automatische Port-Freigabe: 0 (aus) oder 1 (an)".into()),
        },
        "hubs_auto" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Ersatz-Server selbst suchen: 0 (aus) oder 1 (an)".into()),
        },
        "reflector_auto" => match v {
            "0" | "1" => Ok(v.to_string()),
            _ => Err("Automatisch übernehmen: 0 (aus) oder 1 (an)".into()),
        },
        "reflector_public" => {
            if valid_hostport(v) {
                Ok(v.to_string())
            } else {
                Err("Öffentliche Reflector-Adresse: Host:Port, zum Beispiel 203.0.113.5:5566".into())
            }
        }
        "hubs" => {
            let list: Vec<&str> = v.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
            if list.is_empty() || list.len() > 6 || !list.iter().all(|h| valid_hostport(h)) {
                return Err("Wallet-Server: bis zu 6 Einträge Host:Port, durch Komma getrennt".into());
            }
            Ok(list.join(","))
        }
        "comment_url" => {
            if valid_https_url(v) {
                Ok(v.to_string())
            } else {
                Err("Kommentar-Server: eine https-Adresse, zum Beispiel https://comments.odysee.com/api/v2".into())
            }
        }
        _ => Err(format!("Unbekannte Einstellung: {key}")),
    }
}

pub fn parse(text: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for l in text.lines() {
        if let Some((k, v)) = l.split_once('\t') {
            if SPECS.iter().any(|s| s.key == k) {
                if let Ok(v) = validate(k, v) {
                    if !v.is_empty() {
                        m.insert(k.to_string(), v);
                    }
                }
            }
        }
    }
    m
}

pub fn to_text(m: &BTreeMap<String, String>) -> String {
    m.iter().map(|(k, v)| format!("{k}\t{v}\n")).collect()
}

pub fn load() -> BTreeMap<String, String> {
    std::fs::read_to_string(path()).map(|t| parse(&t)).unwrap_or_default()
}

/// Gespeicherter Wert (nur wenn gesetzt und gültig).
pub fn get(key: &str) -> Option<String> {
    load().remove(key)
}

/// Allgemeiner Node-Schalter (Startseite). Aus = keine eingehenden
/// Verbindungen annehmen, nichts ankündigen. Wert wird höchstens alle 2 s neu gelesen.
/// Zuschauer-Modus: Dieser Node bietet nichts an (kein Annehmen eingehender Blob-Verbindungen,
/// keine DHT-Ankündigung, kein Reflector, keine Brücke, keine automatischen Downloads).
pub fn viewer() -> bool {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};
    static LAST: AtomicU64 = AtomicU64::new(0);
    static ON: AtomicBool = AtomicBool::new(false);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    let last = LAST.load(Ordering::Relaxed);
    if last == 0 || now.saturating_sub(last) > 2000 {
        LAST.store(now, Ordering::Relaxed);
        ON.store(get("viewer_mode").as_deref() == Some("1") || crate::anon::on(), Ordering::Relaxed);
    }
    ON.load(Ordering::Relaxed)
}

pub fn node_on() -> bool {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};
    static LAST: AtomicU64 = AtomicU64::new(0);
    static ON: AtomicBool = AtomicBool::new(true);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    let last = LAST.load(Ordering::Relaxed);
    if last == 0 || now.saturating_sub(last) > 2000 {
        LAST.store(now, Ordering::Relaxed);
        ON.store(get("node_on").as_deref() != Some("0"), Ordering::Relaxed);
    }
    ON.load(Ordering::Relaxed)
}

pub fn get_u64(key: &str) -> Option<u64> {
    get(key).and_then(|v| v.parse().ok())
}

/// Alles-oder-nichts: erst alle Werte prüfen, dann atomar schreiben.
pub fn set_many(pairs: &[(String, String)]) -> Result<(), String> {
    set_many_at(&path(), pairs)
}

pub fn set_many_at(file: &str, pairs: &[(String, String)]) -> Result<(), String> {
    if pairs.is_empty() {
        return Err("Nichts zu speichern".into());
    }
    let mut checked = Vec::new();
    for (k, v) in pairs {
        checked.push((k.clone(), validate(k, v)?));
    }
    let mut m = std::fs::read_to_string(file).map(|t| parse(&t)).unwrap_or_default();
    let seeder = |m: &BTreeMap<String, String>| m.get("offer_seed").is_some_and(|v| v == "1");
    let was = seeder(&m);
    for (k, v) in checked {
        if v.is_empty() {
            m.remove(&k);
        } else {
            m.insert(k, v);
        }
    }
    // Wer die Rolle Seeder jetzt wählt, gibt auch direkt ab, das steht dabei. Wer sie schon hatte, wird vorher gefragt.
    if !was && seeder(&m) {
        m.entry("seed_direct".into()).or_insert_with(|| "1".into());
    }
    let tmp = format!("{file}.tmp");
    std::fs::write(&tmp, to_text(&m)).map_err(|e| format!("Speichern fehlgeschlagen: {e}"))?;
    std::fs::rename(&tmp, file).map_err(|e| format!("Speichern fehlgeschlagen: {e}"))?;
    Ok(())
}

pub fn json() -> String {
    let m = load();
    let items: Vec<String> = SPECS
        .iter()
        .map(|s| format!("{{\"key\":{},\"value\":{},\"default\":{}}}", json_str(s.key), json_str(m.get(s.key).map(|v| v.as_str()).unwrap_or("")), json_str(s.default)))
        .collect();
    format!("{{\"ok\":true,\"settings\":[{}]}}", items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wer_seeder_wird_gibt_auch_direkt_ab() {
        let f = std::env::temp_dir().join(format!("lbry-seed-{}.tsv", std::process::id()));
        let f = f.to_str().unwrap();
        let set = |k: &str, v: &str| set_many_at(f, &[(k.into(), v.into())]).unwrap();
        let get = |k: &str| parse(&std::fs::read_to_string(f).unwrap()).get(k).cloned();
        set("offer_seed", "1");
        assert_eq!(get("seed_direct").as_deref(), Some("1"));
        // Ausgeschaltet bleibt ausgeschaltet, auch wenn die Rolle wechselt
        set("seed_direct", "0");
        set("offer_seed", "0");
        set("offer_seed", "1");
        assert_eq!(get("seed_direct").as_deref(), Some("0"));
        // Wer schon Seeder war, bekommt es nicht untergeschoben
        std::fs::write(f, "offer_seed\t1\n").unwrap();
        set("offer_seed", "1");
        set("portmap", "1");
        assert_eq!(get("seed_direct"), None);
        std::fs::remove_file(f).unwrap();
    }

    #[test]
    fn werte_pruefen() {
        assert_eq!(validate("pay_limit_lbc", " 5 ").unwrap(), "5");
        assert_eq!(validate("kdf_max_lbc", "0").unwrap(), "0");
        assert_eq!(validate("kdf_max_lbc", "250000").unwrap(), "250000");
        assert!(validate("kdf_max_lbc", "-1").is_err());
        assert_eq!(validate("evict_oldest", " 1 ").unwrap(), "1");
        assert!(validate("evict_oldest", "ja").is_err());
        assert!(validate("pay_limit_lbc", "0").is_err() && validate("pay_limit_lbc", "10000001").is_err() && validate("pay_limit_lbc", "1.5").is_err() && validate("pay_limit_lbc", "-3").is_err());
        assert_eq!(validate("lock_min", "").unwrap(), "");
        assert!(validate("lock_min", "241").is_err() && validate("lock_min", "x").is_err() && validate("lock_min", "0").is_ok());
        assert!(validate("reflector_upstream", "reflector.lbry.com:5566").is_ok());
        for bad in ["http://x.com:1", "x.com", "x.com:0", "a b:1", "x.com:1/p"] {
            assert!(validate("reflector_upstream", bad).is_err(), "{bad}");
        }
        assert_eq!(validate("hubs", "a.com:50001 , b.org:50002").unwrap(), "a.com:50001,b.org:50002");
        assert!(validate("hubs", "a.com:1,b").is_err() && validate("hubs", "1.com:1,2.com:1,3.com:1,4.com:1,5.com:1,6.com:1,7.com:1").is_err());
        assert!(validate("comment_url", "https://comments.odysee.com/api/v2").is_ok());
        for bad in ["http://x.com/api", "https://", "https://x.com/a b", "https://x.com/?q=1", "ftp://x.com", "https://user@x.com/a"] {
            assert!(validate("comment_url", bad).is_err(), "{bad}");
        }
        assert!(validate("unbekannt", "1").is_err());
        // Datenmenge pro Peer: 0 = unbegrenzt, sonst ganze GB
        assert_eq!(validate("peer_daily_gb", "0").unwrap(), "0");
        assert_eq!(validate("peer_daily_gb", " 25 ").unwrap(), "25");
        assert!(validate("peer_daily_gb", "-1").is_err() && validate("peer_daily_gb", "1.5").is_err() && validate("peer_daily_gb", "100001").is_err() && validate("peer_daily_gb", "viel").is_err());
    }

    #[test]
    fn speichern_lesen_zuruecksetzen() {
        let dir = std::env::temp_dir().join(format!("settings-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("s.tsv");
        let f = f.to_str().unwrap();
        set_many_at(f, &[("pay_limit_lbc".into(), "5".into()), ("lock_min".into(), "30".into())]).unwrap();
        let m = parse(&std::fs::read_to_string(f).unwrap());
        assert_eq!(m.get("pay_limit_lbc").map(|s| s.as_str()), Some("5"));
        assert_eq!(m.get("lock_min").map(|s| s.as_str()), Some("30"));
        // ein ungültiger Wert verhindert alles
        assert!(set_many_at(f, &[("lock_min".into(), "60".into()), ("hubs".into(), "kaputt".into())]).is_err());
        let m = parse(&std::fs::read_to_string(f).unwrap());
        assert_eq!(m.get("lock_min").map(|s| s.as_str()), Some("30"));
        // leer = zurück auf Standard
        set_many_at(f, &[("lock_min".into(), "".into())]).unwrap();
        let m = parse(&std::fs::read_to_string(f).unwrap());
        assert!(m.get("lock_min").is_none() && m.get("pay_limit_lbc").is_some());
        // beschädigte Zeilen werden ignoriert
        assert_eq!(parse("lock_min\t999\nx\ty\nhubs\t\npay_limit_lbc\t7\n").len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
