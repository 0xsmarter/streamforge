pub mod aggregator;
pub mod collectors;
pub mod dashboard;
pub mod prometheus;
pub mod request_tracing;
pub mod tracing_setup;

pub use aggregator::MetricsAggregator;
pub use collectors::system_metrics::SystemCollector;
pub use dashboard::MetricsDashboard;
pub use prometheus::PrometheusExporter;
pub use request_tracing::{RequestId, RequestTraceLayer};
pub use tracing_setup::init_tracing;

use ::prometheus::Registry;
use collectors::{BackendCollector, RequestCollector};
use streamforge_events::Publisher;

/// Centralized Metrics Hub

pub struct MetricsHub {
    pub registry: Registry,
    pub request: RequestCollector,
    pub backend: BackendCollector,
    pub system: SystemCollector,
}

impl MetricsHub {
    pub fn new(publisher: Publisher) -> Self {
        // Create a new prometheus Registry
        let registry = Registry::new();

        let request = RequestCollector::new(&registry);
        let backend = BackendCollector::new(&registry);
        let system = SystemCollector::new(&registry);

        // Start the aggregator background task
        let agg = MetricsAggregator::new(request.clone(), backend.clone(), publisher, 5);
        agg.spawn();

        Self {
            registry,
            request,
            backend,
            system,
        }
    }

    // Helper to create the Prometheus exporter from this hub.
    pub fn exporter(&self) -> PrometheusExporter {
        PrometheusExporter::new(self.registry.clone())
    }
}
