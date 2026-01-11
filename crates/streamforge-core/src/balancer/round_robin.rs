use super::Algorithm;
use crate::backend::{registry::BackendRegistry, Backend};
use async_trait::async_trait;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub struct RoundRobin {
    registry: BackendRegistry,
    counter: AtomicUsize,
}

impl RoundRobin {
    pub fn new(registry: BackendRegistry) -> Self {
        Self {
            registry,
            counter: AtomicUsize::new(0),
        }
    }
}

#[async_trait]
impl Algorithm for RoundRobin {
    async fn select(&self, _key: Option<&str>) -> Option<Arc<Backend>> {
        let backends = self.registry.get_healthy_backends();
        if backends.is_empty() {
            return None;
        }

        let idx = self.counter.fetch_add(1, Ordering::Relaxed) % backends.len();
        backends.get(idx).cloned()
    }
}
