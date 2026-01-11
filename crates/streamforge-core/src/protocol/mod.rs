pub mod dash;
pub mod hls;
pub mod http1;
pub mod http2;
pub mod websocket;

pub use dash::{analyze_request as analyze_dash, DashType};
pub use hls::{analyze_request as analyze_hls, HlsType};
