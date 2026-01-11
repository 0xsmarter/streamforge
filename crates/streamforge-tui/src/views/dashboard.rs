use crate::state::AppState;
use crate::theme::Theme;
use crate::widgets::{BackendMatrix, ErrorSparkline, RequestGraph};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    text::Span,
    widgets::{Block, Borders, Paragraph},
};

// Main dashboard aggregating high-level metrics.
pub struct DashboardView;

impl DashboardView {
    pub fn render(area: Rect, app: &AppState, theme: &Theme) {
        // Top row: Traffic & Errors
        let top_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
            .split(area);

        // Bottom row: Backend Matrix & Alerts
        let main_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(top_chunks[0]);

        // Render Graphs
        RequestGraph::render(main_chunks[0], app, theme);
        ErrorSparkline::render(main_chunks[1], app, theme);

        // Render Backends
        BackendMatrix::render(top_chunks[1], app, theme);

        // Render Quick Alerts (Bottom overlay)
        Self::render_alerts_footer(area, app, theme);
    }

    fn render_alerts_footer(_area: Rect, app: &AppState, theme: &Theme) {
        // Grad latest alert
        if let Some(alert) = app.alerts.last() {
            let alert_text = format!(" [ALERT] {} ", alert.title);
            let _footer = Paragraph::new(Span::styled(alert_text, theme.error))
                .alignment(Alignment::Center)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(theme.error),
                );

            // In real impl: frame.render_widget(footer, bottom_bar_area)
        }
    }
}
