//! LBRY Oxide als App. Der Node läuft im selben Prozess (Bibliothek `lbry_node`), das Fenster zeigt die
//! Oberfläche des Nodes auf 127.0.0.1. Die Startseite (app/dist/index.html) wartet, bis der Node antwortet.
use tauri::Manager;

/// TCP-Port für Blobs und Port der Oberfläche. Wie beim Programm: 5555 und 5580.
const BLOB_PORT: u16 = 5555;
const UI_PORT: u16 = 5580;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Alle Dateien des Nodes (blobs/, Einstellungen, Wallet) liegen im Datenordner der App.
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let dir = dir.to_string_lossy().to_string();

            // "Node neu starten" in der Oberfläche: Die App startet sich neu (Windows). Auf dem Handy beendet sie sich;
            // man öffnet sie wieder.
            let handle = app.handle().clone();
            lbry_node::set_restart_handler(Box::new(move || {
                #[cfg(desktop)]
                handle.restart();
                #[cfg(mobile)]
                handle.exit(0);
            }));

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
