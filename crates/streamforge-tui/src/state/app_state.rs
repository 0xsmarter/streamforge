use crate::state::history::RingBuffer;
use crate::state::view_state::{ActiveTab, ViewState};
use chrono::{DateTime, Utc};
use dashmap::DashMap;
use streamforge_events::{BackendStatus, Event};

/// The global application state container.
/// Holds control state (view selection) and data state (metrics/backends).
#[derive(Clone)]
pub struct AppState {
    // --- Control State ---
    pub running: bool,
    pub active_view: ActiveTab,
    pub view_state: ViewState,

    // --- Data State ---
    pub metrics: GlobalMetrics,
    pub backends: DashMap<String, BackendData>,
    pub alerts: Vec<streamforge_events::AlertEvent>,
    pub last_update: DateTime<Utc>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        Self {
            running: true,
            active_view: ActiveTab::Dashboard,
            view_state: ViewState::default(),
            metrics: GlobalMetrics::new(),
            backends: DashMap::new(),
            alerts: Vec::new(),
            last_update: Utc::now(),
        }
    }

    /// Updates state based on a new Event.
    pub fn handle_event(&mut self, event: Event) {
        match event {
            Event::Metric(metric) => {
                self.metrics.rps.push(metric.rps);
                self.metrics.p99_latency.push(metric.latency_p99 as f64);
            }
            Event::Health(health) => {
                self.backends
                    .entry(health.backend_id)
                    .or_insert_with(|| BackendData::new()) // Fixed closure syntax
                    .update_status(health.status);
            }
            Event::Alert(alert) => {
                self.alerts.push(alert);
                if self.alerts.len() > 50 {
                    self.alerts.remove(0);
                }
            }
            _ => {}
        }
        self.last_update = Utc::now();
    }
}

/// Container for rolling averages.
#[derive(Clone)]
pub struct GlobalMetrics {
    pub rps: RingBuffer<f64, 60>, // Last 60 seconds
    pub p99_latency: RingBuffer<f64, 60>,
}

impl GlobalMetrics {
    fn new() -> Self {
        Self {
            rps: RingBuffer::new(0.0),
            p99_latency: RingBuffer::new(0.0),
        }
    }
}

/// Snapshot data for a single backend.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct BackendData {
    pub status: BackendStatus,
    pub rps: f64,
    pub active_connections: usize,
    pub avg_latency_ms: f64,
}

impl BackendData {
    pub fn new() -> Self {
        Self {
            status: BackendStatus::Healthy,
            rps: 0.0,
            active_connections: 0,
            avg_latency_ms: 0.0,
        }
    }

    pub fn update_status(&mut self, status: BackendStatus) {
        self.status = status;
    }
}
