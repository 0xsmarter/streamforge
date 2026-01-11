use crate::{publisher::Publisher, subscriber::Subscriber, Event};
use thiserror::Error;
use tokio::sync::broadcast;

// Error that can occur within the event bus
#[derive(Debug, Error)]
pub enum BusError {
    #[error("Channel closed")]
    Closed,
}

// The central event bus.
// Wraps a tokio broadcast channel to support fan-out to multiple
// subscribers (TUI, Admin API, etc.)
#[derive(Clone)]
pub struct EventBus {
    // The sender is held to allow cloning new publishers.
    sender: broadcast::Sender<Event>,
    // Channel capacity determines backpressure behavior.
    // A large enough buffer ensures high-frequency events (metrics) don't block the sender.
    capacity: usize,
}

impl EventBus {
    // Create a new event bus with specific channel capacity.
    pub fn new(capacity: usize) -> Self {
        let (sender, _receiver) = broadcast::channel(capacity);
        Self { sender, capacity }
    }

    // Returns default capacity (e.g, 1024 events)
    // This allows UI to lag slightly without dropping data immediately
    pub fn default() -> Self {
        Self::new(1024)
    }

    // Creates a new Publisher handle.
    // This is thread-safe and can be shared across threads.
    pub fn publisher(&self) -> Publisher {
        Publisher::new(self.sender.clone())
    }

    // Creates a new Subscriber handle.
    // Subscribers only receive events sent *after* their creation.
    pub fn subscriber(&self) -> Subscriber {
        Subscriber::new(self.sender.subscribe())
    }

    // Returns the current capacity of the bus
    pub fn capacity(&self) -> usize {
        self.capacity
    }
}
