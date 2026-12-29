use crate::config::NodeConfig;
use crate::network::Network;
use crate::storage::Storage;
use crate::wallet::Wallet;
use log::{info, warn};

pub struct Node {
    pub config: NodeConfig,
    pub wallet: Wallet,
    pub network: Network,
    pub storage: Storage,
}

impl Node {
    pub fn start(listen_port: u16, connect_to: Option<String>, get_hash: Option<String>) {
        let config_path = "node_config.json";
        let wallet_path = "wallet.json";

        let config = match NodeConfig::load(config_path) {
            Ok(cfg) => {
                info!("Config geladen von {}", config_path);
                cfg
            }
            Err(_) => {
                warn!("Keine Config gefunden – verwende Standard-Einstellungen");
                let default_config = NodeConfig::default();
                let _ = default_config.save(config_path);
                default_config
            }
        };

        let wallet = match Wallet::load(wallet_path) {
            Ok(w) => {
                info!("Wallet geladen von {}", wallet_path);
                w
            }
            Err(_) => {
                warn!("Keine Wallet gefunden – erzeuge lokale Identität");
                let w = Wallet::new();
                let _ = w.save(wallet_path);
                w
            }
        };

        let storage = Storage::new();

        let mut network = Network::new(listen_port, config.storage_limit_gb);
        network.start();
        crate::reflector_run::start();
        crate::subs_run::start(listen_port);
        crate::viewer::start();
        crate::chansize::start();
        crate::served::start();
        crate::viewcount::start();
        crate::spv_run::start();
        crate::newver::start();
        crate::notes::start();

        // Auch ohne festen Peer bestellen, wenn ein Hash gegeben ist: die Peers kommen dann aus der DHT.
        if connect_to.is_some() || get_hash.is_some() {
            let peer = connect_to.unwrap_or_default();
            network.connect_to(&peer, &wallet.address_preview, get_hash);
        }

        let node = Self {
            config,
            wallet,
            network,
            storage,
        };
        node.print_status();
        info!("Node bereit.");
        node.run();
    }

    pub fn print_status(&self) {
        self.config.print_status();
        self.wallet.print_status();
        self.network.print_status();
        println!("Storage Status");
        println!("--------------");
        println!("Ordner: {}", self.storage.folder);
        println!();
    }

    pub fn run(&self) {
        self.network.run_loop();
    }
}