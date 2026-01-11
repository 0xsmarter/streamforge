use hyper::{Request, Response};
use std::future::Future;
use std::pin::Pin;
use tower::{Layer, Service};
use tracing::{error, info, info_span, Instrument};
use uuid::Uuid;

/// A Tower Layer that injects request tracing.
#[derive(Clone, Copy)]
pub struct RequestTraceLayer;

impl<S> Layer<S> for RequestTraceLayer {
    type Service = RequestTraceMiddleware<S>;

    fn layer(&self, inner: S) -> Self::Service {
        RequestTraceMiddleware { inner }
    }
}

/// Middleware that injects request IDs and tracing spans.
#[derive(Clone)]
pub struct RequestTraceMiddleware<S> {
    inner: S,
}

impl<S, ReqBody, ResBody> Service<Request<ReqBody>> for RequestTraceMiddleware<S>
where
    S: Service<Request<ReqBody>, Response = Response<ResBody>> + Clone + Send + 'static,
    S::Future: Send + 'static,
    ReqBody: Send + 'static,
    ResBody: Send + 'static,
{
    type Response = Response<ResBody>;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(
        &mut self,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, mut req: Request<ReqBody>) -> Self::Future {
        let request_id = req
            .headers()
            .get("x-request-id")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| Uuid::parse_str(s).ok())
            .unwrap_or_else(Uuid::new_v4);

        req.extensions_mut().insert(RequestId(request_id));

        let span = info_span!(
            "http_request",
            request_id = %request_id,
            method = %req.method(),
            uri = %req.uri(),
        );

        let mut inner = self.inner.clone();

        Box::pin(
            async move {
                let mut response = inner.call(req).await?;

                let headers = response.headers_mut();
                headers
                    .entry("x-request-id")
                    .or_insert_with(|| request_id.to_string().parse().unwrap());

                let status = response.status();

                if status.is_server_error() {
                    error!(%request_id, %status, "Request failed");
                } else if status.is_client_error() {
                    info!(%request_id, %status, "Client error");
                } else {
                    info!(%request_id, %status, "Request completed");
                }

                Ok(response)
            }
            .instrument(span),
        )
    }
}

/// Request ID stored in request extensions.
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, serde::Serialize)]
pub struct RequestId(pub Uuid);

impl std::fmt::Display for RequestId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
