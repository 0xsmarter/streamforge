use crate::commands::CommandResult;
use streamforge_events::{BackendStatus, Event, HealthEvent};
use tokio::sync::broadcast::Sender;

/// Handles connection draining commands.
/// Syntax:
///   drain <id>
pub fn execute(parts: Vec<&str>, event_tx: &Sender<Event>) -> CommandResult {
    if parts.len() < 2 {
        return CommandResult::Error("Usage: drain <backend_id>".to_string());
    }

    let backend_id = parts[1];

    // Draining is effectively marking as `Unhealthy` but with `Draining` status if we had one,
    // or just marking unhealthy to stop new connections while keeping old ones.
    // We will use Degraded or a custom flag if the enum allows.
    // Using degraded here to signify "Stop new traffic, but don't panic".
    let health_event = HealthEvent {
        timestamp: chrono::Utc::now(),
        backend_id: backend_id.to_string(),
        status: BackendStatus::Degraded, // Used as Drainig proxy
        message: Some("Draining connections via TUI".to_string()),
    };

    let _ = event_tx.send(Event::Health(health_event));

    CommandResult::Success(format!("Draining backend '{}'", backend_id))
}
