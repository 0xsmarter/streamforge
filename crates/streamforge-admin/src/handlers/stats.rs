use super::HandlerResult;
use bytes::Bytes;
use http_body_util::Full;
use hyper::Response;
use serde::Serialize;
use streamforge_metrics::MetricsHub;

#[derive(Serialize)]
struct HttpStats {
    requests_total: u64,
    latency_avg_ms: f64,
}

#[derive(Serialize)]
struct StatsResponse {
    http: HttpStats,
}

pub async fn get_stats(metrics_hub: &MetricsHub) -> HandlerResult {
    let req_count = metrics_hub.request.requests_total.get();
    let sample_sum = metrics_hub.request.request_duration.get_sample_sum();
    let sample_count = metrics_hub.request.request_duration.get_sample_count();

    let latency_avg = if sample_count > 0 {
        (sample_sum / sample_count as f64) * 1000.0
    } else {
        0.0
    };

    let body = StatsResponse {
        http: HttpStats {
            requests_total: req_count,
            latency_avg_ms: latency_avg,
        },
    };

    let json = serde_json::to_vec(&body).unwrap();

    Ok(Response::builder()
        .header("content-type", "application/json")
        .body(Full::<Bytes>::from(json))
        .expect("Failed to build response"))
}
