use super::circuit_breaker::{CircuitBreaker, CircuitState};
use super::http_check::http_check;
use super::tcp_check::tcp_check;
use crate::backend::pool::BackendPool;
use crate::events::CoreEventPublisher;
use dashmap::DashMap;
use std::sync::Arc;
use streamforge_config::Config;
use tokio::time::Duration;
use tracing::{info, warn};

pub struct HealthChecker {
    pool: Arc<BackendPool>,
    publisher: CoreEventPublisher,
    breakers: DashMap<String, Arc<CircuitBreaker>>,
    config: Config, // snapshot
}

impl HealthChecker {
    pub fn new(pool: Arc<BackendPool>, publisher: CoreEventPublisher, config: Config) -> Self {
        Self {
            pool,
            publisher,
            breakers: DashMap::new(),
            config,
        }
    }

    /// Starts the periodic health-check loop.
    pub fn start(self: Arc<Self>) {
        tokio::spawn(async move {
            let mut interval =
                tokio::time::interval(Duration::from_secs(self.config.health_check.interval_secs));

            loop {
                interval.tick().await;
                self.clone().check_all_backends().await;
            }
        });
    }

    async fn check_all_backends(self: Arc<Self>) {
        let backends = self.pool.get_all_healthy();

        for backend in backends {
            let checker = self.clone();
            let backend_id = backend.id.clone();
            let backend_address = backend.address.clone();
            let breaker = checker.get_breaker(&backend_id);

            tokio::spawn(async move {
                // Jitter to avoid thundering herd
                let jitter = rand::random::<u64>() % 1000;
                tokio::time::sleep(Duration::from_millis(jitter)).await;

                if !breaker.allow_request() {
                    return;
                }

                let is_healthy = checker.perform_check(&backend_address).await;

                if is_healthy {
                    breaker.record_success();

                    if !backend.is_healthy() {
                        info!("Backend {} is back online", backend_id);
                        checker.publisher.backend_health_changed(
                            &backend_id,
                            streamforge_events::BackendStatus::Healthy,
                        );
                    }
                } else {
                    breaker.record_failure();

                    if breaker.state() != CircuitState::Closed {
                        warn!("Backend {} marked unhealthy", backend_id);
                        checker.publisher.backend_health_changed(
                            &backend_id,
                            streamforge_events::BackendStatus::Unhealthy,
                        );
                    }
                }
            });
        }
    }

    fn get_breaker(&self, id: &str) -> Arc<CircuitBreaker> {
        self.breakers
            .entry(id.to_string())
            .or_insert_with(|| {
                Arc::new(CircuitBreaker::new(
                    super::circuit_breaker::BreakerThresholds {
                        failure_threshold: self.config.health_check.unhealthy_threshold as usize,
                        success_threshold: self.config.health_check.healthy_threshold as usize,
                        timeout: Duration::from_secs(
                            self.config.health_check.passive_checks.eject_duration_secs,
                        ),
                    },
                ))
            })
            .clone()
    }

    async fn perform_check(&self, address: &str) -> bool {
        let timeout = Duration::from_secs(self.config.health_check.timeout_secs);

        // HTTP health check
        if address.starts_with("http") {
            if http_check(&format!("{}/healthy", address), timeout)
                .await
                .is_ok()
            {
                return true;
            }
        }

        // TCP fallback
        let cleaned = address.replace("http://", "").replace("https://", "");

        let addr = cleaned.split('/').next().unwrap_or(&cleaned);

        tcp_check(addr, timeout).await.is_ok()
    }
}

/// Helper trait to expose circuit state
pub trait CircuitBreakerEx {
    fn state(&self) -> CircuitState;
}

impl CircuitBreakerEx for CircuitBreaker {
    fn state(&self) -> CircuitState {
        self.current_state()
    }
}
