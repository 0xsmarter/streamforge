use super::Algorithm;
use crate::backend::{registry::BackendRegistry, Backend};
use async_trait::async_trait;
use dashmap::DashMap;
use std::sync::Arc;

// Wraps another algorithm to provide sticky sessions.
// Looks up a backend by session ID, falling back to the wrapped algorithm.
pub struct StickySession {
    _registry: BackendRegistry,
    inner: Box<dyn Algorithm + Send + Sync>,
    sessions: DashMap<String, Arc<Backend>>,
}

impl StickySession {
    pub fn new(registry: BackendRegistry, inner: Box<dyn Algorithm + Send + Sync>) -> Self {
        Self {
            _registry: registry,
            inner,
            sessions: DashMap::new(),
        }
    }
}

#[async_trait]
impl Algorithm for StickySession {
    async fn select(&self, key: Option<&str>) -> Option<Arc<Backend>> {
        if let Some(k) = key {
            if let Some(backend_ref) = self.sessions.get(k) {
                let backend: &Arc<Backend> = backend_ref.value();
                // Verify backend is still healthy
                if backend.is_healthy() {
                    return Some(backend.clone());
                } else {
                    drop(backend_ref); // Drop the reference before removing
                    self.sessions.remove(k);
                }
            }
        }

        if let Some(backend) = self.inner.select(key).await {
            if let Some(k) = key {
                self.sessions.insert(k.to_string(), backend.clone());
            }
            Some(backend)
        } else {
            None
        }
    }
}
