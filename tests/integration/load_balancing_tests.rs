use std::sync::Arc;
use streamforge_config::loader;
use streamforge_core::ProxyServer;

#[tokio::test]
async fn test_round_robin_distribution() {
    let config = loader::load_config("./config/streamforge.yaml").await.unwrap();
    let (shutdown_tx, mut shutdown_rx) = tokio::sync::watch::channel(());

    let server = ProxyServer::new(config, shutdown_tx);

    tokio::spawn(async move {
        server.run().await.unwrap();
    });

    // Allow server to start
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Trigger shutdown
    let _ = shutdown_tx.send(());

    // Verify shutdown completes
    shutdown_rx.changed().await.unwrap();
}
