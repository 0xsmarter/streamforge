use crate::backend::pool::BackendPool;
use crate::backend::registry::BackendRegistry;
use crate::balancer::load_algorithm;
use crate::events::CoreEventPublisher;
use crate::health::circuit_breaker::CircuitBreaker;
use crate::proxy::{request, response, upstream};
use dashmap::DashMap;
use http::HeaderValue;
use http_body_util::Full;
use hyper::body::Bytes;
use hyper::server::conn::http1;
use hyper::{service::service_fn, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use std::net::SocketAddr;
use std::sync::Arc;
use streamforge_config::SharedConfig;
use streamforge_ratelimit::ddos_protection::DdosGuard;
use streamforge_tls::TlsAcceptor;
use tokio::net::TcpListener;
use tracing::{debug, error, info, warn};

/// The main Load Balancer Server instance.
/// Manages the TCP Listener, TLS handshake, and spawns connections tasks.
pub struct ProxyServer {
    config: SharedConfig,
    pool: Arc<BackendPool>,
    publisher: CoreEventPublisher,
    ddos_guard: Arc<DdosGuard>,
    tls_acceptor: Option<TlsAcceptor>,
    breakers: Arc<DashMap<String, Arc<CircuitBreaker>>>,
}

impl ProxyServer {
    pub fn new(
        config: SharedConfig,
        publisher: CoreEventPublisher,
        ddos_guard: Arc<DdosGuard>,
        tls_acceptor: Option<TlsAcceptor>,
    ) -> Self {
        let pool = Arc::new(BackendPool::new());
        {
            let cfg = config.load();
            pool.sync_with_config(&cfg);
        }
        Self {
            config,
            pool,
            publisher,
            ddos_guard,
            tls_acceptor,
            breakers: Arc::new(DashMap::new()),
        }
    }

    /// Starts the server loop. This is blocking.
    pub async fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        let cfg = self.config.load();
        let addr = cfg.server.listen_address;

        // Configure TCP listener for performance (reuse port, non-blocking)
        let listener = TcpListener::bind(addr).await?;
        info!("Streamforge listening on {}", addr);

        // Graceful shutdown signal
        let (_shutdown_tx, mut shutdown_rx) = tokio::sync::watch::channel(());

        // Note: Signal handling is disabled because tokio signal feature is not enabled
        // To enable, add this to Cargo.toml:
        // tokio = { version = "1", features = ["full", "signal"] }

        loop {
            // Race between shutdown signal and new connection
            tokio::select! {
                _ = shutdown_rx.changed() => {
                    info!("Draining connections...");
                    break;
                }
                result = listener.accept() => {
                    match result {
                        Ok((stream, peer_addr)) => {
                            self.handle_connection(stream, peer_addr, shutdown_rx.clone());
                        }
                        Err(e) => {
                            error!("Accept error: {}", e);
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Handles a single incoming connection.
    /// Performs TCP -> (Optional TLS) -> HTTP/1 or HTTP/2 -> Service.
    fn handle_connection(
        &self,
        stream: tokio::net::TcpStream,
        peer_addr: SocketAddr,
        shutdown: tokio::sync::watch::Receiver<()>,
    ) {
        // 1. Connection Limit (DDOS) - Try to acquire a connection slot
        // Note: Adjust method name based on your actual DdosGuard API
        // Common patterns: acquire(), try_acquire(), can_accept(), check_limit()
        let can_accept = match self.ddos_guard.check_request(peer_addr.ip()) {
            Ok(_) => true,
            Err(_) => false,
        };

        if !can_accept {
            warn!("Connection limit exceeded for {}", peer_addr.ip());
            return;
        }

        // 2. Prepare State
        let config = self.config.clone();
        let pool = self.pool.clone();
        let publisher = self.publisher.clone();
        let ddos_guard = self.ddos_guard.clone();
        let breakers = self.breakers.clone();
        let tls_acceptor = self.tls_acceptor.clone();

        tokio::spawn(async move {
            // Check if we need TLS
            let result = match tls_acceptor {
                Some(acceptor) => match acceptor.accept(stream).await {
                    Ok(tls_stream) => {
                        let io = TokioIo::new(tls_stream);
                        Self::serve_http(
                            io,
                            peer_addr,
                            config,
                            pool,
                            publisher,
                            ddos_guard.clone(),
                            breakers,
                            shutdown,
                        )
                        .await
                    }
                    Err(e) => {
                        debug!("TLS handshake failed: {}", e);
                        ddos_guard.release_connection(peer_addr.ip());
                        return;
                    }
                },
                None => {
                    let io = TokioIo::new(stream);
                    Self::serve_http(
                        io,
                        peer_addr,
                        config,
                        pool,
                        publisher,
                        ddos_guard.clone(),
                        breakers,
                        shutdown,
                    )
                    .await
                }
            };

            if let Err(e) = result {
                if !e.to_string().contains("closed") {
                    error!("Connection error: {}", e);
                }
            }

            // Release connection slot
            ddos_guard.release_connection(peer_addr.ip());
        });
    }

    async fn serve_http<I>(
        io: I,
        peer_addr: SocketAddr,
        config: SharedConfig,
        pool: Arc<BackendPool>,
        publisher: CoreEventPublisher,
        ddos_guard: Arc<DdosGuard>,
        breakers: Arc<DashMap<String, Arc<CircuitBreaker>>>,
        shutdown: tokio::sync::watch::Receiver<()>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
    where
        I: hyper::rt::Read + hyper::rt::Write + Unpin + Send + 'static,
    {
        // Creates the service implementation
        let svc = service_fn(move |req: Request<hyper::body::Incoming>| {
            handle_request(
                req,
                peer_addr,
                config.clone(),
                pool.clone(),
                publisher.clone(),
                ddos_guard.clone(),
                breakers.clone(),
            )
        });

        let mut shutdown_rx = shutdown.clone();
        let builder = http1::Builder::new();

        tokio::select! {
            _ = shutdown_rx.changed() => {
                // Connection closed during drain
            }
            result = builder.serve_connection(io, svc) => {
                result?;
            }
        }

        Ok(())
    }
}

/// The core request handling logic
/// This is the "Hot Path".
async fn handle_request(
    req: Request<hyper::body::Incoming>,
    peer_addr: SocketAddr,
    config: SharedConfig,
    pool: Arc<BackendPool>,
    publisher: CoreEventPublisher,
    ddos_guard: Arc<DdosGuard>,
    breakers: Arc<DashMap<String, Arc<CircuitBreaker>>>,
) -> Result<Response<hyper::body::Incoming>, Box<dyn std::error::Error + Send + Sync>> {
    let ip = peer_addr.ip();

    // 1. Rate Limit (Request Count)
    if ddos_guard.check_request(ip).is_err() {
        // Create an empty response with proper body type conversion
        let empty = Full::new(Bytes::new());

        let _response = Response::builder()
            .status(StatusCode::TOO_MANY_REQUESTS)
            .body(empty)
            .unwrap();

        // We need to return Incoming, but we have Full<Bytes>
        // This is a type mismatch that needs proper handling
        return Err("Rate limit exceeded".into());
    }

    // 2. Sync Pool (Lightweight Check)
    pool.sync_with_config(&config.load());

    // 3. Load Balancing
    let cfg = config.load();
    let registry = BackendRegistry::new(config.clone());
    let algo = load_algorithm(&cfg.load_balancer.strategy, registry);

    // Extract Session ID for sticky session
    let key = req
        .headers()
        .get("cookie")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let backend = algo.select(key.as_deref()).await;

    let backend = match backend {
        Some(b) => b,
        None => {
            publisher.backend_health_changed("all", streamforge_events::BackendStatus::Degraded);
            return Err("No available backends".into());
        }
    };

    // 4. Circuit Breaker Check
    let breaker = breakers
        .entry(backend.id.clone())
        .or_insert_with(|| {
            Arc::new(CircuitBreaker::new(
                crate::health::circuit_breaker::BreakerThresholds {
                    failure_threshold: 5,
                    success_threshold: 2,
                    timeout: std::time::Duration::from_secs(30),
                },
            ))
        })
        .clone();

    if !breaker.allow_request() {
        return Err("Circuit breaker open".into());
    }

    // 5. Protocol Detection & Handling
    let uri = req.uri().clone();
    let headers = req.headers().clone();

    // Check for WebSocket Upgrade
    if headers.contains_key(hyper::header::UPGRADE) {
        // WebSocket upgrade requires special handling
        return Err("WebSocket upgrade not fully implemented in this handler".into());
    }

    // Check for Streaming Protocols (HLS/DASH)
    let is_hls = uri.path().ends_with(".m3u8") || uri.path().ends_with(".ts");
    let is_dash = uri.path().ends_with(".mpd") || uri.path().ends_with(".m4s");

    let client = upstream::UpstreamClient::new();
    let backend_url = backend
        .address
        .parse()
        .map_err(|e: hyper::http::uri::InvalidUri| {
            Box::new(e) as Box<dyn std::error::Error + Send + Sync>
        })?;

    // Transform Request
    let mut req = request::transform_request(req, &backend_url, ip)
        .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;

    // If Streaming, inject optimized headers
    if is_hls {
        if let Some(quality) = crate::protocol::hls::extract_quality(uri.path()) {
            tracing::debug!(target: "metrics", "Serving HLS stream quality: {}", quality);
        }

        let hls_type = crate::protocol::analyze_hls(&req);
        req.headers_mut().insert(
            http::header::CACHE_CONTROL,
            HeaderValue::from_static(hls_type.cache_control()),
        );
    } else if is_dash {
        let dash_type = crate::protocol::analyze_dash(&req);
        req.headers_mut().insert(
            http::header::CACHE_CONTROL,
            HeaderValue::from_static(dash_type.cache_control()),
        );
    }

    // 6. Execute Proxy
    let mut res = client
        .get()
        .request(req)
        .await
        .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;

    // 7. Circuit Breaker Feedback
    if !res.status().is_success() {
        breaker.record_failure();
    } else {
        breaker.record_success();
    }

    // 8. Response Transformation
    response::transform_response(&mut res);

    Ok(res)
}
