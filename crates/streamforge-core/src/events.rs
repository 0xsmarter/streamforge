use streamforge_events::{BackendStatus, Event, HealthEvent, Publisher};

/// Wrapper to simplify event publishing from the core module
#[derive(Clone)]
pub struct CoreEventPublisher {
    publisher: Publisher,
}

impl CoreEventPublisher {
    pub fn new(publisher: Publisher) -> Self {
        Self { publisher }
    }

    pub fn backend_health_changed(&self, backend_id: &str, status: BackendStatus) {
        let event = HealthEvent {
            timestamp: chrono::Utc::now(),
            backend_id: backend_id.to_string(),
            status,
            message: None,
        };
        self.publisher.publish(Event::Health(event));
    }
}
