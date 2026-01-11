use crate::collectors::{BackendCollector, RequestCollector};
use streamforge_events::{Event, MetricEvent, Publisher};
use tokio::time::{self, Duration};

pub struct MetricsAggregator {
    request_collector: RequestCollector,
    backend_collector: BackendCollector,
    publisher: Publisher,
    interval_secs: u64,
}

impl MetricsAggregator {
    pub fn new(
        request_collector: RequestCollector,
        backend_collector: BackendCollector,
        publisher: Publisher,
        interval_secs: u64,
    ) -> Self {
        Self {
            request_collector,
            backend_collector,
            publisher,
            interval_secs,
        }
    }

    pub fn spawn(self) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            let mut ticker = time::interval(Duration::from_secs(self.interval_secs));
            ticker.tick().await;

            loop {
                ticker.tick().await;

                let count = self.request_collector.request_duration.get_sample_count();

                let sum = self.request_collector.request_duration.get_sample_sum();

                let avg_latency_ms = if count > 0 {
                    (sum / count as f64) * 1_000.0
                } else {
                    0.0
                };

                let rps = count as f64 / self.interval_secs as f64;

                let total_backend_errors: u64 = self
                    .backend_collector
                    .get_snapshot()
                    .into_iter()
                    .map(|(_, errors)| errors as u64)
                    .sum();

                let error_rate = if count > 0 {
                    total_backend_errors as f64 / count as f64
                } else {
                    0.0
                };

                let event = Event::Metric(MetricEvent {
                    timestamp: chrono::Utc::now(),
                    rps,
                    latency_p50: avg_latency_ms as u64,
                    latency_p99: (avg_latency_ms * 2.0) as u64,
                    active_connections: 0,
                    error_rate,
                });

                self.publisher.publish(event);
            }
        })
    }
}
