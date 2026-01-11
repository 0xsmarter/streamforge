use crate::types::Config;
use crate::Error;
use std::collections::HashSet;

// Validates the configuration logic and file references.

pub fn validate_config(config: &Config) -> Result<(), Error> {
    // 1. Check Backends
    if config.backends.is_empty() {
        return Err(Error::Validation(
            "At least one backend must be defined".into(),
        ));
    }

    let mut backend_ids = HashSet::new();
    for backend in &config.backends {
        if backend.id.is_empty() {
            return Err(Error::Validation("Backend ID cannot be empty".into()));
        }

        if backend.weight == 0 {
            return Err(Error::Validation(format!(
                "Backend '{}' has zero weight, resulting in no traffic routing.",
                backend.id
            )));
        }

        if !backend_ids.insert(&backend.id) {
            return Err(Error::Validation(format!(
                "Duplicate backend ID found: {}",
                backend.id
            )));
        }

        // Check if URL is parseable
        if let Err(e) = url::Url::parse(&backend.address) {
            return Err(Error::Validation(format!(
                "Invalid backend URL '{}' : {}",
                backend.address, e
            )));
        }
    }
    // 2. Check TLS Files if enabled
    if let Some(tls) = &config.tls {
        if !tls.cert_path.exists() {
            return Err(Error::Validation(format!(
                "TLS Certificate not found: {:?}",
                tls.cert_path
            )));
        }
        if !tls.key_path.exists() {
            return Err(Error::Validation(format!(
                "TLS Key not found: {:?}",
                tls.key_path
            )));
        }
    }

    // 3. Check Threads
    if let Some(threads) = config.server.worker_threads {
        if threads == 0 {
            return Err(Error::Validation(
                "Worker threads must be at least 1".into(),
            ));
        }
    }

    Ok(())
}
