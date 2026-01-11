pub mod acceptor;
pub mod certificate;
pub mod config;
pub mod connector;
pub mod sni;

pub use acceptor::TlsAcceptor;
pub use config::TlsManager;
pub use connector::BackendConnector;

/// Initializaes the CryptoProvider required by Rustls 0.23
/// Must be called once at application startup.
pub fn init_crypto() {
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("Failed to install CryptoProvider");
}
