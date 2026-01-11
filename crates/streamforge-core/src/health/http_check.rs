use bytes::Bytes;
use http_body_util::Empty;
use hyper::{Request, Version};
use hyper_util::client::legacy::{connect::HttpConnector, Client};
use hyper_util::rt::TokioExecutor;
use std::time::Duration;

/// Checks if a backend responds with a 2xx or 3xx HTTP status.
pub async fn http_check(url: &str, timeout: Duration) -> Result<(), Box<dyn std::error::Error>> {
    let uri: hyper::Uri = url.parse()?;

    // Configure HTTP connector
    let mut connector = HttpConnector::new();
    connector.set_connect_timeout(Some(timeout));

    // Build Hyper client with a concrete body type
    let client: Client<_, Empty<Bytes>> = Client::builder(TokioExecutor::new()).build(connector);

    // Build GET request
    let mut req = Request::builder()
        .method("GET")
        .uri(uri)
        .header("User-Agent", "Streamforge-HealthCheck")
        .body(Empty::<Bytes>::new())?;

    // Force HTTP/1.1
    *req.version_mut() = Version::HTTP_11;

    // Execute request with timeout
    let resp = tokio::time::timeout(timeout, client.request(req)).await??;

    // Accept 2xx and 3xx responses
    if resp.status().is_success() || resp.status().is_redirection() {
        Ok(())
    } else {
        Err(format!("HTTP status {}", resp.status()).into())
    }
}
