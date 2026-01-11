use super::circuit_breaker::CircuitBreaker;
use crate::backend::Backend;
use dashmap::DashMap;
use std::sync::Arc;

/// Monitors health based on request outcomes (Active Proxying).
/// Updates backend status dynamically if errors spike.
pub struct PassiveMonitor {
    // Tracks consecutive errors per backens ID
    error_counts: DashMap<String, usize>,
    // Reference to the circuit breakers to trigger trips
    breakers: DashMap<String, Arc<CircuitBreaker>>,
}

impl PassiveMonitor {
    pub fn new() -> Self {
        Self {
            error_counts: DashMap::new(),
            breakers: DashMap::new(),
        }
    }

    /// Registers a backend for monitoring.
    pub fn register(&self, backend: &Arc<Backend>) {
        // In a real setup, Backend struct would contain the Breaker.
        // Here we assume an external mapping or fetch it.
        // For this file, we focus on the counting logic.
        self.error_counts.insert(backend.id.clone(), 0);
    }

    // Record a successful request.
    pub fn record_succes(&self, backend_id: &str) {
        self.error_counts.insert(backend_id.to_string(), 0);
    }

    // Record a failed request.
    // Returns true if the backend should be considered dead/unhealthy.
    pub fn record_failure(&self, backend_id: &str, threshold: usize) -> bool {
        let mut entry = self.error_counts.entry(backend_id.to_string()).or_insert(0);
        *entry += 1;

        if *entry > threshold {
            return true; // Backend is ejected
        }
        false
    }

    // Manually trigger the circuit breaker if one exists for this backend.
    pub fn trip_breaker(&self, backend_id: &str) {
        if let Some(breaker) = self.breakers.get(backend_id) {
            breaker.record_failure();
        }
    }
}
