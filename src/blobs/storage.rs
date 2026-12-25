use log::{info, warn};
use std::fs;
use std::path::Path;

pub struct Storage {
    pub folder: String,
}

impl Storage {
    pub fn new() -> Self {
        let folder = crate::shelf::DIR.to_string();
        if !Path::new(&folder).exists() {
            if let Err(e) = fs::create_dir(&folder) {
                warn!("Konnte Blob-Ordner nicht anlegen: {}", e);
            } else {
                info!("Blob-Ordner angelegt: {}", folder);
            }
        }
        Self { folder }
    }
}
