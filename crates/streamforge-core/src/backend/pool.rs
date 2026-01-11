use super::Backend;
use dashmap::DashMap;
use std::sync::Arc;

/// Manages the lifecycle and runtime stats of backends
/// This is where the `Backend` objects actually live so we don't recreate them
/// on every request.

pub struct BackendPool {
    backends: DashMap<String, Arc<Backend>>,
}

impl BackendPool {
    pub fn new() -> Self {
        Self {
            backends: DashMap::new(),
        }
    }

    pub fn sync_with_config(&self, config: &streamforge_config::Config) {
        // Add or Update
        for cfg in &config.backends {
            if !self.backends.contains_key(&cfg.id) {
                let backend = Arc::new(Backend::new(cfg));
                self.backends.insert(cfg.id.clone(), backend);
            }
        }

        // Remove deleted backends
        self.backends
            .retain(|id, _| config.backends.iter().any(|b| &b.id == id));
    }

    pub fn get(&self, id: &str) -> Option<Arc<Backend>> {
        self.backends.get(id).map(|r| r.clone())
    }

    pub fn get_all_healthy(&self) -> Vec<Arc<Backend>> {
        self.backends
            .iter()
            .filter(|entry| entry.value().is_healthy())
            .map(|entry| entry.value().clone())
            .collect()
    }
}
