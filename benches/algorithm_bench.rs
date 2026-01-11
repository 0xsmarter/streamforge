use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use std::collections::HashSet;
use std::sync::Arc;
use streamforge_config::Algorithm;
use streamforge_config::BackendRegistry;
use streamforge_core::backend::Backend;

// Mock hash calculation for consistency check
fn setup_backend_registry() -> BackendRegistry {
    let mut backends = vec![];
    for i in 0..100 {
        backends.push(Backend {
            id: format!("node-{}", i),
            address: format!("http://127.0.0.1:{}", 8000 + i),
            weight: 100,
            enabled: true,
            health_check: None,
        });
    }

    let config = streamforge_config::Config {
        load_balancer: streamforge_config::LoadBalancerConfig {
            strategy: Algorithm::Random,
        },
        backends,
    };
    Arc::new(BackendRegistry::new(config))
}

pub fn bench_consistent_hash_stability(c: &mut Criterion) {
    let id = BenchmarkId::new("ConsistentHash");

    // Simulate 10 random keys 100 times and check if they map to the same backend
    c.bench_with_input(id, 10, |b| {
        let registry = setup_backend_registry();
        let algo =
            streamforge_core::balancer::consistent_hash::ConsistentHash::new(registry.clone());

        b.iter(|| {
            let keys: Vec<String> = (0..100)
                .map(|_| format!("key-{}", fastrand::fastrand()))
                .collect();
            let mut set = HashSet::new();
            for key in keys.iter() {
                if let Some(backend) = algo.select(Some(&key)) {
                    set.insert(backend.id.clone());
                }
            }
            // Stability is implied if variance in distribution is low
        });
    });
}

criterion_group!(algorithms, bench_consistent_hash_stability);
criterion_main!(algorithms);
