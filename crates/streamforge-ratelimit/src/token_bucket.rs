use dashmap::DashMap;
use parking_lot::Mutex;
use std::time::Duration;
use tokio::time::Instant;

/// A simple state container for a specific key's token bucket.
struct BucketState {
    tokens: u64,
    last_update: Instant,
}

/// Implements the Token Bucket algorithm.
/// Ideal for traffic shaping (bursty traffic is allowed, long-term rate is enforced)
pub struct TokenBucket {
    // Key: Identifier (e.g. IP address)
    storage: DashMap<String, Mutex<BucketState>>,
    capacity: u64,
    refill_amount: u64,
    refill_interval: Duration,
}

impl TokenBucket {
    pub fn new(capacity: u64, refill_amount: u64, refill_interval: Duration) -> Self {
        Self {
            storage: DashMap::new(),
            capacity,
            refill_amount,
            refill_interval,
        }
    }

    /// Tries to consume `tokens_required`. Returns true if successful.
    pub fn check(&self, key: &str, tokens_required: u64) -> bool {
        if tokens_required > self.capacity {
            return false;
        }

        let entry = self.storage.entry(key.to_string()).or_insert_with(|| {
            Mutex::new(BucketState {
                tokens: self.capacity,
                last_update: Instant::now(),
            })
        });

        let mut state = entry.lock();

        let now = Instant::now();
        let elapsed = now.saturating_duration_since(state.last_update);

        // Refill logic
        if elapsed >= self.refill_interval {
            let intervals = (elapsed.as_secs_f64() / self.refill_interval.as_secs_f64()) as u64;

            state.tokens = (state.tokens + intervals * self.refill_amount).min(self.capacity);
            state.last_update = now;
        }

        if state.tokens >= tokens_required {
            state.tokens -= tokens_required;
            true
        } else {
            false
        }
    }
}
