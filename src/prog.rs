//! Andere Programme starten.
//!
//! In der Windows-App läuft der Node ohne Konsole. Startet er dort ein Konsolenprogramm, öffnet Windows dafür ein eigenes Fenster:
//! Es blitzt bei jedem kurzen Aufruf auf, und wer es schließt, beendet das Programm. Deshalb beginnt jeder Start mit `command`.

use std::ffi::OsStr;
use std::process::Command;

/// Kein Konsolenfenster (`CREATE_NO_WINDOW`).
#[cfg(windows)]
pub const NO_WINDOW: u32 = 0x0800_0000;

/// Wie `Command::new`, unter Windows ohne Fenster.
pub fn command(prog: impl AsRef<OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(prog);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, NO_WINDOW);
    c
}

/// Name des laufenden Programms mit dieser Nummer. Leer, wenn es keines gibt oder das System ihn hier nicht nennt (Windows).
pub fn name_of(pid: u32) -> String {
    #[cfg(target_os = "macos")]
    let name = crate::mac::process_name(pid);
    #[cfg(not(target_os = "macos"))]
    let name = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
    name.trim().to_string()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    fn sources(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                sources(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }

    #[test]
    fn jeder_programmstart_geht_ohne_fenster() {
        let mut files = Vec::new();
        sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
        assert!(files.len() > 100, "{} Dateien", files.len());
        let direct = ["Command", "::new("].concat();
        let bad: Vec<String> = files
            .iter()
            .filter(|p| !p.ends_with("prog.rs") && !p.ends_with("lbrykeys.rs")) // dort nur im Test
            .filter(|p| std::fs::read_to_string(p).unwrap_or_default().contains(&direct))
            .map(|p| p.display().to_string())
            .collect();
        assert!(bad.is_empty(), "bitte crate::prog::command benutzen: {bad:?}");
    }

    #[test]
    fn startet_ein_programm() {
        let mut c = if cfg!(windows) { super::command("cmd") } else { super::command("sh") };
        let o = c.args(if cfg!(windows) { ["/C", "echo ok"] } else { ["-c", "echo ok"] }).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "ok");
    }
}
