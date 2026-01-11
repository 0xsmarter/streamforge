use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::sync::Arc;
use streamforge_config::loader;
use streamforge_config::Algorithm;
use streamforge_core::backend::Backend;
use streamforge_core::balancer::least_connections::LeastConnections;
use streamforge_core::balancer::power_of_two_choices::PowerOfTwoChoices;
use streamforge_core::balancer::round_robin::RoundRobin;

// Mock backend registry setup
fn setup_backend_registry(count: usize) -> streamforge_config::BackendRegistry {
    let config = streamforge_config::Config {
        load_balancer: streamforge_config::LoadBalancerConfig {
            strategy: Algorithm::Random, // Doesn't matter much for registry mock
        },
        backends: (0..count)
            .map(|i| streamforge_config::Backend {
                id: format!("backend-{}", i),
                address: format!("http://127.0.0.1:300{}", i),
                weight: 100,
                enabled: true,
                health_check: None,
            })
            .collect(),
    };
    Arc::new(streamforge_config::BackendRegistry::new(config))
}

pub fn bench_round_robin(c: &mut Criterion) {
    let registry = setup_backend_registry(10);
    let mut algo = RoundRobin::new(registry.clone());

    c.bench_function("RoundRobin::select", |b| {
        b.iter(|| {
            let _ = black_box(algo.select(None));
        });
    });
}

pub fn bench_least_connections(c: &mut Criterion) {
    let registry = setup_backend_registry(10);
    let mut algo = LeastConnections::new(registry.clone());

    c.bench_function("LeastConnections::select", |b| {
        b.iter(|| {
            let _ = black_box(algo.select(None));
        });
    });
}

pub fn bench_power_of_two(c: &mut Criterion) {
    let registry = setup_backend_registry(10);
    let mut algo = PowerOfTwoChoices::new(registry.clone());

    c.bench_function("PowerOfTwoChoices::select", |b| {
        b.iter(|| {
            let _ = black_box(algo.select(None));
        });
    });
}

criterion_group!(
    load_balancing,
    bench_round_robin,
    bench_least_connections,
    bench_power_of_two
);

criterion_main!(load_balancing);
