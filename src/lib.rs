mod prog;
mod thr;
#[path = "blobs/blobindex.rs"]
mod blobindex;
#[path = "trade/kdf.rs"]
mod kdf;
#[path = "blobs/blob.rs"]
mod blob;
#[path = "net/caps.rs"]
mod caps;
#[path = "net/newver.rs"]
mod newver;
#[path = "net/selfcheck.rs"]
mod selfcheck;
#[allow(dead_code)]
#[path = "net/seedset.rs"]
mod seedset;
#[path = "net/bridge_core.rs"]
mod bridge_core;
#[path = "net/bridge_iroh.rs"]
mod bridge_iroh;
#[path = "social/feed.rs"]
mod feed;
#[path = "social/feed_cards.rs"]
mod feed_cards;
#[path = "social/feed_img.rs"]
mod feed_img;
#[path = "social/feed_meet.rs"]
mod feed_meet;
#[path = "social/feed_net.rs"]
mod feed_net;
#[path = "social/notes.rs"]
mod notes;
#[path = "content/modlist.rs"]
mod modlist;
#[path = "net/anon.rs"]
mod anon;
#[path = "trade/alarms.rs"]
mod alarms;
#[path = "trade/trend.rs"]
mod trend;
#[path = "trade/scan.rs"]
mod scan;
#[path = "social/market.rs"]
mod market;
#[path = "social/plive.rs"]
mod plive;
#[path = "net/whohas.rs"]
mod whohas;
#[path = "net/gossip_probe.rs"]
mod gossip_probe;
#[path = "net/blobex.rs"]
mod blobex;
#[path = "content/channel.rs"]
mod channel;
#[path = "net/rescue.rs"]
mod rescue;
#[path = "stats/resources.rs"]
mod resources;
#[cfg(target_os = "macos")]
#[path = "stats/mac.rs"]
mod mac;
#[path = "content/comments.rs"]
mod comments;
mod web;
#[path = "content/publish.rs"]
mod publish;
#[path = "content/pubthumb.rs"]
mod pubthumb;
#[path = "content/claim.rs"]
mod claim;
mod config;
#[path = "net/dht.rs"]
mod dht;
#[path = "net/hub.rs"]
mod hub;
#[path = "net/hubfind.rs"]
mod hubfind;
#[path = "net/hublists.rs"]
mod hublists;
#[path = "wallet/lbrykeys.rs"]
mod lbrykeys;
#[path = "content/subs.rs"]
mod subs;
#[path = "wallet/spv.rs"]
mod spv;
#[path = "wallet/spv_run.rs"]
mod spv_run;
#[path = "content/subs_run.rs"]
mod subs_run;
#[path = "wallet/tx.rs"]
mod tx;
#[path = "net/network.rs"]
mod network;
#[path = "net/deliver.rs"]
mod deliver;
#[path = "blobs/export_clean.rs"]
mod export_clean;
#[path = "net/portmap.rs"]
mod portmap;
#[path = "net/firewall.rs"]
mod firewall;
mod node;
#[path = "reflector/reflector.rs"]
mod reflector;
#[path = "reflector/reflector_run.rs"]
mod reflector_run;
#[path = "reflector/reflect_client.rs"]
mod reflect_client;
#[path = "reflector/reflect_run.rs"]
mod reflect_run;
#[path = "reflector/reflectors.rs"]
mod reflectors;
#[path = "net/netlog.rs"]
mod netlog;
#[path = "net/perflog.rs"]
mod perflog;
#[path = "blobs/shelf.rs"]
mod shelf;
#[path = "blobs/storage_map.rs"]
mod storage_map;
#[path = "blobs/volumes.rs"]
mod volumes;
#[path = "net/linetest.rs"]
mod linetest;
#[path = "net/onramp_cache.rs"]
mod onramp_cache;
#[path = "stats/stats.rs"]
mod stats;
#[path = "content/followers.rs"]
mod followers;
#[path = "stats/traffic.rs"]
mod traffic;
#[path = "blobs/meta_store.rs"]
mod meta_store;
mod settings;
#[path = "content/guest.rs"]
mod guest;
#[path = "net/homeui.rs"]
mod homeui;
#[path = "blobs/blobtrack.rs"]
mod blobtrack;
#[path = "blobs/progressive.rs"]
mod progressive;
#[path = "trade/price.rs"]
mod price;
#[path = "content/thumbs.rs"]
mod thumbs;
#[path = "blobs/storage.rs"]
mod storage;
#[path = "blobs/streams.rs"]
mod streams;
#[path = "blobs/evict.rs"]
mod evict;
#[path = "blobs/evict_run.rs"]
mod evict_run;
#[path = "blobs/seen.rs"]
mod seen;
#[path = "social/viewer.rs"]
mod viewer;
#[path = "blobs/chansize.rs"]
mod chansize;
#[path = "social/live.rs"]
mod live;
#[path = "blobs/limits.rs"]
mod limits;
#[path = "blobs/served.rs"]
mod served;
#[path = "content/viewcount.rs"]
mod viewcount;
#[path = "stats/census.rs"]
mod census;
#[path = "stats/census_days.rs"]
mod census_days;
#[path = "content/getall.rs"]
mod getall;
#[path = "content/lists.rs"]
mod lists;
#[path = "content/mirror.rs"]
mod mirror;
#[path = "content/gitrepo.rs"]
mod gitrepo;
#[path = "content/readme.rs"]
mod readme;
#[path = "content/projects.rs"]
mod projects;
#[path = "content/picks.rs"]
mod picks;
#[path = "net/geoip.rs"]
mod geoip;
#[path = "net/http.rs"]
mod http;
#[path = "content/mkstream.rs"]
mod mkstream;
#[path = "content/ffsetup.rs"]
mod ffsetup;
#[path = "content/lbcd.rs"]
mod lbcd;
#[path = "content/inventory.rs"]
mod inventory;
#[path = "content/openwork.rs"]
mod openwork;
#[path = "content/mine.rs"]
mod mine;
#[path = "net/way.rs"]
mod way;
#[path = "net/mesh.rs"]
mod mesh;
#[path = "net/droid.rs"]
mod droid;
#[path = "content/relbatch.rs"]
mod relbatch;
#[path = "content/keeper.rs"]
mod keeper;
#[path = "content/pins.rs"]
mod pins;
#[path = "content/pause.rs"]
mod pause;
#[path = "content/filecheck.rs"]
mod filecheck;
#[path = "blobs/dellog.rs"]
mod dellog;
#[path = "blobs/scrub.rs"]
mod scrub;
#[path = "content/studio.rs"]
mod studio;
#[path = "content/ytsync.rs"]
mod ytsync;
#[path = "content/agentop.rs"]
mod agentop;
#[path = "content/upload_run.rs"]
mod upload_run;
mod ui;
#[path = "wallet/vault.rs"]
mod vault;
#[path = "wallet/pay.rs"]
mod pay;
#[path = "wallet/chankeys.rs"]
mod chankeys;
#[path = "wallet/wallet_run.rs"]
mod wallet_run;
#[path = "wallet/words.rs"]
mod words;
#[path = "wallet/wallet.rs"]
mod wallet;
// protocol.rs entfernt: war ungenutzt (alter SHA-256-Chat-Prototyp).

/// Aufrufe, die etwas erledigen und keinen Node starten: Das Programm endet dann mit diesem Wert. Eine App fragt hier vor ihrem Fenster nach.
pub fn cli_only() -> Option<i32> {
    firewall::cli(&std::env::args().collect::<Vec<_>>())
}

/// Programmstart von der Kommandozeile (das Programm `lbry-oxide` ruft nur diese Funktion auf).
pub fn run_cli() {
    if let Some(code) = cli_only() {
        std::process::exit(code);
    }
    run_with_args(std::env::args().collect());
}

/// Node im selben Prozess wie eine App (Tauri: Windows, Android). Läuft, bis der Prozess endet.
/// `data_dir` ist der beschreibbare Ordner der App, `blob_port` der TCP-Port für Blobs, `ui_port` der Port der Oberfläche.
pub fn run_embedded(data_dir: &str, blob_port: u16, ui_port: u16) {
    std::env::set_var("LBRY_NO_BROWSER", "1");
    run_with_args(vec![
        "lbry-node".to_string(),
        "--data-dir".to_string(),
        data_dir.to_string(),
        "--ui-port".to_string(),
        ui_port.to_string(),
        blob_port.to_string(),
    ]);
}

/// Die App wird geschlossen: Begleitprogramme sauber beenden.
pub fn on_exit() {
    bridge_iroh::on_exit();
    lbcd::on_exit();
    kdf::on_exit();
}

/// Erster Start auf dem Handy: ruhige Voreinstellungen (keine Portfreigabe am Router, nicht im DHT eingetragen; siehe auch `limits::phone`).
/// Wirkt nur einmal (Marker-Datei) und nur, wenn es noch keine eigene Einstellung gibt. Danach entscheidet der Nutzer
/// unter Einstellungen → Handy & Akku. Auf Android immer, sonst nur mit LBRY_MOBILE_DEFAULTS=1.
fn mobile_defaults_once() {
    if !(cfg!(target_os = "android") || std::env::var("LBRY_MOBILE_DEFAULTS").as_deref() == Ok("1")) {
        return;
    }
    let marker = "mobile_defaults_v1";
    if std::path::Path::new(marker).exists() {
        return;
    }
    if settings::get("portmap").is_none() {
        let _ = settings::set_many(&[("portmap".to_string(), "0".to_string())]);
    }
    if !std::path::Path::new("node_config.json").exists() {
        let mut c = config::NodeConfig::default();
        c.visible = false;
        let _ = c.save("node_config.json");
    }
    let _ = std::fs::write(marker, "1");
}

/// Die App kann festlegen, was "Node neu starten" in der Oberfläche tut (sonst startet sich das Programm selbst neu).
pub fn set_restart_handler(f: Box<dyn Fn() + Send + Sync>) {
    let _ = ui::RESTART_HANDLER.set(f);
}

/// Hält fest, wenn ein Thread abstürzt (sonst bleibt er unbemerkt stehen): Zeile in panic.log (höchstens ~200 KB) und im Log.
fn install_panic_log() {
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let th = std::thread::current();
        let line = format!(
            "{} Thread {:?}: {}\n",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
            th.name().unwrap_or("?"),
            info
        );
        log::error!("Absturz in einem Thread: {}", line.trim());
        let big = std::fs::metadata("panic.log").map(|m| m.len() > 200_000).unwrap_or(false);
        if big {
            let _ = std::fs::remove_file("panic.log");
        }
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("panic.log") {
            let _ = f.write_all(line.as_bytes());
        }
        old(info);
    }));
}

/// Verhindert zwei Nodes im selben Datenordner (sie würden sich Blobs und Einstellungen zerschießen).
/// node.lock enthält die Prozess-Nummer. Geprüft wird nur unter Linux (über /proc) und macOS; eine veraltete Datei blockiert nie.
/// Startet sich die App auf dem Mac neu, läuft die alte noch einen Augenblick. Deshalb wartet der neue Node bis zu 10 s auf ihr Ende.
fn take_instance_lock() -> bool {
    let me = std::process::id();
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if let Some(old) = std::fs::read_to_string("node.lock").ok().and_then(|t| t.trim().parse::<u32>().ok()) {
        let taken = || {
            let theirs = prog::name_of(old);
            old != me && !theirs.is_empty() && theirs == prog::name_of(me)
        };
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while taken() {
            if std::time::Instant::now() > end {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    }
    let _ = std::fs::write("node.lock", me.to_string());
    true
}

fn run_with_args(mut args: Vec<String>) {
    limits::memory_setup();
    limits::raise_open_files();
    limits::start_housekeeping();
    selfcheck::start();
    {
        // iroh/quinn schreiben jedes Paket ins Log (mehrere Zeilen pro Sekunde). Alles von diesen
        // Modulen unterhalb von "warn" wird hier verworfen, unabhängig von RUST_LOG.
        // Zum Debuggen: LBRY_DEBUG_IROH=1.
        struct Quiet(env_logger::Logger, bool);
        impl log::Log for Quiet {
            fn enabled(&self, m: &log::Metadata) -> bool {
                self.0.enabled(m) && !(self.1 && m.level() > log::Level::Warn && Quiet::laut(m.target()))
            }
            fn log(&self, r: &log::Record) {
                if self.enabled(r.metadata()) {
                    self.0.log(r);
                }
            }
            fn flush(&self) {
                self.0.flush();
            }
        }
        impl Quiet {
            fn laut(t: &str) -> bool {
                ["iroh", "tracing", "quinn", "noq", "netwatch", "portmapper", "swarm_discovery", "hickory", "n0_", "rustls", "tokio"]
                    .iter()
                    .any(|p| t == *p || t.starts_with(&format!("{p}::")) || t.starts_with(&format!("{p}_")))
            }
        }
        let inner = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).build();
        let max = inner.filter();
        let quiet = std::env::var("LBRY_DEBUG_IROH").as_deref() != Ok("1");
        if log::set_boxed_logger(Box::new(Quiet(inner, quiet))).is_ok() {
            log::set_max_level(max);
        }
    }

    // Hilfsbefehl für Veröffentlichungen: lädt KDF (beide Systeme) und die Coin-Dateien in einen Ordner `kdf-bundle`.
    if args.len() >= 2 && args[1] == "--make-kdf-bundle" {
        let out = args.get(2).cloned().unwrap_or_else(|| "kdf-bundle".to_string());
        match kdf::make_bundle(std::path::Path::new(&out)) {
            Ok(()) => println!("Fertig: {out} (neben die Programmdatei des Nodes legen)"),
            Err(e) => {
                eprintln!("Fehler: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    // Sidecar-Schalter, vor allem anderen ausgewertet und aus der Argumentliste entfernt:
    //   --data-dir <Ordner>   alle Dateien (blobs/, Einstellungen, ...) liegen in diesem Ordner
    //   --ui-port <Port>      Port der lokalen Oberfläche und API (sonst 5580)
    //   --api-token <Schlüssel>  verlangt diesen Schlüssel für Oberfläche und API (besser: Umgebungsvariable LBRY_API_TOKEN)
    //   --exit-with-parent    beendet den Node, sobald die startende App stirbt (stdin wird geschlossen)
    {
        let mut exit_with_parent = false;
        let mut data_dir: Option<String> = None;
        let mut i = 1;
        while i < args.len() {
            if args[i] == "--exit-with-parent" {
                exit_with_parent = true;
                args.remove(i);
            } else if args[i] == "--data-dir" && i + 1 < args.len() {
                data_dir = Some(args[i + 1].clone());
                args.drain(i..i + 2).for_each(drop);
            } else if args[i] == "--api-token" && i + 1 < args.len() {
                std::env::set_var("LBRY_API_TOKEN", &args[i + 1]);
                args.drain(i..i + 2).for_each(drop);
            } else if args[i] == "--ui-port" && i + 1 < args.len() {
                std::env::set_var("LBRY_UI_PORT", &args[i + 1]);
                args.drain(i..i + 2).for_each(drop);
            } else {
                i += 1;
            }
        }
        if data_dir.is_none() {
            data_dir = std::env::var("LBRY_DATA_DIR").ok().filter(|d| !d.is_empty());
        }
        if let Some(d) = data_dir {
            if let Err(e) = std::fs::create_dir_all(&d).and_then(|_| std::env::set_current_dir(&d)) {
                eprintln!("data-dir {d}: {e}");
                std::process::exit(2);
            }
            mobile_defaults_once();
        }
        if exit_with_parent {
            crate::thr::spawn(|| {
                use std::io::Read;
                let mut buf = [0u8; 256];
                let mut si = std::io::stdin();
                loop {
                    match si.read(&mut buf) {
                        Ok(0) | Err(_) => std::process::exit(0),
                        Ok(_) => {}
                    }
                }
            });
        }
    }

    if args.get(1).map(|s| s.as_str()) == Some("--split") {
        let path = args.get(2).map(|s| s.as_str()).unwrap_or("send.txt");
        match blobex::split_file(path) {
            Ok(h) => println!("sd {h}"),
            Err(e) => eprintln!("split: {e}"),
        }
        return;
    }
    if args.get(1).map(|s| s.as_str()) == Some("--assemble") {
        let h = args.get(2).map(|s| s.as_str()).unwrap_or("");
        let out = args.get(3).map(|s| s.as_str()).unwrap_or("out.bin");
        match blobex::assemble_sd(h, out) {
            Ok(n) => println!("assembled {out} {n}"),
            Err(e) => eprintln!("assemble: {e}"),
        }
        return;
    }

    {
        if args.get(1).map(|s| s.as_str()) == Some("--iroh-listen") {
            bridge_iroh::test_listen();
            return;
        }
        if args.get(1).map(|s| s.as_str()) == Some("--iroh-dial") {
            bridge_iroh::test_dial(args.get(2).map(|s| s.as_str()).unwrap_or(""), args.get(3).and_then(|v| v.parse().ok()).unwrap_or(5));
            return;
        }
    }

    if args.get(1).map(|s| s.as_str()) == Some("--gossip-probe") {
        gossip_probe::run(&args[2..]);
        return;
    }

    if args.get(1).map(|s| s.as_str()) == Some("--rescue-list") {
        rescue::run(&args[2..]);
        return;
    }

    if args.get(1).map(|s| s.as_str()) == Some("--census") {
        census::run(&args[2..]);
        return;
    }

    if args.get(1).map(|s| s.as_str()) == Some("--portmap-test") {
        portmap::test(args.get(2).and_then(|v| v.parse().ok()).unwrap_or(4444));
        return;
    }

    let port: u16 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(5555);

    install_panic_log();
    if !take_instance_lock() {
        eprintln!("Im Ordner {:?} läuft schon ein Node (siehe node.lock). Zweiter Start abgebrochen.", std::env::current_dir().unwrap_or_default());
        std::process::exit(3);
    }

    blobindex::try_load();
    kdf::cleanup_orphan();
    kdf::adopt_bundle();
    lbcd::autostart();
    crate::thr::start_sampler();
    // DHT erst starten, wenn der TCP-Port feststeht (wird im DHT angekündigt).
    let anon = crate::anon::on();
    if anon {
        eprintln!("ANONYM-MODUS: alle Verbindungen nur über SOCKS5 {}. DHT, UPnP, iroh (Feed/Brücke/Markt), Handel und eingehende Verbindungen sind aus.", crate::anon::socks_addr());
    } else {
        crate::thr::spawn(move || dht::run_with_tcp_port(port));
        census::start();
        feed_meet::start();
    }

    export_clean::start(); // vor der Oberfläche: räumt Reste vom letzten Mal weg
    crate::thr::spawn(move || ui::run(port));
    if !anon {
        portmap::start(port);
    }
    firewall::start(port);
    scrub::start(port);
    keeper::start(port);
    pins::start(port);
    projects::start(port);
    mirror::start();
    bridge_iroh::set_blob_port(port);
    if !anon {
        bridge_iroh::start_from_env();
    }
    reflectors::start();
    onramp_cache::start();
    perflog::start();

    let connect_to = args.get(2).cloned().or_else(|| {
        if port == 5555 {
            None
        } else {
            std::fs::read_to_string("peers.txt")
                .ok()
                .and_then(|t| t.lines().next().map(|l| l.trim().to_string()))
                .filter(|s| !s.is_empty())
        }
    });
    let get_hash = args.get(3).cloned();

    node::Node::start(port, connect_to, get_hash);
}
