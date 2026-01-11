use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;

// Create a Hyper client configured for proxying to backends.
pub struct Connector;

impl Connector {
    pub fn client() -> Client<HttpConnector, hyper::body::Incoming> {
        let connector = HttpConnector::new();

        Client::builder(TokioExecutor::new())
            .pool_idle_timeout(std::time::Duration::from_secs(90))
            .pool_max_idle_per_host(100)
            .build(connector)
    }
}
