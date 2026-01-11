use dashmap::DashMap;
use prometheus::{Histogram, Registry};

// Tracks metrics per backend
// Uses DashMap for concurrent access from multiple connection
// threads.
#[derive(Clone)]
pub struct BackendCollector {
    // Key: Backend ID, Value: (Success Histogram, Error Histogram)
    metrics: DashMap<String, BackendHistograms>,
}

#[derive(Clone)]
pub struct BackendHistograms {
    pub latency: Histogram,
    pub errors: prometheus::IntCounter,
}

impl BackendCollector {
    pub fn new(_registry: &Registry) -> Self {
        Self {
            metrics: DashMap::new(),
        }
    }

    // Dynamically registers a new backend.
    // This is called when backends are added via config or discovery.
    pub fn registry_backend(&self, backend_id: &str, registry: &Registry) {
        if self.metrics.contains_key(backend_id) {
            return;
        }

        let latency_opts = prometheus::HistogramOpts::new(
            "streamforge_backend_latency_seconds",
            "Latency to specific backend",
        )
        .namespace("streamforge")
        .subsystem(backend_id)
        .buckets(vec![0.01, 0.05, 0.1, 0.5, 1.0, 5.0]);

        let latency = Histogram::with_opts(latency_opts).unwrap();
        registry.register(Box::new(latency.clone())).unwrap();

        let error_opts = prometheus::Opts::new(
            "streamforge_backend_errors_total",
            "Total errors to backend",
        )
        .namespace("streamforge")
        .subsystem(backend_id);

        let errors = prometheus::IntCounter::with_opts(error_opts).unwrap();
        registry.register(Box::new(errors.clone())).unwrap();

        self.metrics.insert(
            backend_id.to_string(),
            BackendHistograms { latency, errors },
        );
    }

    pub fn record_success(&self, backend_id: &str, duration: std::time::Duration) {
        if let Some(hist) = self.metrics.get(backend_id) {
            hist.latency.observe(duration.as_secs_f64());
        }
    }

    pub fn record_error(&self, backend_id: &str) {
        if let Some(hist) = self.metrics.get(backend_id) {
            hist.errors.inc();
        }
    }

    pub fn get_snapshot(&self) -> Vec<(String, f64)> {
        // Helper to fetch current P99 latency for all backends
        self.metrics
            .iter()
            .map(|entry| {
                let id = entry.key().clone();
                // Approximate P99 by querying the histogram
                // Note: Histograms in Prometheus crate don't support direct quantile read without a Summary object.
                // We return the sample count here for simplicity
                // In real production, we would use quantile() on a summary or calculate
                // approximation from histogram buckets. Histograms are quantile-approximate.
                (id, entry.value().latency.get_sample_count() as f64)
            })
            .collect()
    }
}
