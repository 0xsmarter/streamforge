use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use std::fs::File;
use std::io::{self, BufReader};
use std::path::Path;
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CertError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    #[error("Failed to parse PEM: {0}")]
    Parse(String),

    #[error("No certificates found in file")]
    NoCertificates,

    #[error("No private key found in file")]
    NoKey,
}

/// Loads a certificate chain from a PEM file.
pub fn load_certs(path: &Path) -> Result<Vec<CertificateDer<'static>>, CertError> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);

    let certs: Vec<_> = rustls_pemfile::certs(&mut reader)
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(CertificateDer::from)
        .collect();

    if certs.is_empty() {
        return Err(CertError::NoCertificates);
    }

    Ok(certs)
}

/// Loads a private key from a PEM file.
/// Tries RSA first, then PKCS8.
pub fn load_private_key(path: &Path) -> Result<Arc<PrivateKeyDer<'static>>, CertError> {
    // ---- Try RSA keys ----
    {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);

        if let Ok(keys) =
            rustls_pemfile::rsa_private_keys(&mut reader).collect::<Result<Vec<_>, _>>()
        {
            if let Some(key) = keys.into_iter().next() {
                return Ok(Arc::new(PrivateKeyDer::from(key)));
            }
        }
    }

    // ---- Try PKCS8 keys ----
    {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);

        if let Ok(Some(key)) = rustls_pemfile::private_key(&mut reader) {
            return Ok(Arc::new(PrivateKeyDer::from(key)));
        }
    }

    Err(CertError::NoKey)
}

/// Configuration for a specific TLS domain/cert pair.
#[derive(Clone, Debug)]
pub struct CertConfig {
    pub certs: Vec<CertificateDer<'static>>,
    pub key: Arc<PrivateKeyDer<'static>>,
}

impl CertConfig {
    pub fn new(cert_path: &Path, key_path: &Path) -> Result<Self, CertError> {
        let certs = load_certs(cert_path)?;
        let key = load_private_key(key_path)?;
        Ok(Self { certs, key })
    }
}
