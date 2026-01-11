pub mod connection;
pub mod pool;
pub mod registry;

use atomic::Atomic;
use std::sync::atomic::Ordering;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use streamforge_config::Backend as ConfigBackend;

/// Returns current time as milliseconds since UNIX epoch
fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_millis() as u64
}

/// Represents a live backend with runtime statistics.
#[derive(Debug)]
pub struct Backend {
    pub id: String,
    pub address: String,
    pub weight: u32,

    // Runtime state
    pub active_connections: Atomic<usize>,

    /// Last successful health check (milliseconds since UNIX epoch)
    pub last_healthy_check_ms: Atomic<u64>,

    pub healthy: Atomic<bool>,
}

impl Backend {
    pub fn new(config: &ConfigBackend) -> Self {
        Self {
            id: config.id.clone(),
            address: config.address.clone(),
            weight: config.weight,
            active_connections: Atomic::new(0),
            last_healthy_check_ms: Atomic::new(now_millis()),
            healthy: Atomic::new(config.enabled),
        }
    }

    /// Returns whether the backend is currently healthy
    pub fn is_healthy(&self) -> bool {
        self.healthy.load(Ordering::Relaxed)
    }

    /// Returns number of active connections
    pub fn active_connections(&self) -> usize {
        self.active_connections.load(Ordering::Relaxed)
    }

    /// Updates the last successful health check timestamp
    pub fn mark_healthy(&self) {
        self.last_healthy_check_ms
            .store(now_millis(), Ordering::Relaxed);
        self.healthy.store(true, Ordering::Relaxed);
    }

    /// Returns how long ago the backend was last healthy
    pub fn time_since_last_healthy(&self) -> Duration {
        let last = self.last_healthy_check_ms.load(Ordering::Relaxed);
        let now = now_millis();
        Duration::from_millis(now.saturating_sub(last))
    }
}
