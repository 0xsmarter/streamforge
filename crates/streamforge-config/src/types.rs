use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;

// Top-level configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub load_balancer: LoadBalancer,
    pub backends: Vec<Backend>,
    pub tls: Option<TlsConfig>,
    pub rate_limit: Option<RateLimit>,
    pub health_check: HealthCheck,
}

// Server networking configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub listen_address: SocketAddr,
    pub worker_threads: Option<usize>,
    pub max_connections: usize,
    pub http: HttpConfig,
}

// Http specific settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpConfig {
    pub request_timeout_secs: u64,
    pub keep_alive_timeout_secs: u64,
    pub max_header_size_bytes: usize,
}

// Load balancing strategy and session affinity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadBalancer {
    #[serde(default)]
    pub strategy: Algorithm,
    pub sticky_sessions: Option<StickySessionConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Algorithm {
    RoundRobin,
    LeastConnections,
    WeightedRoundRobin,
    ConsistentHash,
    IpHash,
    Random,
}

impl Default for Algorithm {
    fn default() -> Self {
        Algorithm::RoundRobin
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StickySessionConfig {
    pub cookie_name: String,
    pub ttl_secs: u64,
}

// Represents an upstream backend server
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Backend {
    pub id: String,
    pub address: String,
    #[serde(default)]
    pub weight: u32,
    #[serde(default)]
    pub tags: HashMap<String, String>,
    #[serde(default)]
    pub enabled: bool,
}

// TLS termination settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TlsConfig {
    pub enabled: bool,
    pub cert_path: PathBuf,
    pub key_path: PathBuf,
    #[serde(default)]
    pub protocols: Vec<String>,
    #[serde(default)]
    pub ocsp_staple: bool,
}

// Global and per-IP rate limiting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimit {
    pub global: Option<RateLimitRule>,
    pub per_ip: Option<RateLimitRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitRule {
    pub requests_per_second: u64,
    pub burst_size: u32,
}

// Active and passive health check settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheck {
    pub interval_secs: u64,
    pub timeout_secs: u64,
    pub unhealthy_threshold: u64,
    pub healthy_threshold: u32,
    #[serde(default)]
    pub passive_checks: PassiveHealthConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PassiveHealthConfig {
    #[serde(default)]
    pub max_failures: u32,
    #[serde(default)]
    pub eject_duration_secs: u64,
}
