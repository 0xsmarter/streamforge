use crate::state::AppState;
use crate::theme::Theme;
use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

/// Represents latency distribution buckets as a histogram.
pub struct LatencyHistogram;

impl LatencyHistogram {
    pub fn render(_area: Rect, app: &AppState, theme: &Theme) {
        let p99_history = app.metrics.p99_latency.latest(60);

        let mut buckets = [0usize; 4];
        for &lat in &p99_history {
            if lat < 50.0 {
                buckets[0] += 1;
            } else if lat < 100.0 {
                buckets[1] += 1;
            } else if lat < 300.0 {
                buckets[2] += 1;
            } else {
                buckets[3] += 1;
            }
        }

        let max = *buckets.iter().max().unwrap_or(&1);

        let mut lines = vec![
            Line::from(vec![Span::styled(
                "Latency P99 Distribution",
                theme.block_title(),
            )]),
            Line::default(),
        ];

        let labels = ["< 50ms", "50-100ms", "100-300ms", "> 300ms"];
        let colors = [theme.success, theme.primary, theme.warn, theme.error];

        for (i, &count) in buckets.iter().enumerate() {
            let width = if max > 0 {
                (count * 40 / max) as usize
            } else {
                0
            };
            let bar = "=".repeat(width);
            let bar_span = Span::styled(bar, colors[i]);
            let label_span = Span::styled(format!(" {:<10}: {} ", labels[i], count), theme.fg);

            lines.push(Line::from(vec![label_span, bar_span]));
        }

        let _paragraph = Paragraph::new(lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .wrap(Wrap { trim: true });

        // frame.render_widget(paragraph, _area);
    }
}
