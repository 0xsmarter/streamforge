use hyper::StatusCode;
use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    #[error("HTTP error: {0}")]
    HttpError(String),

    #[error("Hyper error: {0}")]
    Hyper(#[from] hyper::Error),

    #[error("Hyper util error: {0}")]
    HyperUtil(String),

    #[error("No backends available: {0}")]
    NoAvailableBackends(String),

    #[error("Backend {0} is unhealthy")]
    BackendUnhealthy(String),

    #[error("Rate limit exceeded")]
    RateLimitExceeded,

    #[error("Connection limit exceeded")]
    ConnectionLimitExceeded,

    #[error("Config error: {0}")]
    Config(String),

    #[error("Upstream timeout")]
    UpstreamTimeout,
}

impl From<http::Error> for CoreError {
    fn from(err: http::Error) -> Self {
        CoreError::HttpError(err.to_string())
    }
}

impl From<hyper_util::client::legacy::Error> for CoreError {
    fn from(err: hyper_util::client::legacy::Error) -> Self {
        CoreError::HyperUtil(err.to_string())
    }
}

impl CoreError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            CoreError::NoAvailableBackends(_) => StatusCode::SERVICE_UNAVAILABLE,
            CoreError::BackendUnhealthy(_) => StatusCode::SERVICE_UNAVAILABLE,
            CoreError::RateLimitExceeded => StatusCode::TOO_MANY_REQUESTS,
            CoreError::ConnectionLimitExceeded => StatusCode::SERVICE_UNAVAILABLE,
            CoreError::UpstreamTimeout => StatusCode::GATEWAY_TIMEOUT,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}
