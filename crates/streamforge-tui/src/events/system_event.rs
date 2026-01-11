use crate::state::app_state::AppState; // Fixed path
use crate::state::app_state::BackendData;
use streamforge_events::Event; // Removed unused AlertEvent

/// Handles System events (Health changes, Alerts).
/// Triggers visual indicators (toasts, status colors).
pub struct SystemEventHandler;

impl SystemEventHandler {
    pub fn update(state: &mut AppState, event: Event) {
        match event {
            Event::Health(health) => {
                state
                    .backends
                    .entry(health.backend_id.clone())
                    .and_modify(|data: &mut BackendData| data.update_status(health.status)) // Fixed type annotation
                    .or_insert_with(|| BackendData::new());

                state.last_update = health.timestamp;
            }
            Event::Alert(alert) => {
                // Push alert to global stack
                state.alerts.push(alert);

                // Prune old alerts
                if state.alerts.len() > 20 {
                    state.alerts.remove(0);
                }
            }
            Event::System(_) => {
                // System startup/shutdown events
            }
            _ => {}
        }
    }
}
