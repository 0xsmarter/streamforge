use crate::components::ListView; // Correct import
use crate::state::app_state::AppState;
use crate::theme::Theme;
use ratatui::{
    layout::Rect,
    text::Span,
    widgets::List, // ratatui List, used only for the return type of our wrapper
};

/// Dedicated view for system alerts.
pub struct AlertsView;

impl AlertsView {
    pub fn render<'a>(app: &AppState, _area: Rect, theme: &Theme) -> List<'a> {
        let items: Vec<ratatui::text::Line> = app
            .alerts
            .iter()
            .rev() // Newest first
            .map(|alert| {
                let color = match alert.severity {
                    streamforge_events::AlertSeverity::Critical => theme.error,
                    streamforge_events::AlertSeverity::High => theme.error,
                    streamforge_events::AlertSeverity::Medium => theme.warn,
                    streamforge_events::AlertSeverity::Low => theme.fg,
                };

                let span = Span::styled(
                    format!("[{}] {} ", alert.timestamp.format("%H:%M:%S"), alert.title),
                    color,
                );
                ratatui::text::Line::from(span)
            })
            .collect();

        // Call the wrapper
        ListView::render(_area, items, &mut Default::default(), theme)
    }
}
