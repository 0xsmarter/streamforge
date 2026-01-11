use crate::components::LineChart;
use crate::state::AppState;
use crate::theme::Theme;
// use crate::utils::formatting::human_duration;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

/// Deep dive into numerical metrics
pub struct MetricsView;

impl MetricsView {
    pub fn render(area: Rect, app: &AppState, theme: &Theme) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(4), Constraint::Min(0)])
            .split(area);

        // Summary Text
        let current_rps = *app.metrics.rps.latest(1).first().unwrap_or(&0.0);
        let current_p99 = *app.metrics.p99_latency.latest(1).first().unwrap_or(&0.0);

        let summary = vec![Line::from(vec![
            Span::styled("Current RPS: ", theme.dim),
            Span::styled(format!("{:.2}", current_rps), theme.primary),
            Span::raw("  "),
            Span::styled("Current p99: ", theme.dim),
            Span::styled(format!("{:.2}ms", current_p99), theme.warn),
        ])];

        let _p = Paragraph::new(summary)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .wrap(Wrap { trim: true });

        // Graphs (P99 Trend)
        // In a full impl , we'd have multiple graph widgets here
        LineChart::render(chunks[1], "P99 Latency Trend", &vec![(0.0, 0.0)], theme);
    }
}
