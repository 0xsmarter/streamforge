use prometheus::{Histogram, IntCounter, Registry};

// Tracks global HTTP request statistics
#[derive(Clone)]
pub struct RequestCollector {
    pub requests_total: IntCounter,
    pub request_duration: Histogram,
}

impl RequestCollector {
    pub fn new(registry: &Registry) -> Self {
        let opts = prometheus::Opts::new("streamforge_requests_total", "Total number of requests");
        let requests_total = IntCounter::with_opts(opts).unwrap();
        registry.register(Box::new(requests_total.clone())).unwrap();

        let histogram_opts = prometheus::HistogramOpts::new(
            "streamforge_request_duration_seconds",
            "Request duration in seconds",
        )
        .buckets(vec![
            0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
        ]);
        let request_duration = Histogram::with_opts(histogram_opts).unwrap();
        registry
            .register(Box::new(request_duration.clone()))
            .unwrap();

        Self {
            requests_total,
            request_duration,
        }
    }

    pub fn inc(&self) {
        self.requests_total.inc();
    }

    pub fn observe(&self, duration: std::time::Duration) {
        let secs = duration.as_secs_f64();
        self.request_duration.observe(secs);
    }
}
