use crate::state::app_state::AppState;
use streamforge_events::Event;

// Handles Metric events from the backend.
// Updates the TUI's internal statistics buffers.

pub struct MetricsUpdater;

impl MetricsUpdater {
    pub fn update(state: &mut AppState, event: Event) {
        if let Event::Metric(m) = event {
            // 1. Update Global Metrics
            state.metrics.rps.push(m.rps);
            state.metrics.p99_latency.push(m.latency_p99 as f64);

            // 2. Propagate to active view needed (e.g, Traffic graph)
            // In this architecture, `render` pulls from `state`, so we update state here.
        }
    }
}
