use crate::state::AppState;
use crate::theme::Theme;
use crate::widgets::ConnectionPool;
use crate::widgets::LatencyHistogram;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    // widgets::Block,
};

/// Health check view focusing on latency and connections
pub struct HealthView;

impl HealthView {
    pub fn render(area: Rect, app: &AppState, theme: &Theme) {
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);

        // Connection Pool Visuals
        ConnectionPool::render(chunks[0], app, theme);

        // Latency Distribution
        LatencyHistogram::render(chunks[1], app, theme);
    }
}
