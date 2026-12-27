//! LBRY Oxide als App. Der Node läuft im selben Prozess (Bibliothek `lbry_node`), das Fenster zeigt die
//! Oberfläche des Nodes auf 127.0.0.1. Die Startseite (app/dist/index.html) wartet, bis der Node antwortet.
use tauri::Manager;

#[cfg(target_os = "macos")]
mod mac;

/// TCP-Port für Blobs und Port der Oberfläche. Wie beim Programm: 5555 und 5580.
const BLOB_PORT: u16 = 5555;
const UI_PORT: u16 = 5580;

/// Öffnet eine Adresse im Standardbrowser.
#[cfg(windows)]
fn open_outside(url: &str) {
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(wnd: *const u8, verb: *const u16, file: *const u16, args: *const u16, dir: *const u16, show: i32) -> isize;
    }
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (verb, file) = (wide("open"), wide(url));
    // 1 = SW_SHOWNORMAL
    unsafe { ShellExecuteW(std::ptr::null(), verb.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), 1) };
}

#[cfg(all(desktop, not(windows)))]
fn open_outside(url: &str) {
    let _ = std::process::Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" }).arg(url).spawn();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Alle Dateien des Nodes (blobs/, Einstellungen, Wallet) liegen im Datenordner der App.
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let dir = dir.to_string_lossy().to_string();
            #[cfg(target_os = "macos")]
            mac::bundled_kdf();

            // "Node neu starten" in der Oberfläche: Die App startet sich neu. Auf dem Handy beendet sie sich; man öffnet sie wieder.
            let handle = app.handle().clone();
            lbry_node::set_restart_handler(Box::new(move || {
                #[cfg(target_os = "macos")]
                if mac::open_again() {
                    return handle.exit(0);
                }
                #[cfg(desktop)]
                handle.restart();
                #[cfg(mobile)]
                handle.exit(0);
            }));

            // Das Fenster steht in tauri.conf.json (`create: false`) und entsteht hier, damit Links nach draußen aufgehen: Was ein eigenes
            // Fenster will, kommt in den Standardbrowser. Ohne das tut ein Klick darauf nichts.
            let win = tauri::WebviewWindowBuilder::from_config(app.handle(), &app.config().app.windows[0])?;
            #[cfg(desktop)]
            let win = win.on_new_window(|url, _| {
                if matches!(url.scheme(), "http" | "https" | "mailto") {
                    open_outside(url.as_str());
                }
                tauri::webview::NewWindowResponse::Deny
            });
            #[cfg(target_os = "macos")]
            let win = win.maximized(false).on_download(|_, e| mac::download(e));
            let win = win.build()?;
            #[cfg(target_os = "macos")]
            {
                win.with_webview(mac::fill_screen)?;
                win.with_webview(mac::dialogs)?;
                mac::keep_running();
            }
            // Für die Prüfläufe auf echtem Windows und echtem Mac (scripts/windows-fenster.ps1, scripts/mac-pruefen.py): Was in dieser Datei
            // steht, führt die Oberfläche aus. So lassen sich Links, Rückfragen und Downloads ohne Hand am Rechner auslösen
            if let Some(file) = std::env::var_os("LBRY_APP_PROBE").map(std::path::PathBuf::from) {
                std::thread::spawn(move || loop {
                    if let Ok(js) = std::fs::read_to_string(&file) {
                        let _ = std::fs::remove_file(&file);
                        let _ = win.eval(js);
                    }
                    std::thread::sleep(std::time::Duration::from_millis(300));
                });
            }

            std::thread::Builder::new()
                .name("lbry-node".into())
                .stack_size(8 * 1024 * 1024)
                .spawn(move || lbry_node::run_embedded(&dir, BLOB_PORT, UI_PORT))?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("LBRY Oxide: App konnte nicht starten")
        .run(|_, e| {
            if let tauri::RunEvent::Exit = e {
                lbry_node::on_exit();
            }
        });
}
