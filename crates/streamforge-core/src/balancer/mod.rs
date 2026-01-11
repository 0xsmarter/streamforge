pub mod algorithm;
pub mod consistent_hash;
pub mod ip_hash;
pub mod least_connections;
pub mod round_robin;
pub mod sticky_session;
pub mod weighted_round_robin;

use crate::backend::registry::BackendRegistry;
pub use algorithm::Algorithm;

/// Loads and constructs the algorithm from the configuration enum.
pub fn load_algorithm(
    config: &streamforge_config::Algorithm,
    registry: BackendRegistry,
) -> Box<dyn Algorithm + Send + Sync> {
    match config {
        streamforge_config::Algorithm::RoundRobin => {
            Box::new(round_robin::RoundRobin::new(registry))
        }
        streamforge_config::Algorithm::LeastConnections => {
            Box::new(least_connections::LeastConnections::new(registry))
        }
        streamforge_config::Algorithm::WeightedRoundRobin => {
            Box::new(weighted_round_robin::WeightedRoundRobin::new())
        }

        streamforge_config::Algorithm::ConsistentHash => {
            Box::new(consistent_hash::ConsistentHash::new(registry))
        }

        streamforge_config::Algorithm::IpHash => Box::new(ip_hash::IpHash::new(registry)),

        streamforge_config::Algorithm::Random => {
            // Radom is often a degenerate case of RoundRobin or just for testing
            Box::new(round_robin::RoundRobin::new(registry))
        }
    }
}
