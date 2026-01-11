use super::Algorithm;
use crate::backend::{registry::BackendRegistry, Backend};
use async_trait::async_trait;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use twox_hash::XxHash64;

pub struct IpHash {
    registry: BackendRegistry,
}

impl IpHash {
    pub fn new(registry: BackendRegistry) -> Self {
        Self { registry }
    }
}

#[async_trait]
impl Algorithm for IpHash {
    async fn select(&self, key: Option<&str>) -> Option<Arc<Backend>> {
        let backends = self.registry.get_healthy_backends();
        if backends.is_empty() {
            return None;
        }

        let key = key.unwrap_or("0.0.0.0");
        let mut hasher = XxHash64::default();
        key.hash(&mut hasher);
        let idx = hasher.finish() as usize % backends.len();

        backends.get(idx).cloned()
    }
}
