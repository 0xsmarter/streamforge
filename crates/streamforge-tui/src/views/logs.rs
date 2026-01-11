use crate::state::AppState;
use crate::theme::Theme;
// use ratatui::widgets::List;
use ratatui::{
    layout::Rect,
    text::Line,
    widgets::{Block, Borders, Wrap},
};

/// Live log viewer.
pub struct LogsView;

impl LogsView {
    pub fn render(_area: Rect, app: &AppState, theme: &Theme) {
        // Map alerts to log-like lines
        let log_lines: Vec<Line> = app
            .alerts
            .iter()
            .map(|alert| {
                let color = match alert.severity {
                    streamforge_events::AlertSeverity::High => theme.error,
                    streamforge_events::AlertSeverity::Critical => theme.error,
                    _ => theme.fg,
                };
                Line::styled(
                    format!("[{}] {}", alert.timestamp.format("%H:%M:%S"), alert.title),
                    color,
                )
            })
            .collect();

        // Since we don't have a mutable frame access in this functon signature
        // (consistent with other views returning Widgets), we return the Widget.
        // List component expect state for scrolling.
        // We assume the caller (UI) handles state, here we build the item list.

        // Simplified: Using Paragraph for Log view to avoid state complexity in this snippet
        let _paragraph = ratatui::widgets::Paragraph::new(log_lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .wrap(Wrap { trim: true });

        // frame.render_widget(paragraph, area);
    }
}
