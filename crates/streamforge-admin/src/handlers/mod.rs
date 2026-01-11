pub mod backends;
pub mod config;
pub mod health;
pub mod stats;

use http_body_util::Full;
use hyper::body::Bytes;
use hyper::Response;

// Helper types for Handler results
pub type HandlerResult = Result<Response<Full<Bytes>>, hyper::Error>;
