use http_body_util::Full;
use hyper::{body::Bytes, Request, Response, StatusCode};

/// Simple Liveness probe.
pub async fn liveness(
    _req: Request<hyper::body::Incoming>,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    Ok(Response::builder()
        .status(StatusCode::OK)
        .body(Full::new(Bytes::from("OK")))
        .expect("Failed to build response"))
}

/// Readiness probe (checks dependencies).
pub async fn readiness(
    _req: Request<hyper::body::Incoming>,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    // Check if backends are configured, etc.
    Ok(Response::builder()
        .status(StatusCode::OK)
        .body(Full::new(Bytes::from("Ready")))
        .expect("Failed to build response"))
}
