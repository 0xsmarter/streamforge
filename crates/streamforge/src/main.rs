mod cli;

use clap::Parser;
use cli::Cli;
use color_eyre::eyre::Result;
use std::net::SocketAddr;
use std::sync::Arc;
use streamforge_admin::AdminServer;
// use streamforge_config::SharedConfig;
use streamforge_core::ProxyServer;
use streamforge_events::EventBus;
use streamforge_metrics::init_tracing;
use streamforge_ratelimit::DdosGuard;
use streamforge_tls::{init_crypto, TlsAcceptor};
use streamforge_tui::App;
use tracing::{error, info, warn};

#[tokio::main]
async fn main() -> Result<()> {
    // 1. Install Error Handling (Color Eyre for pretty backtraces)
    install_eyre();

    // 2. Parse CLI Arguments
    let args = Cli::parse();

    // 3. Initialize Global Tracing
    // This must be done early to capture startup logs
    init_tracing("streamforge");

    // 4. Load Configuration
    info!("Loading configuration from: {:?}", args.config);
    let config = streamforge_config::init_config(args.config.to_str().unwrap(), true).await?;
    let cfg_snapshot = config.load();

    // 5. Initialize Event Bus
    // The backbone for communication between Core -> TUI -> Admin
    let event_bus = EventBus::default();
    let publisher = event_bus.publisher();

    // 6. Initialize Security & Networking
    init_crypto(); // Required for Rustls 0.23

    let tls_acceptor = if cfg_snapshot
        .tls
        .as_ref()
        .map(|t| t.enabled)
        .unwrap_or(false)
    {
        if let Some(tls_cfg) = &cfg_snapshot.tls {
            let mut manager = streamforge_tls::TlsManager::new();
            // Removed borrow as load_default takes ownership or Clone is cheap for PathBuf
            manager.load_default(tls_cfg.cert_path.clone(), tls_cfg.key_path.clone())?;

            let acceptor = TlsAcceptor::new(Arc::new(manager));
            acceptor.update_config(); // Load certs into acceptor
            Some(acceptor)
        } else {
            None
        }
    } else {
        None
    };

    // 7. Initialize Rate Limiting & DDoS Protection
    // Use defaults from config or hardcoded safe limits
    let max_rps = cfg_snapshot
        .rate_limit
        .as_ref()
        .and_then(|r| r.global.as_ref())
        .map(|r| r.requests_per_second as u32)
        .unwrap_or(10_000);

    let ddos_guard = Arc::new(DdosGuard::new(max_rps, 100));

    // 8. Initialize Metrics
    let metrics_hub = Arc::new(streamforge_metrics::MetricsHub::new(publisher.clone()));

    // 9. Initialize Backend Pool (Shared between Admin and Core)
    // Note: In this architecture, ProxyServer creates its own internal pool.
    // For strict dependency injection, we would pass this pool in.
    // Here we instantiate it for Admin API usage.
    let pool = Arc::new(streamforge_core::backend::pool::BackendPool::new());

    // 10. Start Core Proxy Server
    let proxy_server = ProxyServer::new(
        config.clone(),
        streamforge_core::events::CoreEventPublisher::new(publisher.clone()),
        ddos_guard.clone(),
        tls_acceptor,
    );

    let mut proxy_handle = tokio::spawn(async move {
        if let Err(e) = proxy_server.run().await {
            error!("Proxy Server error: {:?}", e);
        }
    });

    // 11. Start Admin API Server
    let admin_addr: SocketAddr = args.admin_addr.parse()?;
    let admin_server = AdminServer::new(
        config.clone(),
        pool, // Passing pool so Admin can list backends
        metrics_hub.clone(),
        args.api_keys_list(),
    );

    let admin_handle = tokio::spawn(async move {
        if let Err(e) = admin_server.run(admin_addr).await {
            error!("Admin API error: {:?}", e);
        }
    });

    // 12. Start Metrics Dashboard (Prometheus Exporter)
    let metrics_addr: SocketAddr = "127.0.0.1:9090".parse()?;
    let exporter = metrics_hub.exporter();
    let dashboard = streamforge_metrics::MetricsDashboard::new(exporter, metrics_addr);

    tokio::spawn(async move {
        if let Err(e) = dashboard.run().await {
            error!("Metrics Dashboard error: {:?}", e);
        }
    });

    info!("StreamForge is running...");
    info!("  Admin API: http://{}", admin_addr);
    info!("  Metrics:   http://{}", metrics_addr);
    if args.tui {
        info!("  Mode:      Interactive TUI");
    } else {
        info!("  Mode:      Headless (Daemon)");
    }

    // 13. Main Execution Loop
    if args.tui {
        // Interactive Mode: Run TUI
        let event_rx = event_bus.subscriber();
        let mut tui_app = App::new(event_rx.into_inner());
        tui_app.run().await?;
    } else {
        // Headless Mode: Wait for shutdown signals
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                info!("Received SIGINT, initiating graceful shutdown...");
            }
            result = &mut proxy_handle => {
                // Proxy crashed or exited
                warn!("Proxy server task exited: {:?}", result);
            }
        }
    }

    // 14. Graceful Shutdown
    info!("Shutting down...");

    // Wait for tasks to finish (with timeout)
    // In a full implementation, we would use a CancellationToken to signal tasks to stop.
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        let _ = tokio::join!(proxy_handle, admin_handle);
    })
    .await
    .ok();

    info!("Goodbye.");
    Ok(())
}

fn install_eyre() {
    if std::env::var("RUST_BACKTRACE").is_ok() {
        color_eyre::install().expect("Failed to install color-eyre");
    }
}
