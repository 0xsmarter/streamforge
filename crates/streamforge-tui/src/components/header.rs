use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

// Fixed import path
use crate::state::app_state::AppState;
use crate::theme::Theme;

/// Top status bar.
pub struct Header;

impl Header {
    pub fn render(_area: Rect, app: &AppState, theme: &Theme) {
        // Fixed: Prefixed area
        let title = Span::styled(" StreamForge ", theme.block_title());

        // Calculate uptime string
        let uptime = app
            .last_update
            .signed_duration_since(chrono::Utc::now())
            .num_seconds()
            .abs();
        let uptime_str = format!("Uptime: {}s", uptime);

        // Construct status line
        let line = Line::from(vec![
            title,
            Span::raw(" | "),
            Span::styled(uptime_str, theme.dim), // Fixed: field access
            Span::raw(" | "),
            Span::styled(format!("Nodes: {}", app.backends.len()), theme.primary),
        ]);

        let _header = Paragraph::new(line) // Fixed: Prefixed
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            );
    }
}
