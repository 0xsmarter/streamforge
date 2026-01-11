use crate::state::AppState;
use crate::theme::Theme;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge}, // Removed Wrap
};

/// Visualizes backend health in a compact grid.
/// Shows Status + Active Connections + Latency.
pub struct BackendMatrix;

impl BackendMatrix {
    pub fn render(area: Rect, app: &AppState, theme: &Theme) {
        let backends: Vec<_> = app.backends.iter().collect();

        if backends.is_empty() {
            // In real app: frame.render_widget(text, area);
            return;
        }

        // Calculate columns based on width
        let width = area.width as usize;
        let cols = (width / 25).max(1);

        // Create constraints for vertical layout (rows of backends)
        // Use turbofish syntax to resolve type inference
        let row_constraints: Vec<Constraint> = vec![Constraint::Length(6); cols];

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints::<&[_]>(row_constraints.as_ref()) // Fixed E0284
            .split(area);

        // Create constraints for horizontal layout (columns per row)
        let col_constraints: Vec<Constraint> = vec![Constraint::Length(25); cols];
        let backend_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints::<&[_]>(col_constraints.as_ref()) // Fixed E0284
            .split(chunks[0]);

        for (i, entry) in backends.iter().enumerate() {
            if i >= backend_chunks.len() {
                break;
            }

            // Fix: Access DashMap RefMulti correctly
            let data = entry.value();
            let id = entry.key();

            let _area = backend_chunks[i];
            let color = match data.status {
                streamforge_events::BackendStatus::Healthy => theme.success,
                streamforge_events::BackendStatus::Degraded => theme.warn,
                streamforge_events::BackendStatus::Unhealthy => theme.error,
                _ => theme.dim, // Field access (no parentheses)
            };

            let title = Line::from(vec![
                Span::styled(" ", color),
                Span::styled(id, theme.block_title()),
            ]);

            // Connection Load Gauge
            let conn_ratio = (data.active_connections as f64 / 1000.0).min(1.0); // Assume 1000 max for viz

            let _gauge = Gauge::default()
                .block(
                    Block::default()
                        .title(title)
                        .borders(Borders::ALL)
                        .border_style(color),
                )
                .ratio(conn_ratio)
                .gauge_style(color)
                .label(format!(
                    "{} Conn | {:.2}ms",
                    data.active_connections, data.avg_latency_ms
                ));

            // frame.render_widget(gauge, area);
        }
    }
}
