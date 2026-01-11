use hyper_util::client::legacy::{connect::HttpConnector, Client, Client as LegacyClient};
use hyper_util::rt::TokioExecutor;

/// Manages the connection pool and client configuration for upstream connections.
pub struct UpstreamClient {
    client: LegacyClient<HttpConnector, hyper::body::Incoming>,
}

impl UpstreamClient {
    pub fn new() -> Self {
        let connector = HttpConnector::new();
        let client = Client::builder(TokioExecutor::new())
            .pool_idle_timeout(std::time::Duration::from_secs(90))
            .pool_max_idle_per_host(100)
            .http2_only(false) // Support HTTP/1.1
            .build(connector);

        Self { client }
    }

    pub fn get(&self) -> &LegacyClient<HttpConnector, hyper::body::Incoming> {
        &self.client
    }
}
