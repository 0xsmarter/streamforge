use hyper::body::{Body, Incoming};
use hyper::server::conn::http1;
use hyper::service::Service;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use std::sync::Arc;
use tokio::net::TcpStream;

pub struct Http1;

impl Http1 {
    /// Wraps a TCP stream into a Hyper HTTP/1.1 server connection.
    pub fn serve_connection<S, B>(stream: TcpStream, svc: Arc<S>) -> tokio::task::JoinHandle<()>
    where
        // Service must accept Incoming requests
        S: Service<Request<Incoming>, Response = Response<B>> + Send + Sync + 'static,

        // Hyper body requirements
        B: Body + Send + 'static,
        B::Data: Send,
        B::Error: std::error::Error + Send + Sync + 'static,

        // Async requirements
        S::Future: Send + 'static,
        S::Error: std::error::Error + Send + Sync + 'static,
    {
        let io = TokioIo::new(stream);

        tokio::task::spawn(async move {
            if let Err(e) = http1::Builder::new()
                .preserve_header_case(true)
                .title_case_headers(true)
                .serve_connection(io, svc)
                .await
            {
                tracing::error!("HTTP/1.1 connection error: {}", e);
            }
        })
    }
}
