use std::time::Duration;
use tokio::net::TcpStream;

/// Checks if a TCP port is reachable
pub async fn tcp_check(address: &str, timeout: Duration) -> Result<(), Box<dyn std::error::Error>> {
    match tokio::time::timeout(timeout, TcpStream::connect(address)).await {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(e)) => Err(e.into()),
        Err(_) => Err("Timeout".into()),
    }
}
