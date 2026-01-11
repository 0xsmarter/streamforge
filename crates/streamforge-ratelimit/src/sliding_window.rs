use dashmap::DashMap;
use parking_lot::Mutex;
use tokio::time::Instant;

const SLIDING_WINDOW_GRANULARITY: u64 = 60; // 60 buckets
const BUCKET_DURATION_MS: u64 = 1000; // 1 second per bucket

// A circular buffer implementation of the Sliding Window Log.
// Highly optimized for memory by using a fixed-size array of counters instead of a vector of timestamps.
struct SlidingWindowState {
    // Array of counters for time slots
    window: [u32; SLIDING_WINDOW_GRANULARITY as usize],
    current_index: usize,
    last_rotation: Instant,
}

impl SlidingWindowState {
    fn new() -> Self {
        Self {
            window: [0; SLIDING_WINDOW_GRANULARITY as usize],
            current_index: 0,
            last_rotation: Instant::now(),
        }
    }

    fn rotate(&mut self) {
        let now = Instant::now();
        let elapsed = now.saturating_duration_since(self.last_rotation);

        // Calculate how many buckets we need to move forward
        let steps = elapsed.as_millis() as usize / BUCKET_DURATION_MS as usize;

        if steps > 0 {
            for _ in 0..steps.min(SLIDING_WINDOW_GRANULARITY as usize) {
                self.window[self.current_index] = 0; // Reset old bucket
                self.current_index = (self.current_index + 1) % SLIDING_WINDOW_GRANULARITY as usize;
            }
            self.last_rotation = now;
        }
    }

    fn add(&mut self) -> u32 {
        self.rotate();
        self.window[self.current_index] += 1;
        self.count()
    }

    fn count(&self) -> u32 {
        self.window.iter().sum()
    }
}

/// Enforces strict limits over a fixed time window (e.g, 100 req/min).
pub struct SlidingWindow {
    storage: DashMap<String, Mutex<SlidingWindowState>>,
    max_requests: u32,
}

impl SlidingWindow {
    pub fn new(max_requests: u32) -> Self {
        Self {
            storage: DashMap::new(),
            max_requests,
        }
    }

    pub fn check(&self, key: &str) -> bool {
        let binding = self
            .storage
            .entry(key.to_string())
            .or_insert_with(|| Mutex::new(SlidingWindowState::new()));
        let mut state = binding.lock();

        let count = state.add();
        count <= self.max_requests
    }
}
