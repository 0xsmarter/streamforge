use super::Algorithm;
use crate::backend::{registry::BackendRegistry, Backend};
use async_trait::async_trait;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use twox_hash::XxHash64;

// Simple implementation of Consistent Hashing.
// Uses 100 virtual nodes per backend for distribution.
pub struct ConsistentHash {
    registry: BackendRegistry,
    virtual_nodes: u32,
}

impl ConsistentHash {
    pub fn new(registry: BackendRegistry) -> Self {
        Self {
            registry,
            virtual_nodes: 100,
        }
    }

    fn build_ring(&self, backends: &[Arc<Backend>]) -> BTreeMap<u64, Arc<Backend>> {
        let mut ring = BTreeMap::new();
        for backend in backends {
            for i in 0..self.virtual_nodes {
                let mut hasher = XxHash64::default();
                backend.id.hash(&mut hasher);
                i.hash(&mut hasher);
                ring.insert(hasher.finish(), backend.clone());
            }
        }
        ring
    }
}

#[async_trait]
impl Algorithm for ConsistentHash {
    async fn select(&self, key: Option<&str>) -> Option<Arc<Backend>> {
        let backends = self.registry.get_healthy_backends();
        if backends.is_empty() {
            return None;
        }

        let key = key.unwrap_or("");
        let mut hash = XxHash64::default();
        key.hash(&mut hash);
        let hash_val = hash.finish();

        let ring = self.build_ring(&backends);

        ring.range(hash_val..)
            .next()
            .or_else(|| ring.iter().next())
            .map(|(_, backend): (&u64, &Arc<Backend>)| backend.clone())
    }
}
