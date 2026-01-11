use crate::state::AppState;
use crate::theme::Theme;
use crate::widgets::LoadDistribution;
use crate::widgets::RequestGraph;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    // widgets::Block,
};

// Traffic analytics view
pub struct TrafficView;

impl TrafficView {
    pub fn render(area: Rect, app: &AppState, theme: &Theme) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(area);

        // Main Request Graph
        RequestGraph::render(chunks[0], app, theme);

        // Load Distribution Bars
        LoadDistribution::render(chunks[1], app, theme);
    }
}
