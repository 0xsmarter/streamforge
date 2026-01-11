use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

// State machine for the circuit breaker
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CircuitState {
    Closed = 0,   // Normial operation
    Open = 1,     // Circuit tripped, requests blocked
    HalfOpen = 2, // Trial mode, allow 1 request to test recovery
}

impl From<u8> for CircuitState {
    fn from(v: u8) -> Self {
        match v {
            1 => CircuitState::Open,
            2 => CircuitState::HalfOpen,
            _ => CircuitState::Closed,
        }
    }
}

#[derive(Clone)]
pub struct BreakerThresholds {
    pub failure_threshold: usize,
    pub success_threshold: usize,
    pub timeout: Duration,
}

/// A thread-safe Circuit Breaker Implementation.
pub struct CircuitBreaker {
    state: AtomicU8,
    failure_count: AtomicUsize,
    success_count: AtomicUsize, // Used in HalfOpen
    last_state_change: parking_lot::RwLock<Instant>,

    thresholds: BreakerThresholds,
}

impl CircuitBreaker {
    pub fn new(thresholds: BreakerThresholds) -> Self {
        Self {
            state: AtomicU8::new(CircuitState::Closed as u8),
            failure_count: AtomicUsize::new(0),
            success_count: AtomicUsize::new(0),
            last_state_change: parking_lot::RwLock::new(Instant::now()),
            thresholds,
        }
    }

    /// Called before attempting a request.
    /// Returns true if te request should be allowed.
    pub fn allow_request(&self) -> bool {
        let state = self.current_state();

        match state {
            CircuitState::Open => {
                // Check if cooldown has expired to enter HalfOpen
                let last = *self.last_state_change.read();

                if last.elapsed() >= self.thresholds.timeout {
                    self.transition_to(CircuitState::HalfOpen);
                    true // Allow one trial request
                } else {
                    false
                }
            }
            CircuitState::Closed | CircuitState::HalfOpen => true,
        }
    }

    /// Called when a request succeeds.
    pub fn record_success(&self) {
        match self.current_state() {
            CircuitState::HalfOpen => {
                let count = self.success_count.fetch_add(1, Ordering::Relaxed) + 1;
                if count >= self.thresholds.success_threshold {
                    self.transition_to(CircuitState::Closed);
                }
            }
            CircuitState::Open => {
                // Should generally not happen as Open blocks requests, bu fallback.
            }
            CircuitState::Closed => {
                self.failure_count.store(0, Ordering::Relaxed);
            }
        }
    }

    /// Called when a request fails.
    pub fn record_failure(&self) {
        let count = self.failure_count.fetch_add(1, Ordering::Relaxed) + 1;

        match self.current_state() {
            CircuitState::HalfOpen => {
                // Immediate trip back to Open on failure in HalfOpen
                self.transition_to(CircuitState::Open);
            }
            CircuitState::Closed => {
                if count >= self.thresholds.failure_threshold {
                    self.transition_to(CircuitState::Open);
                }
            }
            CircuitState::Open => {}
        }
    }

    pub fn current_state(&self) -> CircuitState {
        self.state.load(Ordering::Relaxed).into()
    }

    fn transition_to(&self, state: CircuitState) {
        self.state.store(state as u8, Ordering::Relaxed);
        *self.last_state_change.write() = Instant::now();

        // Reset counters on major transitions
        match state {
            CircuitState::Closed => {
                self.failure_count.store(0, Ordering::Relaxed);
                self.success_count.store(0, Ordering::Relaxed);
            }
            CircuitState::Open => {
                self.success_count.store(0, Ordering::Relaxed);
            }
            CircuitState::HalfOpen => {
                // Success count starts from 0 in HalfOpen
            }
        }
    }
}
