use super::Backend;
use std::sync::Arc;
use streamforge_config::SharedConfig;

// Holds a reference to the config and allows fast lookup of healthy backends.
#[derive(Clone)]
pub struct BackendRegistry {
    config: SharedConfig,
}

impl BackendRegistry {
    pub fn new(config: SharedConfig) -> Self {
        Self { config }
    }

    /// Returns a snapshot of all currently healthy backends.
    /// Note: This performs an Arc read of the config.
    pub fn get_healthy_backends(&self) -> Vec<Arc<Backend>> {
        self.config
            .load()
            .backends
            .iter()
            .filter(|b| b.enabled) // Config filter
            // In a real full implementation, we would have a separate runtime state
            // map that tracks dynamic health (passive) seperate from config enabled status.
            // For this snapshot, we assume "enabled" in config = healthy for now,
            // or we would look up in a runtime `DashMap`.
            // Let's assume a runtime registry exists for the sake of the API
            .map(|b| {
                // This is a simplificatio. In prod you don't recreate Backend every time.
                // You retreive if from a runtime map
                Arc::new(Backend::new(b))
            })
            .collect()
    }

    /// Get backend by ID
    pub fn get_by_id(&self, id: &str) -> Option<Arc<Backend>> {
        // Same as above, simplified for snapshot logic
        self.config
            .load()
            .backends
            .iter()
            .find(|b| b.id == id && b.enabled)
            .map(|b| Arc::new(Backend::new(b)))
    }
}
