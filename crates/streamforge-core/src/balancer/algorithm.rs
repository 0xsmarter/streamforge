use crate::backend::{registry::BackendRegistry, Backend};
use arc_swap::ArcSwap;
use async_trait::async_trait;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use twox_hash::XxHash64;

/// The core abstraction for all load balancing strategies.
/// Allows the Core to treat RoundRobin, LeastConn, and ConsistentHash uniformly.
#[async_trait]
pub trait Algorithm: Send + Sync {
    /// Selects a backend for the next request.
    ///
    /// `key`: An optional string (e.g., IP address, Session ID) for affinity-based routing.
    /// Returns `None` if no backends are available.
    async fn select(&self, key: Option<&str>) -> Option<Arc<Backend>>;
}

/// A high-performance wrapper that allows hot-swapping the underlying algorithm at runtime.
pub struct DynamicAlgorithm {
    inner: ArcSwap<Box<dyn Algorithm + 'static>>,
}

impl DynamicAlgorithm {
    /// Creates a new container with an initial algorithm.
    pub fn new(initial: Box<dyn Algorithm + 'static>) -> Self {
        Self {
            inner: ArcSwap::from_pointee(initial),
        }
    }

    /// Swaps the active strategy atomically.
    pub fn swap(&self, new_algo: Box<dyn Algorithm + 'static>) {
        self.inner.store(Arc::new(new_algo));
    }
}

#[async_trait]
impl Algorithm for DynamicAlgorithm {
    async fn select(&self, key: Option<&str>) -> Option<Arc<Backend>> {
        self.inner.load().select(key).await
    }
}

/// The "Power of Two Choices" (P2C) algorithm.
pub struct PowerOfTwoChoices {
    registry: BackendRegistry,
    counter: std::sync::atomic::AtomicU64,
}

impl PowerOfTwoChoices {
    pub fn new(registry: BackendRegistry) -> Self {
        Self {
            registry,
            counter: std::sync::atomic::AtomicU64::new(0),
        }
    }

    fn pick_random(&self, range: usize) -> usize {
        let c = self
            .counter
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        let thread_id = std::thread::current().id();
        let thread_hash = {
            let mut hasher = XxHash64::default();
            thread_id.hash(&mut hasher);
            hasher.finish()
        };

        let mut hasher = XxHash64::default();
        (c ^ thread_hash).hash(&mut hasher);
        (hasher.finish() as usize) % range
    }

    fn pick_two_distinct(&self, count: usize) -> (usize, usize) {
        let idx1 = self.pick_random(count);

        let idx2 = if count == 2 {
            1 - idx1
        } else {
            let mut idx = self.pick_random(count);
            let mut attempts = 0;
            while idx == idx1 {
                idx = self.pick_random(count);
                attempts += 1;
                if attempts > 100 {
                    idx = (idx1 + 1) % count;
                    break;
                }
            }
            idx
        };

        (idx1, idx2)
    }
}

#[async_trait]
impl Algorithm for PowerOfTwoChoices {
    async fn select(&self, _key: Option<&str>) -> Option<Arc<Backend>> {
        let backends = self.registry.get_healthy_backends();
        let count = backends.len();

        if count == 0 {
            return None;
        }
        if count == 1 {
            return backends.get(0).cloned();
        }

        let (idx1, idx2) = self.pick_two_distinct(count);

        let b1 = backends.get(idx1)?;
        let b2 = backends.get(idx2)?;

        let load1 = b1.active_connections();
        let load2 = b2.active_connections();

        if load1 <= load2 {
            Some(b1.clone())
        } else {
            Some(b2.clone())
        }
    }
}

/// Peak EWMA (Exponentially Weighted Moving Average) algorithm.
/// Currently uses active connections as a proxy metric.
pub struct PeakEwma {
    registry: BackendRegistry,
    counter: std::sync::atomic::AtomicU64,
}

impl PeakEwma {
    pub fn new(registry: BackendRegistry) -> Self {
        Self {
            registry,
            counter: std::sync::atomic::AtomicU64::new(0),
        }
    }

    fn pick_random(&self, range: usize) -> usize {
        let c = self
            .counter
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        let thread_id = std::thread::current().id();
        let thread_hash = {
            let mut hasher = XxHash64::default();
            thread_id.hash(&mut hasher);
            hasher.finish()
        };

        let mut hasher = XxHash64::default();
        (c ^ thread_hash).hash(&mut hasher);
        (hasher.finish() as usize) % range
    }

    fn pick_two_distinct(&self, count: usize) -> (usize, usize) {
        let idx1 = self.pick_random(count);

        let idx2 = if count == 2 {
            1 - idx1
        } else {
            let mut idx = self.pick_random(count);
            let mut attempts = 0;
            while idx == idx1 {
                idx = self.pick_random(count);
                attempts += 1;
                if attempts > 100 {
                    idx = (idx1 + 1) % count;
                    break;
                }
            }
            idx
        };

        (idx1, idx2)
    }
}

#[async_trait]
impl Algorithm for PeakEwma {
    async fn select(&self, _key: Option<&str>) -> Option<Arc<Backend>> {
        let backends = self.registry.get_healthy_backends();
        let count = backends.len();

        if count == 0 {
            return None;
        }
        if count == 1 {
            return backends.get(0).cloned();
        }

        let (idx1, idx2) = self.pick_two_distinct(count);

        let b1 = backends.get(idx1)?;
        let b2 = backends.get(idx2)?;

        let load1 = b1.active_connections();
        let load2 = b2.active_connections();

        if load1 <= load2 {
            Some(b1.clone())
        } else {
            Some(b2.clone())
        }
    }
}
