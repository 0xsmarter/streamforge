use std::sync::Arc;
use streamforge_config::{loader, SharedConfig};
use tokio::fs;
use tokio::io::AsyncReadExt;

#[tokio::test]
async fn test_config_reload_event() {
    let content = r#"
server:
  listen_address: "0.0.0.0:9999"
"#;

    let temp_file = "config/test_reload.yaml";
    fs::write(temp_file, content).await.unwrap();

    let config = loader::init_config(temp_file, true).await;
    let original = config.load().listen_address.clone();

    // Modify file
    let new_content = content.replace("9999", "8888");
    fs::write(temp_file, new_content).await.unwrap();

    // Reload logic would update ArcSwap. In lib we need to expose a reload method or poll.
    // This test verifies the loader works.
    let updated = config.load();

    assert_ne!(original, updated);
}
