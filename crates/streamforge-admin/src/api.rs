use http_body_util::Full;
use hyper::server::conn::http1;
use hyper::{body::Bytes, Method, Request, Response};
use hyper_util::rt::TokioIo;
use std::net::SocketAddr;
use std::sync::Arc;
use streamforge_config::SharedConfig;
use streamforge_core::backend::pool::BackendPool;
use streamforge_metrics::MetricsHub;

use crate::handlers::*;

pub struct AdminServer {
    config: SharedConfig,
    pool: Arc<BackendPool>,
    metrics: Arc<MetricsHub>,
    _api_keys: Vec<String>,
}

impl AdminServer {
    pub fn new(
        config: SharedConfig,
        pool: Arc<BackendPool>,
        metrics: Arc<MetricsHub>,
        api_keys: Vec<String>,
    ) -> Self {
        Self {
            config,
            pool,
            metrics,
            _api_keys: api_keys,
        }
    }

    pub async fn run(self, addr: SocketAddr) -> Result<(), Box<dyn std::error::Error>> {
        let listener = tokio::net::TcpListener::bind(addr).await?;
        println!("Admin API listening on http://{}", addr);

        let server = Arc::new(self);

        loop {
            let (stream, _) = listener.accept().await?;
            let io = TokioIo::new(stream);
            let server = Arc::clone(&server);

            tokio::task::spawn(async move {
                let service = hyper::service::service_fn(move |req| {
                    let server = Arc::clone(&server);
                    async move { server.router(req).await }
                });

                if let Err(err) = http1::Builder::new().serve_connection(io, service).await {
                    eprintln!("Admin connection error: {}", err);
                }
            });
        }
    }

    async fn router(
        &self,
        req: Request<hyper::body::Incoming>,
    ) -> Result<Response<Full<Bytes>>, hyper::Error> {
        let method = req.method();
        let uri = req.uri().path();

        match (method, uri) {
            // Health
            (&Method::GET, "/health/live") => health::liveness(req).await,
            (&Method::GET, "/health/ready") => health::readiness(req).await,

            // Stats
            (&Method::GET, "/api/v1/stats") => stats::get_stats(&self.metrics).await,

            // Backends
            (&Method::GET, "/api/v1/backends") => {
                backends::list_backends(req, Arc::clone(&self.pool)).await
            }

            // Config
            (&Method::GET, "/api/v1/config") => config::get_config(req, self.config.clone()).await,
            (&Method::POST, "/api/v1/config/reload") => {
                config::reload_config(req, self.config.clone()).await
            }

            // Landing Page
            (&Method::GET, "/") => {
                let html = r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>StreamForge Admin</title>
    <style>
        body { font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif; background-color: #1a1b26; color: #a9b1d6; margin: 0; padding: 0; display: flex; justify-content: center; align-items: center; height: 100vh; }
        .container { background-color: #24283b; padding: 2rem; border-radius: 12px; box-shadow: 0 4px 6px rgba(0, 0, 0, 0.3); max-width: 600px; width: 100%; border: 1px solid #414868; }
        h1 { color: #7aa2f7; margin-top: 0; border-bottom: 2px solid #7aa2f7; padding-bottom: 0.5rem; }
        p { line-height: 1.6; }
        ul { list-style: none; padding: 0; }
        li { margin: 10px 0; }
        a { display: block; background-color: #414868; color: #c0caf5; text-decoration: none; padding: 12px; border-radius: 6px; transition: background-color 0.2s; font-weight: bold; }
        a:hover { background-color: #565f89; color: #fff; }
        .footer { margin-top: 2rem; font-size: 0.8rem; text-align: center; color: #565f89; }
    </style>
</head>
<body>
    <div class="container">
        <h1>StreamForge Admin</h1>
        <p>Welcome to the StreamForge Administration Interface. The system is running and operational.</p>
        
        <h2>Available Endpoints</h2>
        <ul>
            <li><a href="/health/live">🏥 Liveness Check</a></li>
            <li><a href="/health/ready">✅ Readiness Check</a></li>
            <li><a href="/api/v1/stats">📊 System Statistics</a></li>
            <li><a href="/api/v1/backends">🔌 Backend Servers</a></li>
            <li><a href="/api/v1/config">⚙️ Current Configuration</a></li>
        </ul>

        <div class="footer">
            StreamForge High-Performance Load Balancer
        </div>
    </div>
</body>
</html>
"#;
                Ok(Response::builder()
                    .status(200)
                    .header("Content-Type", "text/html")
                    .body(Full::new(Bytes::from(html)))
                    .expect("Failed to build response"))
            }

            _ => Ok(Response::builder()
                .status(404)
                .body(Full::new(Bytes::from("Not Found")))
                .expect("Failed to build 404 response")),
        }
    }
}
