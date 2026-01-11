use crate::state::AppState;
use crate::theme::Theme;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect}, // Import Constraint
    text::Span,
    widgets::{Block, Borders, Gauge},
};

/// Visualizes traffic distribution as horizontal bars.
pub struct LoadDistribution;

impl LoadDistribution {
    pub fn render(area: Rect, app: &AppState, theme: &Theme) {
        let backends: Vec<_> = app.backends.iter().collect();
        let total_rps: f64 = backends.iter().map(|entry| entry.value().rps).sum();

        if total_rps == 0.0 {
            return;
        }

        let row_constraints: Vec<Constraint> = vec![Constraint::Length(3)].repeat(backends.len());

        let list_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints::<&[_]>(row_constraints.as_ref())
            .split(area);

        for (i, entry) in backends.iter().enumerate() {
            if i >= list_chunks.len() {
                break;
            }

            let data = entry.value();
            let id = entry.key();

            let ratio = data.rps / total_rps;
            let label = format!("{:.1}%", ratio * 100.0);

            let _gauge = Gauge::default()
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(ratatui::style::Style::default().fg(theme.dim)),
                )
                .ratio(ratio)
                .gauge_style(theme.secondary)
                .label(Span::styled(format!(" {} ({})", id, label), theme.fg))
                .use_unicode(true);

            // frame.render_widget(gauge, list_chunks[i]);
        }
    }
}
