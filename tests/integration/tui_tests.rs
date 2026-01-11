use chrono::Utc;
use streamforge_events::{AlertEvent, Event};
use streamforge_tui::state::app_state::{AppState, BackendData};
use streamforge_tui::state::view_state::ViewState;

#[test]
fn test_app_state_update() {
    let mut app = AppState::new();

    let alert = AlertEvent {
        timestamp: Utc::now(),
        title: "Test Alert".to_string(),
        description: "Unit test alert".to_string(),
        severity: streamforge_events::AlertSeverity::Low,
    };

    app.handle_event(Event::Alert(alert));

    assert_eq!(app.alerts.len(), 1);
    assert_eq!(app.alerts[0].title, "Test Alert");
}
