use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// Core event type following through the bus.
// All variants implement Clone to support broadcast channels
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event {
    // Traffic and performance metrics
    Metric(MetricEvent),

    // Changes in backend health status or circuit breaker state.
    Health(HealthEvent),

    // Sytem-level events (startup, shutdown, config changes).
    System(SystemEvent),

    // Log message captured for UI display.
    Log(LogEvent),

    // Alert triggered by thresholds.
    Alert(AlertEvent),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricEvent {
    pub timestamp: DateTime<Utc>,

    // Rolling request rate (requests per second).
    pub rps: f64,

    // Latency percentiles in milliseconds.
    pub latency_p50: u64,
    pub latency_p99: u64,

    // Current active connection count.
    pub active_connections: usize,

    // Error rate percentage (0.0 - 100.0).
    pub error_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthEvent {
    pub timestamp: DateTime<Utc>,
    pub backend_id: String,

    // Current health state.
    pub status: BackendStatus,

    // Optional details like error message or latency.
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum BackendStatus {
    Healthy,
    Degraded,
    Unhealthy,
    Draining,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemEvent {
    pub timestamp: DateTime<Utc>,
    pub level: SystemLevel,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SystemLevel {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEvent {
    pub timestamp: DateTime<Utc>,
    pub level: LogLevel,
    pub target: String,
    pub message: String,

    // Context for tracing (e.g, correlation ID).
    pub context: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertEvent {
    pub timestamp: DateTime<Utc>,
    pub severity: AlertSeverity,
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertSeverity {
    Low,
    Medium,
    High,
    Critical,
}
