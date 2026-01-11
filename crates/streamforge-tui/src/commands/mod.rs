pub mod backend_cmd;
pub mod config_cmd;
pub mod drain_cmd;
pub mod export_cmd;

use streamforge_events::Event;
use tokio::sync::broadcast::Sender;

/// Outcome of a command execution.
#[derive(Debug, Clone)]
pub enum CommandResult {
    Success(String),
    Error(String),
    Pending(String),
}

/// Main executor that dispatches commands to the appropriate handlers.
/// Maintains context (Event Bus) to communicate with the core system.
pub struct CommandExecutor {
    event_tx: Sender<Event>,
    // Add references to Admin API client if remote commands are needed,
    // or Config file path for reloads.
    config_path: std::path::PathBuf,
}

impl CommandExecutor {
    pub fn new(event_tx: Sender<Event>, config_path: std::path::PathBuf) -> Self {
        Self {
            event_tx,
            config_path,
        }
    }

    /// Parses a command string and executes it.
    /// Format: `<command> <subcommand> <args>`
    pub fn execute(&self, input: &str) -> CommandResult {
        let parts: Vec<&str> = input.trim().split_whitespace().collect();

        if parts.is_empty() {
            return CommandResult::Error("Empty command".to_string());
        }

        // Remove leading ':' if present (common in TUI command modes)
        let cmd = parts[0].trim_start_matches(':');

        match cmd {
            "backend" | "b" => backend_cmd::execute(parts, &self.event_tx),
            "config" | "c" => config_cmd::execute(parts, &self.config_path, &self.event_tx),
            "drain" | "d" => drain_cmd::execute(parts, &self.event_tx),
            "export" | "e" => export_cmd::execute(parts), // Synchronous export for simplicity
            "quit" | "q" => CommandResult::Success("Exiting".to_string()),
            _ => CommandResult::Error(format!("Unknown command: {}", cmd)),
        }
    }
}
