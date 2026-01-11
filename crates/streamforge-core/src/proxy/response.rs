use hyper::body::Incoming;
use hyper::Response;

/// Processes the response from the backend before sending to client.
pub fn transform_response(res: &mut Response<Incoming>) {
    // Clean hop-by-hop headers from the upstream
    let headers = res.headers_mut();
    headers.remove("connection");
    headers.remove("keep-alive");
    headers.remove("transfer-encoding"); // Hyper handles chunking
}
