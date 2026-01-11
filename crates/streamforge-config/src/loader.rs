use crate::{types::Config, Error};
use std::path::Path;

/// Loads configuration from a file (YAML)
pub async fn load_config<P>(path: P) -> Result<Config, Error>
where
    P: AsRef<Path>,
{
    let path: &Path = path.as_ref();

    tracing::info!("Loading configuration from: {:?}", path);

    // Read file asynchronously (config files are small)
    let content: String = tokio::fs::read_to_string(path).await?;

    let config: Config = serde_yaml::from_str(&content)?;
    Ok(config)
}
