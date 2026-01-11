use arc_swap::ArcSwap;
use rustls::ServerConfig;

use std::sync::Arc;
use tokio::net::TcpStream;
use tokio_rustls::server::TlsStream;
use tokio_rustls::TlsAcceptor as RustlsTlsAcceptor;
use tracing::trace;

use rustls::sign::CertifiedKey;

use crate::config::TlsManager;

/// =======================
/// TLS Acceptor
/// =======================

#[derive(Clone)]
pub struct TlsAcceptor {
    /// Hot-swappable TLS configuration
    config: Arc<ArcSwap<ServerConfig>>,

    /// Certificate manager (hot reload source)
    manager: Arc<TlsManager>,
}

impl TlsAcceptor {
    /// Create a new TLS acceptor
    pub fn new(manager: Arc<TlsManager>) -> Self {
        // Initialize with default (empty/placeholder) or dummy config
        // It will be updated by `update_config` immediately after
        let empty_config = ServerConfig::builder()
            .with_no_client_auth()
            .with_cert_resolver(Arc::new(Resolver(manager.clone())));

        Self {
            config: Arc::new(ArcSwap::from_pointee(empty_config)),
            manager,
        }
    }

    /// Rebuild and hot-swap the `ServerConfig`
    pub fn update_config(&self) {
        let resolver = Arc::new(Resolver(self.manager.clone()));

        let mut config = ServerConfig::builder()
            .with_no_client_auth()
            .with_cert_resolver(resolver);

        // ALPN protocols
        config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];

        self.config.store(Arc::new(config));
    }

    /// Accept a TCP connection and perform TLS handshake
    pub async fn accept(&self, stream: TcpStream) -> std::io::Result<TlsStream<TcpStream>> {
        let acceptor = RustlsTlsAcceptor::from(self.config.load_full());
        acceptor.accept(stream).await
    }
}

/// =======================
/// Certificate Resolver
/// =======================

#[derive(Debug)]
struct Resolver(Arc<TlsManager>);

impl rustls::server::ResolvesServerCert for Resolver {
    fn resolve(&self, client_hello: rustls::server::ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        let sni = client_hello.server_name();

        // config::TlsManager returns Option<Arc<CertConfig>>
        // We need to convert it to Option<Arc<CertifiedKey>>
        if let Some(cert_config) = self.0.get_config(sni) {
            // Parse the private key into a SigningKey using Ring provider
            // We use Ring explicitly since we switched the provider.
            // Note: This parsing might be expensive to do on every handshake.
            // Ideally config::TlsManager should cache this.
            match rustls::crypto::ring::sign::any_supported_type(&cert_config.key) {
                Ok(signing_key) => {
                    let ck = CertifiedKey::new(cert_config.certs.clone(), signing_key);
                    return Some(Arc::new(ck));
                }
                Err(e) => {
                    trace!("Failed to parse private key for SNI {:?}: {:?}", sni, e);
                }
            }
        }

        trace!("No cert found for SNI: {:?}", sni);
        None
    }
}
