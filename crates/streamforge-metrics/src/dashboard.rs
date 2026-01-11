use crate::prometheus::PrometheusExporter;
use http_body_util::Full;
use hyper::{body::Bytes, Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::{error, info};

/// The Metrics Dashboard Server.
/// Runs a lightweight HTTP server on a seperate thread/port to expose metrics
/// without interfering with the main load balancer traffic
pub struct MetricsDashboard {
    exporter: Arc<PrometheusExporter>,
    listen_addr: SocketAddr,
}

impl MetricsDashboard {
    pub fn new(exporter: PrometheusExporter, listen_addr: SocketAddr) -> Self {
        Self {
            exporter: Arc::new(exporter),
            listen_addr,
        }
    }

    // Spawns the dashboard server loop.
    pub async fn run(self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let listener = TcpListener::bind(self.listen_addr).await?;
        info!("Metrics dashboard listening on http://{}", self.listen_addr);

        let exporter = self.exporter;

        // We spawn a task specifically for this to keep it isolated
        tokio::task::spawn(async move {
            loop {
                let (stream, _) = listener.accept().await.expect("Accept failed");
                let io = TokioIo::new(stream);
                let exporter = exporter.clone();

                // Spawn a task per connection
                tokio::task::spawn(async move {
                    let service = hyper::service::service_fn(move |req| {
                        let exporter = exporter.clone();
                        async move { route_metrics(req, exporter).await }
                    });

                    if let Err(err) = hyper::server::conn::http1::Builder::new()
                        .serve_connection(io, service)
                        .await
                    {
                        error!("Dashboard connection error: {}", err);
                    }
                });
            }
        });

        Ok(())
    }
}

/// Routes the incoming request to the correct handler.
async fn route_metrics(
    req: Request<hyper::body::Incoming>,
    exporter: Arc<PrometheusExporter>,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let method = req.method();
    let uri = req.uri();

    // Route matching
    match (method, uri.path()) {
        (&Method::GET, "/metrics") => {
            let prom_data = exporter.export();
            Ok(Response::builder()
                .status(StatusCode::OK)
                .header("Content-Type", "text/plain; version=0.0.4")
                .body(Full::new(Bytes::from(prom_data)))
                .unwrap())
        }
        (&Method::GET, "/health") => {
            // Basic health check for the dashboard service itself
            Ok(Response::builder()
                .status(StatusCode::OK)
                .body(Full::new(Bytes::from("OK")))
                .unwrap())
        }
        _ => {
            // 404 for unknown paths
            let body = r#"
                <!doctype html>
                <html>
                    <head>
                        <title>StreamForge Metrics</title>
                        <style>
                            body {
                                font-family: sans-serif;
                                padding: 20px;
                            }
                            h1 {
                                color: #e67e22;
                            }
                            .endpoint {
                                margin-bottom: 10px;
                            }
                            code {
                                background: #f4f4f4;
                                padding: 2px 5px;
                                border-radius: 3px;
                            }
                        </style>
                    </head>
                    <body>
                        <h1>StreamForge Metrics Dashboard</h1>
                        <div class="endpoint">
                            <strong>Prometheus Metrics:</strong>
                            <a href="/metrics"><code>GET /metrics</code></a>
                        </div>
                        <div class="endpoint">
                            <strong>Health Check:</strong>
                            <a href="/health"><code>GET /health</code></a>
                        </div>
                    </body>
                </html>
            "#;
            Ok(Response::builder()
                .status(StatusCode::NOT_FOUND)
                .header("Content-Type", "text/html")
                .body(Full::new(Bytes::from(body)))
                .unwrap())
        }
    }
}
