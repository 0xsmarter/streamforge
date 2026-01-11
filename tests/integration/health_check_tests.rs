use reqwest::Client;
use std::time::Duration;
use tokio::time::sleep;

#[tokio::test(flavor = "multi_thread")]
async fn test_health_check_upstream() {
    let client = Client::new();
    // Assuming a backend is running at 127.0.0.1:3000 for this test
    let resp = client.get("http://127.0.0.1:3000/health").timeout(Duration::from_secs(5)).await;

    assert!(resp.is_ok(), "Health check should succeed");
    let resp = resp.unwrap();
    assert!(resp.status().is_success());
}
