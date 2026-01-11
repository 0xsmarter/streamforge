use std::time::Duration;

// Converts byte counts to human-readable format (e.g, 1024 -> 1.0KB).

pub fn human_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    if bytes >= TB {
        format!("{:.2} TB", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

/// Formats duration to milliseconds with a fixed width.
pub fn human_duration(dur: Duration) -> String {
    let ms = dur.as_secs_f64() * 1000.0;
    if ms < 1000.0 {
        format!("{:.2}ms", ms)
    } else {
        format!("{:.2}s", ms / 1000.0)
    }
}

/// Formats percentage with color awareness (optional)
pub fn human_percent(value: f64) -> String {
    format!("{:.1}%", value)
}
