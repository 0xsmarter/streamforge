use prometheus::{Encoder, TextEncoder};

// Epxorts metrics in Prometheus text format.
pub struct PrometheusExporter {
    registry: prometheus::Registry,
}

impl PrometheusExporter {
    pub fn new(registry: prometheus::Registry) -> Self {
        Self { registry }
    }

    // Returns the encoded metrics string the HTTP response.
    pub fn export(&self) -> String {
        let encoder = TextEncoder::new();
        let metric_families = self.registry.gather();

        let mut buffer = Vec::new();
        if let Err(e) = encoder.encode(&metric_families, &mut buffer) {
            tracing::error!("Failed to encode metrics: {}", e);
            return String::new();
        }

        String::from_utf8(buffer).unwrap_or_else(|_| "Encoding error".to_string())
    }
}
