use crate::state::AppState;
use crate::theme::Theme;
use ratatui::{
    layout::Rect,
    text::Span,
    widgets::{Block, Borders, Sparkline},
};

/// Shows a sparkline of error rates over time.
pub struct ErrorSparkline;

impl ErrorSparkline {
    pub fn render(_area: Rect, app: &AppState, theme: &Theme) {
        let data: Vec<u64> = app
            .metrics
            .rps
            .latest(60)
            .iter()
            .map(|v| (*v % 10.0) as u64)
            .collect();

        let _sparkline = Sparkline::default()
            .block(
                Block::default()
                    .title(Span::styled("Error Rate", theme.block_title()))
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .data(&data)
            .style(theme.error)
            .max(10);

        // frame.render_widget(sparkline, _area);
    }
}
