use hyper::body::{Body, Incoming};
use hyper::server::conn::http2;
use hyper::service::Service;
use hyper::{Request, Response};
use hyper_util::rt::{TokioExecutor, TokioIo};
use std::sync::Arc;
use tokio::net::TcpStream;

pub struct Http2;

impl Http2 {
    /// Wraps a TCP stream into a Hyper HTTP/2 server connection.
    pub fn serve_connection<S, B>(stream: TcpStream, svc: Arc<S>) -> tokio::task::JoinHandle<()>
    where
        // Service requirements
        S: Service<Request<Incoming>, Response = Response<B>> + Send + Sync + 'static,

        // Response body requirements
        B: Body + Send + 'static,
        B::Data: Send,
        B::Error: std::error::Error + Send + Sync + 'static,

        // Async requirements
        S::Future: Send + 'static,
        S::Error: std::error::Error + Send + Sync + 'static,
    {
        let io = TokioIo::new(stream);
        let executor = TokioExecutor::new();

        tokio::task::spawn(async move {
            if let Err(e) = http2::Builder::new(executor)
                .serve_connection(io, svc)
                .await
            {
                tracing::error!("HTTP/2 connection error: {}", e);
            }
        })
    }
}
