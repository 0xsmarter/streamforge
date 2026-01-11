use crate::state::AppState;
use crate::theme::Theme;
use ratatui::{
    layout::Rect,
    symbols::Marker,
    text::Span,
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType},
};

/// Renders a real-time line chart of Requests Per Second (RPS).
pub struct RequestGraph;

impl RequestGraph {
    pub fn render(_area: Rect, app: &AppState, theme: &Theme) {
        let data: Vec<(f64, f64)> = app
            .metrics
            .rps
            .latest(60)
            .into_iter()
            .enumerate()
            .map(|(i, val)| (i as f64, val))
            .collect();

        if data.is_empty() {
            return;
        }

        let max_val = data.iter().map(|(_, y)| *y).fold(0.0, f64::max).max(100.0);

        let dataset = Dataset::default()
            .name("RPS")
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(theme.primary)
            .data(&data);

        let x_labels = vec![Span::styled("60s", theme.fg), Span::styled("0s", theme.fg)];

        let y_labels = vec![
            Span::styled(format!("{:.0}", max_val), theme.fg),
            Span::styled("0", theme.fg),
        ];

        let _chart = Chart::new(vec![dataset])
            .block(
                Block::default()
                    .title(Span::styled("Request Rate", theme.block_title()))
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .x_axis(
                Axis::default()
                    .style(theme.fg)
                    .bounds([0.0, 60.0])
                    .labels(x_labels),
            )
            .y_axis(
                Axis::default()
                    .style(theme.fg)
                    .bounds([0.0, max_val * 1.2])
                    .labels(y_labels),
            );

        // frame.render_widget(chart, _area);
    }
}
