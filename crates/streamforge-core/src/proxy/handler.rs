use super::request::transform_request;
use super::response::transform_response;
use super::upstream::UpstreamClient;
use crate::backend::Backend;
use crate::error::CoreError;
use crate::health::circuit_breaker::CircuitBreaker;
use hyper::{Request, Response};
use std::sync::Arc;

/// The core Proxy Logic Service.
pub struct ProxyHandler {
    client: Arc<UpstreamClient>,
    breakers: Arc<parking_lot::RwLock<dashmap::DashMap<String, Arc<CircuitBreaker>>>>,
}

impl ProxyHandler {
    pub fn new(
        breakers: Arc<parking_lot::RwLock<dashmap::DashMap<String, Arc<CircuitBreaker>>>>,
    ) -> Self {
        Self {
            client: Arc::new(UpstreamClient::new()),
            breakers,
        }
    }

    // Handles an incoming request.
    pub async fn handle(
        &self,
        req: Request<hyper::body::Incoming>,
        backend: Arc<Backend>,
        client_ip: std::net::IpAddr,
    ) -> Result<Response<hyper::body::Incoming>, CoreError> {
        // 1. Check Circuit Breaker
        {
            let map = self.breakers.read();
            if let Some(b) = map.get(&backend.id) {
                if !b.value().allow_request() {
                    return Err(CoreError::NoAvailableBackends(
                        "Service Unavailable - Circuit Breaker Open".to_string(),
                    ));
                }
            };
        }

        // 2. Check for Streaming (Websocket)
        if req.headers().contains_key(hyper::header::UPGRADE) {
            // Handle websocket upgrade logic here if needed
        }

        // 3. Transform Request
        let backend_uri = backend
            .address
            .parse()
            .map_err(|e: hyper::http::uri::InvalidUri| CoreError::HttpError(e.to_string()))?;

        let req = transform_request(req, &backend_uri, client_ip)?;

        // 4. Execute Request
        let res = self
            .client
            .get()
            .request(req)
            .await
            .map_err(|e| CoreError::HyperUtil(e.to_string()))?;

        // 5. Record Health
        {
            let map = self.breakers.read();
            if let Some(b) = map.get(&backend.id) {
                if !res.status().is_success() {
                    b.value().record_failure();
                } else {
                    b.value().record_success();
                }
            };
        }

        // 6. Transform Response
        let mut res = res;
        transform_response(&mut res);

        Ok(res)
    }
}
