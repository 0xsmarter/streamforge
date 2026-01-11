use crate::state::AppState;
use crate::theme::Theme;
use ratatui::{
    layout::{Constraint, Rect}, // Import Constraint
    text::Span,
    widgets::{Block, Borders, Gauge},
};

/// Visualizes connection usage across backends using vertical bars.
pub struct ConnectionPool;

impl ConnectionPool {
    pub fn render(area: Rect, app: &AppState, theme: &Theme) {
        let backends: Vec<_> = app.backends.iter().collect();
        if backends.is_empty() {
            return;
        }

        let constraints: Vec<Constraint> =
            vec![Constraint::Percentage(100 / backends.len() as u16)].repeat(backends.len());

        let chunks = ratatui::layout::Layout::default()
            .direction(ratatui::layout::Direction::Horizontal)
            .constraints::<&[_]>(constraints.as_ref())
            .split(area);

        for (i, entry) in backends.iter().enumerate() {
            if i >= chunks.len() {
                break;
            }

            let data = entry.value();

            let ratio = (data.active_connections as f64 / 2000.0).min(1.0);
            let color = if ratio > 0.8 {
                theme.warn
            } else {
                theme.primary
            };

            let _gauge = Gauge::default()
                .block(Block::default().borders(Borders::ALL).border_style(color))
                .ratio(ratio)
                .gauge_style(color)
                .label(Span::styled(
                    format!("{}", data.active_connections),
                    theme.fg,
                ))
                .use_unicode(true);

            // frame.render_widget(gauge, chunks[i]);
        }
    }
}
