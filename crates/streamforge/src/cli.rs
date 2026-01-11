use clap::Parser;
use std::path::PathBuf;

/// Streamforge: High-Performance Load Balancer
#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    // Path to the configuration file (YAML/TOML)
    #[arg(short, long, default_value = "config/streamforge.yaml")]
    pub config: PathBuf,

    // Run the load balancer in TUI (Terminal UI) mode
    #[arg(long)]
    pub tui: bool,

    // Admin API Listen Address
    #[arg(long, default_value = "127.0.0.1:8080")]
    pub admin_addr: String,

    // Admin API Keys (comma separated)
    #[arg(long, default_value = "dev_key")]
    pub api_keys: String,
}

impl Cli {
    pub fn api_keys_list(&self) -> Vec<String> {
        self.api_keys
            .split(',')
            .map(|s| s.trim().to_string())
            .collect()
    }
}
