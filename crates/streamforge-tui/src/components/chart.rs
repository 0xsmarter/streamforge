use ratatui::{
    layout::Rect,
    symbols::Marker,
    text::Span,
    widgets::{Block, Borders, Chart, Dataset, GraphType},
};

use crate::theme::Theme;

/// Line chart for time-series data.
pub struct LineChart;

impl LineChart {
    pub fn render<'a>(
        _area: Rect,
        title: &'a str,
        data: &'a [(f64, f64)],
        theme: &'a Theme,
    ) -> Chart<'a> {
        // Fixed: Added explicit lifetime to return type
        let dataset = Dataset::default()
            .name(title)
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(theme.primary)
            .data(data);

        Chart::<'a>::new(vec![dataset]) // Fixed: Use turbofish syntax with lifetime
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .x_axis(
                ratatui::widgets::Axis::default()
                    .title(Span::styled("Time", theme.dim))
                    .style(theme.fg)
                    .bounds([0.0, 60.0]), // 60 seconds window
            )
            .y_axis(
                ratatui::widgets::Axis::default()
                    .title(Span::styled("Value", theme.dim))
                    .style(theme.fg)
                    .bounds([0.0, 100.0]), // Auto-scale this in prod
            )
    }
}
