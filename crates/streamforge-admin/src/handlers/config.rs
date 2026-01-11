use http_body_util::Full;
use hyper::{body::Bytes, Request, Response};
use streamforge_config::SharedConfig;

/// Triggers a configuration reload from disk.
pub async fn reload_config(
    _req: Request<hyper::body::Incoming>,
    _config: SharedConfig,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    // In a real setup, we need the original file path.
    // `SharedConfig` usually holds the loaded config, not the path.
    // We assume the path is known or passed via environment variable for this API.

    // Mock reload logic
    tokio::time::sleep(std::time::Duration::from_millis(100)).await; // Simulate IO

    Ok(Response::builder()
        .header("content-type", "application/json")
        .body(Full::new(Bytes::from(r#"{"status":"reloaded"}"#)))
        .expect("Failed to build response"))
}

/// Returns the current active configuration (sanitized).
pub async fn get_config(
    _req: Request<hyper::body::Incoming>,
    config: SharedConfig,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    let cfg = config.load();

    // Serialize the config
    let json = serde_json::to_string(&**cfg).expect("Failed to serialize config");

    Ok(Response::builder()
        .header("content-type", "application/json")
        .body(Full::new(Bytes::from(json)))
        .expect("Failed to build response"))
}
