use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResourceLevel {
    Minimal,
    Light,
    Normal,
    Full,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OperationMode {
    Simple,
    Pro,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeConfig {
    pub resource_level: ResourceLevel,
    pub operation_mode: OperationMode,
    pub storage_limit_gb: u64,
    pub visible: bool,
    /// So viel vom Speicher darf der Reflector mit fremden Blobs füllen (0 = aus).
    #[serde(default)]
    pub reflector_gb: u64,
}

impl NodeConfig {
    pub fn default() -> Self {
        Self {
            resource_level: ResourceLevel::Light,
            operation_mode: OperationMode::Simple,
            storage_limit_gb: 10,
            visible: true,
            reflector_gb: 0,
        }
    }

    pub fn print_status(&self) {
        println!("LBRY Oxide Status");
        println!("----------------");
        println!("Modus:            {:?}", self.operation_mode);
        println!("Ressourcen-Stufe: {:?}", self.resource_level);
        println!("Speicher-Limit:   {} GB", self.storage_limit_gb);
        println!("Sichtbar:         {}", self.visible);
        println!("Reflector-Quota:  {} GB (0 = aus)", self.reflector_gb);
        println!();
    }

    pub fn save(&self, path: &str) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Fehler beim Serialisieren: {}", e))?;
        // Erst daneben schreiben, dann umbenennen: Wer gleichzeitig liest, sieht nie eine leere Datei.
        let tmp = format!("{path}.tmp");
        fs::write(&tmp, json).and_then(|_| fs::rename(&tmp, path)).map_err(|e| format!("Fehler beim Speichern: {}", e))?;
        Ok(())
    }

    /// Speicher-Limit in GB. Ist die Datei gerade nicht lesbar, gilt der zuletzt gelesene Wert, sonst „kein Limit“:
    /// Ein geratenes kleines Limit ließe das automatische Löschen den ganzen Bestand abräumen.
    pub fn limit_gb() -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static LAST: AtomicU64 = AtomicU64::new(100_000);
        match Self::load("node_config.json") {
            Ok(c) => {
                LAST.store(c.storage_limit_gb, Ordering::Relaxed);
                c.storage_limit_gb
            }
            Err(_) if !Path::new("node_config.json").exists() => Self::default().storage_limit_gb,
            Err(_) => LAST.load(Ordering::Relaxed),
        }
    }

    pub fn load(path: &str) -> Result<Self, String> {
        if !Path::new(path).exists() {
            return Err("Config-Datei existiert noch nicht".to_string());
        }
        let data = fs::read_to_string(path)
            .map_err(|e| format!("Fehler beim Lesen: {}", e))?;
        let config = serde_json::from_str(&data)
            .map_err(|e| format!("Fehler beim Parsen: {}", e))?;
        Ok(config)
    }
}