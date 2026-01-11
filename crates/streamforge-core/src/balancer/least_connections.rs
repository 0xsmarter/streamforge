use super::Algorithm;
use crate::backend::{registry::BackendRegistry, Backend};
use async_trait::async_trait;
use std::sync::Arc;

pub struct LeastConnections {
    registry: BackendRegistry,
}

impl LeastConnections {
    pub fn new(registry: BackendRegistry) -> Self {
        Self { registry }
    }
}

#[async_trait]
impl Algorithm for LeastConnections {
    async fn select(&self, _key: Option<&str>) -> Option<Arc<Backend>> {
        self.registry
            .get_healthy_backends()
            .into_iter()
            .min_by_key(|b| b.active_connections())
    }
}
