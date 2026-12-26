// Kein Konsolenfenster unter Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Zweiter Start mit Administratorrechten: ändert nur die Windows-Firewall, ohne Fenster und ohne Node
    if let Some(code) = lbry_node::cli_only() {
        std::process::exit(code);
    }
    lbry_app_lib::run()
}
