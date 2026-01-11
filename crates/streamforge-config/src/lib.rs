pub mod defaults;
pub mod hot_reload;
pub mod loader;
pub mod types;
pub mod validator;

pub use loader::load_config;
pub use types::{
    Algorithm, Backend, Config, HealthCheck, LoadBalancer, RateLimit, ServerConfig, TlsConfig,
};
pub use validator::validate_config;

use hot_reload::ConfigWatcher;
use std::sync::Arc;

// A thread-safe handle to the configuration
// Use `ArcSwap` for lock-free reads during hot-reloads.
pub type SharedConfig = Arc<arc_swap::ArcSwap<Config>>;

// Initialize the configuration
// If `watch` is true, spawns a background async task to reload the config on file changes.
pub async fn init_config(path: &str, watch: bool) -> Result<SharedConfig, Error> {
    let config = load_config(path).await?;
    validate_config(&config)?;

    let shared = Arc::new(arc_swap::ArcSwap::from(Arc::new(config)));

    if watch {
        let watcher = ConfigWatcher::new(path.to_string(), shared.clone());

        // Spawn a Tokio task
        tokio::spawn(async move {
            if let Err(e) = watcher.run().await {
                tracing::error!("Config watcher failed: {}", e);
            }
        });
    }

    Ok(shared)
}

// Error types for configuration loading and validation.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization/Deserialization error: {0}")]
    Serde(#[from] serde_yaml::Error),

    #[error("Validation error: {0}")]
    Validation(String),
}
