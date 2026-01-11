use crate::protocol::websocket;
use http_body_util::Full;
use hyper::body::Bytes;
use std::net::SocketAddr;

// Handles long-lived connections like Websockets or TCP tunneling.
pub async fn handle_streaming(
    mut req: hyper::Request<hyper::body::Incoming>,
    _client_addr: SocketAddr,
    backend_address: String,
) -> hyper::Result<hyper::Response<Full<Bytes>>> {
    // 1. Validate Upgrade request
    if !websocket::is_websocket_upgrade(req.headers()) {
        return Ok(hyper::Response::builder()
            .status(hyper::StatusCode::BAD_REQUEST)
            .body(Full::new(Bytes::from("Expected Websocket Upgrade")))
            .unwrap());
    }

    // 2. Return 101 Switching Protocols to client
    // We need to spawn a task to handle the tunneling *after* we send the 101 response.
    // Hyper handles this via `on_upgrade`.
    let backend_addr = backend_address.clone();

    // Get the upgrade headers from the request before moving it
    let upgrade_header = req
        .headers()
        .get(hyper::header::UPGRADE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("websocket")
        .to_string();

    let sec_websocket_key = req
        .headers()
        .get(hyper::header::SEC_WEBSOCKET_KEY)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let sec_websocket_protocol = req
        .headers()
        .get(hyper::header::SEC_WEBSOCKET_PROTOCOL)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    // Schedule the upgraded handler
    tokio::task::spawn(async move {
        match hyper::upgrade::on(&mut req).await {
            Ok(upgraded) => {
                if let Err(e) = websocket::proxy_websocket(upgraded, &backend_addr).await {
                    tracing::error!("Websocket proxy error: {}", e);
                }
            }
            Err(e) => tracing::error!("Upgrade error: {}", e),
        }
    });

    // Build and return the 101 response
    let mut response = hyper::Response::builder()
        .status(hyper::StatusCode::SWITCHING_PROTOCOLS)
        .header(hyper::header::UPGRADE, upgrade_header)
        .header(hyper::header::CONNECTION, "upgrade")
        .body(Full::new(Bytes::new()))
        .unwrap();

    // Add WebSocket-specific headers
    if let Some(key) = sec_websocket_key {
        // Calculate the Sec-WebSocket-Accept value
        use base64::{engine::general_purpose, Engine as _};
        use sha1::{Digest, Sha1};

        let mut hasher = Sha1::new();
        hasher.update(key.as_bytes());
        hasher.update(b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
        let accept = general_purpose::STANDARD.encode(hasher.finalize());

        response
            .headers_mut()
            .insert(hyper::header::SEC_WEBSOCKET_ACCEPT, accept.parse().unwrap());
    }

    if let Some(protocol) = sec_websocket_protocol {
        response.headers_mut().insert(
            hyper::header::SEC_WEBSOCKET_PROTOCOL,
            protocol.parse().unwrap(),
        );
    }

    Ok(response)
}
