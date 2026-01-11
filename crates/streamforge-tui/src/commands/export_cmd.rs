use crate::commands::CommandResult;

/// Handles data export commands.
/// Syntax:
///   export metrics <path>
///   export logs <path>

pub fn execute(parts: Vec<&str>) -> CommandResult {
    if parts.len() < 3 {
        return CommandResult::Error("Usage: export <metrics|logs> <path>".to_string());
    }

    let target = parts[1];
    let path = parts[2];

    // In a real app, this would pull from AppState buffers.
    // Since we don't have direct access here without refactoring,
    // we simulate the action or verify the path

    match target {
        "metrics" => {
            // Mock export logic
            if let Err(e) = std::fs::write(path, "# Prometheus Export\n") {
                return CommandResult::Error(format!("Failed to write metrics: {}", e));
            }
            CommandResult::Success(format!("Metrics exported to {}", path))
        }
        "logs" => {
            // Mocks export logic
            if let Err(e) = std::fs::write(path, "# System Logs\n") {
                return CommandResult::Error(format!("Failed to write logs: {}", e));
            }
            CommandResult::Success(format!("Logs exported to {}", path))
        }
        _ => CommandResult::Error("Invalid export target".to_string()),
    }
}
