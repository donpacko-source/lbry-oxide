use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Wallet {
    pub created: bool,
    pub label: String,
    pub address_preview: String,
    pub secret_hex: String,
}

impl Wallet {
    pub fn new() -> Self {
        let mut secret = [0u8; 32];
        rand::rng().fill_bytes(&mut secret);

        let secret_hex = hex::encode(secret);
        let address_preview = format!("local1{}", &secret_hex[..16]);

        Self {
            created: true,
            label: "Haupt-Wallet".to_string(),
            address_preview,
            secret_hex,
        }
    }

    pub fn print_status(&self) {
        println!("Wallet Status");
        println!("-------------");
        println!("Angelegt: {}", self.created);
        println!("Name:     {}", self.label);
        println!("Adresse:  {}", self.address_preview);
        println!("Hinweis:  lokale Identität, noch keine echte LBRY-Adresse");
        println!();
    }

    pub fn save(&self, path: &str) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Fehler beim Serialisieren: {}", e))?;
        fs::write(path, json).map_err(|e| format!("Fehler beim Speichern: {}", e))?;
        Ok(())
    }

    pub fn load(path: &str) -> Result<Self, String> {
        if !Path::new(path).exists() {
            return Err("Wallet-Datei existiert noch nicht".to_string());
        }
        let data = fs::read_to_string(path)
            .map_err(|e| format!("Fehler beim Lesen: {}", e))?;
        let wallet = serde_json::from_str(&data)
            .map_err(|e| format!("Fehler beim Parsen: {}", e))?;
        Ok(wallet)
    }
}