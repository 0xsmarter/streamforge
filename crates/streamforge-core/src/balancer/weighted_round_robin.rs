use super::algorithm::Algorithm;
use crate::backend::Backend;
use async_trait::async_trait;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Weighted Round Robin Algorithm.
/// Each backend has a weight, and we cycle through them proportionally.
pub struct WeightedRoundRobin {
    current: AtomicUsize,
    backends: Arc<parking_lot::RwLock<Vec<Arc<Backend>>>>,
}

impl WeightedRoundRobin {
    pub fn new() -> Self {
        Self {
            current: AtomicUsize::new(0),
            backends: Arc::new(parking_lot::RwLock::new(Vec::new())),
        }
    }

    pub fn update_backends(&self, backends: Vec<Arc<Backend>>) {
        let mut list = self.backends.write();
        *list = backends;
    }
}

impl Default for WeightedRoundRobin {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Algorithm for WeightedRoundRobin {
    async fn select(&self, _key: Option<&str>) -> Option<Arc<Backend>> {
        let backends = self.backends.read();

        if backends.is_empty() {
            return None;
        }

        // Calculate total weight - convert u32 to usize
        let total_weight: usize = backends.iter().map(|b| b.weight as usize).sum();
        if total_weight == 0 {
            return None;
        }

        let mut best: Option<Arc<Backend>> = None;
        let mut max_ratio = -1.0;
        let current = self.current.fetch_add(1, Ordering::SeqCst);

        for backend in backends.iter() {
            if backend.weight == 0 {
                continue;
            }

            // Calculate effective weight ratio
            let ratio = (backend.weight as f64) / (total_weight as f64);
            let effective = ratio * (current as f64);

            if effective > max_ratio {
                max_ratio = effective;
                best = Some(backend.clone());
            }
        }

        best
    }
}
