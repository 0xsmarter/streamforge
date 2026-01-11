use crate::components::Table;
use crate::state::app_state::AppState;
use crate::theme::Theme;
use ratatui::{layout::Rect, text::Span}; // Rename or remove if unused, but here we are removing it from the use block if it conflicts with local Table.

/// Detailed list view of backend servers.
pub struct BackendsView;

impl BackendsView {
    pub fn render<'a>(
        app: &AppState,
        _area: Rect,
        theme: &'a Theme,
    ) -> ratatui::widgets::Table<'a> {
        let backends: Vec<_> = app.backends.iter().collect();
        let headers = vec!["ID", "Address", "Status", "Conn", "Latency (ms)"];

        let rows: Vec<ratatui::widgets::Row> = backends
            .iter()
            .map(|entry| {
                // Correct DashMap access: get the value from the reference
                let data = entry.value();
                let id = entry.key();

                let style = match data.status {
                    streamforge_events::BackendStatus::Healthy => theme.success,
                    streamforge_events::BackendStatus::Degraded => theme.warn,
                    streamforge_events::BackendStatus::Unhealthy => theme.error,
                    _ => theme.dim,
                };

                ratatui::widgets::Row::new(vec![
                    Span::raw(id.clone()),
                    Span::raw(id.clone()), // Address missing in BackendData, using ID for now
                    Span::styled(format!("{:?}", data.status), style),
                    Span::raw(data.active_connections.to_string()),
                    Span::styled(format!("{:.2}", data.avg_latency_ms), style),
                ])
            })
            .collect();

        // Call the wrapper
        Table::render(_area, "Backend Status", headers, rows, theme)
    }
}
