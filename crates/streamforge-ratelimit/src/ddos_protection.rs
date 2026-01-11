use crate::{connection_limiter::ConnectionLimiter, sliding_window::SlidingWindow, TokenBucket};
use std::net::IpAddr;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LimitError {
    #[error("Rate limit exceed (Sliding Window")]
    SlidingWindowExceeded,
    #[error("Burst rate limit exceeded (Toke Bucket")]
    TokenBucketExceeded,
    #[error("Connection limit exceeded")]
    ConnectionLimitExceeded,
    #[error("IP is blacklisted")]
    Blacklisted,
}

// A unified guard that runs checks against multiple layers of defense.
pub struct DdosGuard {
    // 1. Per-IP Sliding Window (e.g, 100 req/min)
    sliding_window: SlidingWindow,

    // 2. Global Token Bucket (e.g, total throughput shaping)
    global_bucket: TokenBucket,

    // 3. Connection Limiter (Concurrency)
    connection_limiter: std::sync::Arc<ConnectionLimiter>,

    // 4. Whitelist/Blacklist (Using simple sets for performance)
    whitelist: dashmap::DashSet<IpAddr>,
    blacklist: dashmap::DashSet<IpAddr>,
}

impl DdosGuard {
    pub fn new(max_rps_per_ip: u32, max_connections_per_ip: usize) -> Self {
        let sw = SlidingWindow::new(max_rps_per_ip * 60); // Convert RPS to per-minute limit
        let tb = TokenBucket::new(
            10_000, // Capacity
            10_000, // Refill amount
            Duration::from_secs(1),
        );
        let cl = std::sync::Arc::new(ConnectionLimiter::new(max_connections_per_ip));

        // Start the pruner
        cl.clone().spawn_pruner();

        Self {
            sliding_window: sw,
            global_bucket: tb,
            connection_limiter: cl,
            whitelist: dashmap::DashSet::new(),
            blacklist: dashmap::DashSet::new(),
        }
    }

    // Checks if a request should be allowed.
    // This is the hot path function. It must be fast.
    pub fn check_request(&self, ip: IpAddr) -> Result<(), LimitError> {
        // 1. Blacklist check (Fastest)
        if self.blacklist.contains(&ip) {
            return Err(LimitError::Blacklisted);
        }

        // 2. Whitelist bypass
        if self.whitelist.contains(&ip) {
            return Ok(());
        }

        // 3. Concurrency Check (Prevents resource exhaustion)
        if !self.connection_limiter.acquire(ip) {
            return Err(LimitError::ConnectionLimitExceeded);
        }

        // 4 . Rate Check (Prevents flood)
        if !self.sliding_window.check(&ip.to_string()) {
            self.connection_limiter.release(ip); // Rollback if rate limit hit
            return Err(LimitError::SlidingWindowExceeded);
        }

        // 5. Global Shaping (Prevents server overload)
        if !self.global_bucket.check("global", 1) {
            self.connection_limiter.release(ip);
            return Err(LimitError::TokenBucketExceeded);
        }

        Ok(())
    }

    pub fn release_connection(&self, ip: IpAddr) {
        self.connection_limiter.release(ip);
    }

    pub fn blacklist_ip(&self, ip: IpAddr) {
        self.blacklist.insert(ip);
        self.whitelist.remove(&ip);
    }

    pub fn whitelist_ip(&self, ip: IpAddr) {
        self.whitelist.insert(ip);
        self.blacklist.remove(&ip);
    }
}
