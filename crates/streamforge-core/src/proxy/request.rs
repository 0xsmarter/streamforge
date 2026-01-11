use http::{header::HeaderValue, uri::Scheme, Uri};
use hyper::Request;
use std::net::IpAddr;

/// Transforms a client request for the upstream server.
pub fn transform_request<B>(
    mut req: Request<B>,
    backend_uri: &Uri,
    client_ip: IpAddr,
) -> Result<Request<B>, hyper::Error> {
    // 1. Extract path and query from the original request
    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("/");

    // 2. Build new URI (builder requires OWNED values)
    let scheme = backend_uri.scheme().cloned().unwrap_or(Scheme::HTTP);

    let authority = backend_uri
        .authority()
        .cloned()
        .expect("backend URI must have an authority");

    let new_uri = Uri::builder()
        .scheme(scheme)
        .authority(authority)
        .path_and_query(path_and_query)
        .build()
        .expect("failed to build backend URI");

    *req.uri_mut() = new_uri;

    // 3. Add proxy headers
    let headers = req.headers_mut();

    headers.insert(
        "x-forwarded-for",
        HeaderValue::from_str(&client_ip.to_string()).unwrap(),
    );
    headers.insert(
        "x-real-ip",
        HeaderValue::from_str(&client_ip.to_string()).unwrap(),
    );
    headers.insert(
        "x-forwarded-proto",
        HeaderValue::from_static("https"), // TLS terminated at LB
    );

    // 4. Remove hop-by-hop headers
    headers.remove("connection");
    headers.remove("keep-alive");
    headers.remove("proxy-authentication");
    headers.remove("proxy-authorization");
    headers.remove("te");
    headers.remove("trailers");
    headers.remove("transfer-encoding");
    headers.remove("upgrade");

    Ok(req)
}
