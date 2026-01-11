use super::certificate::{CertConfig, CertError};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tracing::info;

/// Holds the resolved TLS configuration for all configured domains.
/// This is stored in an `ArcSwap` for hot-reloading.
#[derive(Clone, Debug)]
pub struct TlsManager {
    // Maps SNI hostname to the actual CertConfig
    configs: Arc<parking_lot::RwLock<HashMap<String, CertConfig>>>,
    default_path: Option<PathBuf>,
    default_key_path: Option<PathBuf>,
}

impl TlsManager {
    pub fn new() -> Self {
        Self {
            configs: Arc::new(parking_lot::RwLock::new(HashMap::new())),
            default_path: None,
            default_key_path: None,
        }
    }

    /// Loads a default certificate from the filesystem immediately.
    pub fn load_default(&mut self, cert_path: PathBuf, key_path: PathBuf) -> Result<(), CertError> {
        let config = CertConfig::new(&cert_path, &key_path)?;

        // We use "default" as the key for the default cert
        self.configs.write().insert("default".to_string(), config);

        self.default_path = Some(cert_path.clone());
        self.default_key_path = Some(key_path);

        info!("Loaded default TLS certificate from {:?}", cert_path);
        Ok(())
    }

    /// Reloads the default certificate from disk.
    /// Useful for SIGHUP or watcher triggers.
    pub fn reload_default(&self) -> Result<(), CertError> {
        if let (Some(cert_p), Some(key_p)) = (&self.default_path, &self.default_key_path) {
            let config = CertConfig::new(cert_p, key_p)?;
            self.configs.write().insert("default".to_string(), config);
            info!("Reloaded default TLS certificate");
        }
        Ok(())
    }

    /// Retrieves the configuration for a specific SNI hostname.
    /// Returns the default config if no specific match is found.
    pub fn get_config(&self, sni_hostname: Option<&str>) -> Option<Arc<CertConfig>> {
        let map = self.configs.read();

        // 1. Try exact match
        if let Some(hostname) = sni_hostname {
            if let Some(cert) = map.get(hostname) {
                // Note: we can't return Arc<CertConfig> directly from map if we want to avoid cloning Arc,
                // but since we hold a read lock, the values are safe.
                // However, Rustls wants Arc<Certificate/PKey>.
                // We just need to return the struct, rustls acceptor handles the rest.
                // Returning a clone of the Arc (or the data) is fine here.
                return Some(Arc::new(cert.clone()));
            }
        }

        // 2. Fallback to default
        map.get("default").map(|c| Arc::new(c.clone()))
    }
}
