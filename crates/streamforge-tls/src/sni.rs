use crate::certificate::CertConfig;
use std::collections::HashMap;
use std::sync::Arc;

/// Resolves SNI (Server Name Indication) hostnames
/// to the appropriate TLS certificate configuration.
///
/// Matching priority:
/// 1. Exact match
/// 2. Longest wildcard suffix match
/// 3. Default certificate
pub struct SniResolver {
    /// Exact domain matches: `www.example.com`
    exact_matches: HashMap<String, Arc<CertConfig>>,

    /// Wildcard suffix matches:
    /// `example.com` → matches `*.example.com`
    wildcard_map: HashMap<String, Vec<Arc<CertConfig>>>,

    /// Default certificate
    default: Option<Arc<CertConfig>>,
}

impl SniResolver {
    /// Creates a new SNI resolver.
    pub fn new(certs: Vec<(String, Arc<CertConfig>)>, default: Option<Arc<CertConfig>>) -> Self {
        let mut exact_matches = HashMap::new();
        let mut wildcard_map: HashMap<String, Vec<Arc<CertConfig>>> = HashMap::new();

        for (domain, config) in certs {
            let domain_lower = domain.to_ascii_lowercase();

            if let Some(stripped) = domain_lower.strip_prefix("*.") {
                wildcard_map
                    .entry(stripped.to_string())
                    .or_insert_with(Vec::new)
                    .push(config);
            } else {
                exact_matches.insert(domain_lower, config);
            }
        }

        Self {
            exact_matches,
            wildcard_map,
            default,
        }
    }

    /// Resolves the SNI hostname to the correct certificate.
    pub fn resolve(&self, sni_hostname: Option<&str>) -> Option<Arc<CertConfig>> {
        let hostname = sni_hostname?
            .trim()
            .trim_end_matches('.')
            .to_ascii_lowercase();

        if hostname.is_empty() {
            return self.default.clone();
        }

        // 1️⃣ Exact match
        if let Some(cert) = self.exact_matches.get(&hostname) {
            return Some(cert.clone());
        }

        // 2️⃣ Longest wildcard suffix match
        let mut dot_pos = 0;

        loop {
            if let Some(pos) = hostname[dot_pos..].find('.') {
                dot_pos += pos + 1;
                let suffix = &hostname[dot_pos..];

                if let Some(candidates) = self.wildcard_map.get(suffix) {
                    // First candidate is sufficient — suffix length already defines priority
                    return candidates.first().cloned();
                }
            } else {
                break;
            }
        }

        // 3️⃣ Default
        self.default.clone()
    }
}

/// Validates whether a domain is suitable for SNI usage.
pub fn validate_sni_domain(domain: &str) -> Result<(), String> {
    if domain.is_empty() {
        return Err("Domain cannot be empty".to_string());
    }

    if !domain.is_ascii() {
        return Err("SNI domains must be ASCII".to_string());
    }

    if domain.contains(char::is_whitespace) {
        return Err("Domain contains whitespace".to_string());
    }

    if domain.starts_with('.') || domain.starts_with('-') {
        return Err("Domain cannot start with '.' or '-'".to_string());
    }

    Ok(())
}
