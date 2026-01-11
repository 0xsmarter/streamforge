use bytes::Bytes;
use http_body_util::Full;
use hyper::{Request, Response, StatusCode};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use tower::Service;

/// A Layer that enforces API Key authentication.
#[derive(Clone)]
pub struct AuthLayer {
    valid_keys: Vec<String>,
}

impl AuthLayer {
    pub fn new(keys: Vec<String>) -> Self {
        Self { valid_keys: keys }
    }
}

impl<S> tower::Layer<S> for AuthLayer {
    type Service = AuthService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        AuthService {
            inner,
            valid_keys: self.valid_keys.clone(),
        }
    }
}

/// The service implementation for checking the `x-api-key` header.
#[derive(Clone)]
pub struct AuthService<S> {
    inner: S,
    valid_keys: Vec<String>,
}

impl<S, ReqBody> Service<Request<ReqBody>> for AuthService<S>
where
    S: Service<Request<ReqBody>, Response = Response<Full<Bytes>>> + Clone + Send + 'static,
    S::Future: Send + 'static,
    ReqBody: Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request<ReqBody>) -> Self::Future {
        let keys = self.valid_keys.clone();
        let mut inner = self.inner.clone();

        Box::pin(async move {
            // Skip auth for health checks
            let path = req.uri().path();
            if path == "/health/live" || path == "/health/ready" {
                return inner.call(req).await;
            }

            let is_authorized = req
                .headers()
                .get("x-api-key")
                .and_then(|v| v.to_str().ok())
                .map(|k| keys.iter().any(|valid| valid == k))
                .unwrap_or(false);

            if is_authorized {
                inner.call(req).await
            } else {
                Ok(Response::builder()
                    .status(StatusCode::UNAUTHORIZED)
                    .body(Full::new(Bytes::from_static(b"Unauthorized")))
                    .unwrap())
            }
        })
    }
}
