use criterion::{black_box, Bencher};
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio::time::{timeout, Duration};

// Simple bench to measure the overhead of acquiring/releasing a connection "token"
pub fn bench_acquire_release(b: &mut criterion::Criterion) {
    let mut group = b.benchmark_group("connection_pool");

    group.bench_function("fast_path", |b| {
        b.iter(|| {
            // Simulate atomic fetch_add and fetch_sub
            let counter = black_box(std::sync::atomic::AtomicUsize::new(1000));
            counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            counter.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
        });
    });
}
