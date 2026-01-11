use crate::{BusError, Event};
use tokio::sync::broadcast;

/// Wrapper around a broadcast receiver.
/// Provides an ergonomic interface for consuming events.
pub struct Subscriber {
    receiver: broadcast::Receiver<Event>,
}

impl Subscriber {
    pub(crate) fn new(receiver: broadcast::Receiver<Event>) -> Self {
        Self { receiver }
    }

    /// Asynchronously waits for the next event.
    ///
    /// ## Lagging behavior
    /// If the subscriber falls behind, older events are skipped.
    /// We log the skipped count and continue waiting for the next event.
    pub async fn recv(&mut self) -> Result<Event, BusError> {
        loop {
            match self.receiver.recv().await {
                Ok(event) => return Ok(event),

                Err(broadcast::error::RecvError::Lagged(skipped)) => {
                    tracing::warn!("Subscriber lagged behind by {} events", skipped);
                    // Continue waiting for the next available event
                    continue;
                }

                Err(broadcast::error::RecvError::Closed) => {
                    return Err(BusError::Closed);
                }
            }
        }
    }

    /// Consumes the subscriber and returns the underlying broadcast receiver.
    /// This is useful when integration with other components (like TUI App)
    /// requires various direct receiver access.
    pub fn into_inner(self) -> broadcast::Receiver<Event> {
        self.receiver
    }
}
