use crate::Event;
use tokio::sync::broadcast;

// Wrapper around a broadcast sender.
// Allows sending events into the bus.

#[derive(Clone)]
pub struct Publisher {
    sender: broadcast::Sender<Event>,
}

impl Publisher {
    pub(crate) fn new(sender: broadcast::Sender<Event>) -> Self {
        Self { sender }
    }
    // Publishes an event to all active subscribers.
    //
    // This is non-blocking. If there are no subscribers, the event is discared
    // and an error is returned , which is usually safe to ignore in a busy system.
    //
    // For high-perfomance scenarios (100k+ RPS), you might want to sample events before
    // calling this to avoid spamming the TUI
    pub fn publish(&self, event: Event) {
        if let Err(e) = self.sender.send(event) {
            // This error occurs if there are no receivers.
            // We trace log it but don't panic to avoid crashing the load balancer.
            tracing::trace!(
                "
               No active subscribers for event bus: {}
            ",
                e
            );
        }
    }
}

// Helper functions for specific event types to make calling code cleaner.
impl Publisher {
    pub fn publish_metric(&self, rps: f64, p50: u64, p99: u64) {
        use crate::MetricEvent;
        self.publish(Event::Metric(MetricEvent {
            timestamp: chrono::Utc::now(),
            rps,
            latency_p50: p50,
            latency_p99: p99,
            active_connections: 0, // To be filled by core
            error_rate: 0.0,       // To be filled by core
        }));
    }

    pub fn publish_alert(&self, title: &str, description: &str) {
        use crate::{types::AlertSeverity, AlertEvent, Event};
        self.publish(Event::Alert(AlertEvent {
            timestamp: chrono::Utc::now(),
            severity: AlertSeverity::High,
            title: title.to_string(),
            description: description.to_string(),
        }));
    }
}
