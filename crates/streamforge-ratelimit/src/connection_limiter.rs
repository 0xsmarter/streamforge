use dashmap::DashMap;
use std::net::IpAddr;
use std::sync::{
    atomic::{AtomicU64, AtomicUsize, Ordering},
    Arc,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::time::interval;

/// Returns current time in milliseconds since UNIX epoch
fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_millis() as u64
}

/// Store the active connection count for an IP.
struct ConnectionStats {
    active_connections: AtomicUsize,
    last_access_ms: AtomicU64,
}

/// Limits the number of *concurrent* connections per IP.
/// Helps prevent Slowloris-style attacks.
pub struct ConnectionLimiter {
    storage: DashMap<IpAddr, ConnectionStats>,
    max_connections: usize,
    prune_interval: Duration,
    idle_threshold: Duration,
}

impl ConnectionLimiter {
    pub fn new(max_connections: usize) -> Self {
        Self {
            storage: DashMap::new(),
            max_connections,
            prune_interval: Duration::from_secs(60),
            idle_threshold: Duration::from_secs(300), // 5 minutes
        }
    }

    /// Tries to acquire a connection slot.
    /// Returns `true` if allowed, `false` if limit reached.
    pub fn acquire(&self, ip: IpAddr) -> bool {
        let stats = self.storage.entry(ip).or_insert_with(|| ConnectionStats {
            active_connections: AtomicUsize::new(0),
            last_access_ms: AtomicU64::new(now_millis()),
        });

        let current = stats.active_connections.fetch_add(1, Ordering::Relaxed);

        if current >= self.max_connections {
            // Roll back
            stats.active_connections.fetch_sub(1, Ordering::Relaxed);
            false
        } else {
            stats.last_access_ms.store(now_millis(), Ordering::Relaxed);
            true
        }
    }

    /// Releases a connection slot.
    pub fn release(&self, ip: IpAddr) {
        if let Some(stats) = self.storage.get(&ip) {
            stats.active_connections.fetch_sub(1, Ordering::Relaxed);
            stats.last_access_ms.store(now_millis(), Ordering::Relaxed);
        }
    }

    /// Returns the current active connection count for an IP.
    pub fn count(&self, ip: IpAddr) -> usize {
        self.storage
            .get(&ip)
            .map(|s| s.active_connections.load(Ordering::Relaxed))
            .unwrap_or(0)
    }

    /// Spawns a background task to prune idle IPs.
    pub fn spawn_pruner(self: Arc<Self>) {
        tokio::spawn(async move {
            let mut tick = interval(self.prune_interval);
            loop {
                tick.tick().await;
                self.prune();
            }
        });
    }

    fn prune(&self) {
        let now = now_millis();
        let idle_limit_ms = self.idle_threshold.as_millis() as u64;

        self.storage.retain(|_, stats| {
            let idle_time = now.saturating_sub(stats.last_access_ms.load(Ordering::Relaxed));

            let is_idle = idle_time > idle_limit_ms;
            let is_zero = stats.active_connections.load(Ordering::Relaxed) == 0;

            // Remove only if completely idle and unused
            !(is_zero && is_idle)
        });
    }
}
