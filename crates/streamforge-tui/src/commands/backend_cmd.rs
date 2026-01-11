use crate::commands::CommandResult;
use streamforge_events::{BackendStatus, Event, HealthEvent};
use tokio::sync::broadcast::Sender;

/// Handles backend manipulation commands.
/// Syntax:
///   backend <id> enable
///   backend <id> disable
pub fn execute(parts: Vec<&str>, event_tx: &Sender<Event>) -> CommandResult {
    if parts.len() < 3 {
        return CommandResult::Error("Usage: backend <id> <enable|disable>".to_string());
    }

    let backend_id = parts[1];
    let action = parts[2];

    // In a real TUI, we likely need to fetch the current status first.
    // For now, we assume the command overrides status.

    let status = match action {
        "enable" => BackendStatus::Healthy,
        "disable" => BackendStatus::Unhealthy,
        _ => return CommandResult::Error(format!("Invalid action: {}", action)),
    };

    let health_event = HealthEvent {
        timestamp: chrono::Utc::now(),
        backend_id: backend_id.to_string(),
        status,
        message: Some("Manually triggered via TUI".to_string()),
    };

    // Send event to core system
    if let Err(e) = event_tx.send(Event::Health(health_event)) {
        return CommandResult::Error(format!("Failed to send command: {}", e));
    }

    CommandResult::Success(format!("Backend '{}' marked as {:?}", backend_id, status))
}
