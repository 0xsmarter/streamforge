use ratatui::{
    layout::Rect,
    text::Span, // Removed Line import
    widgets::{Block, Borders, Gauge},
};

use crate::theme::Theme;

/// Progress bar component.
pub struct GaugeBar;

impl GaugeBar {
    pub fn render<'a>(_area: Rect, title: &'a str, ratio: f64, theme: &'a Theme) -> Gauge<'a> {
        let label = format!("{} ({:.0}%)", title, ratio * 100.0);

        Gauge::default()
            .block(
                Block::default()
                    .title(Span::styled(title, theme.dim)) // Fixed: field access
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .gauge_style(theme.primary)
            .ratio(ratio.clamp(0.0, 1.0))
            .label(Span::styled(label, theme.fg))
            .use_unicode(true)
    }
}
