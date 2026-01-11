use hyper::upgrade::Upgraded;
use hyper::HeaderMap;
use hyper_util::rt::TokioIo;
use std::error::Error;
use tokio::io::copy_bidirectional;
use tokio::net::TcpStream;

/// Checks if the request is a WebSocket Upgrade.
pub fn is_websocket_upgrade(headers: &HeaderMap) -> bool {
    headers
        .get(hyper::header::UPGRADE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.eq_ignore_ascii_case("websocket"))
        .unwrap_or(false)
}

/// Proxies a WebSocket connection after HTTP upgrade.
pub async fn proxy_websocket(
    upgraded_client: Upgraded,
    backend_addr: &str,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    // Connect to backend WebSocket server
    let backend_stream = TcpStream::connect(backend_addr).await?;

    // Wrap ONLY the Hyper side
    let mut client = TokioIo::new(upgraded_client);

    // TcpStream already implements AsyncRead + AsyncWrite
    let mut backend = backend_stream;

    // Bidirectional tunneling
    copy_bidirectional(&mut client, &mut backend).await?;

    Ok(())
}
