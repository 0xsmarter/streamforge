use crate::commands::CommandResult;
use std::path::Path;
use streamforge_events::{Event, SystemEvent};
use tokio::sync::broadcast::Sender;

/// Handles configuration commands.
/// Syntax:
///   config reload
pub fn execute(parts: Vec<&str>, config_path: &Path, event_tx: &Sender<Event>) -> CommandResult {
    if parts.len() < 2 {
        return CommandResult::Error("Usage: config <reload>".to_string());
    }

    match parts[1] {
        "reload" => {
            // Trigger validation check (optional) in TUI before sending
            if !config_path.exists() {
                return CommandResult::Error("Config file not found".to_string());
            }

            let sys_event = SystemEvent {
                timestamp: chrono::Utc::now(),
                level: streamforge_events::SystemLevel::Info,
                message: "Config reload requested via TUI".to_string(),
            };

            // We assume the core handles the actual loading logic upon receiving this or a specific ConfigReload event.
            // If strictly following the Events crate defined earlier, we use SystemEvent.
            let _ = event_tx.send(Event::System(sys_event));

            CommandResult::Success("Reloading configuration...".to_string())
        }
        _ => CommandResult::Error("Unknown config command".to_string()),
    }
}
