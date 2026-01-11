use crate::types::{Algorithm, PassiveHealthConfig};

pub fn default_algorithm() -> Algorithm {
    Algorithm::RoundRobin
}

pub fn default_weight() -> u32 {
    1
}

pub fn default_enabled() -> bool {
    true
}

pub fn default_tls_protocols() -> Vec<String> {
    vec!["TLSv1.3".to_string(), "TLSv1.2".to_string()]
}

pub fn default_eject_duration_secs() -> u64 {
    30
}

impl Default for PassiveHealthConfig {
    fn default() -> Self {
        Self {
            max_failures: 5,
            eject_duration_secs: default_eject_duration_secs(),
        }
    }
}
