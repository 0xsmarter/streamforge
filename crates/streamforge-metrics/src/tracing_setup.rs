use tracing_subscriber::{fmt, prelude::*, registry, EnvFilter};

// Initializes the global tracing subscriber
// Configures output format and filtering on environment variables.
pub fn init_tracing(service_name: &str) {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    // Standard console formatting
    let fmt_layer = fmt::layer().with_target(false).with_thread_ids(true);

    let subscriber = registry().with(env_filter).with(fmt_layer);

    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set tracing global subscriber");

    tracing::info!("{}: Tracing initialized", service_name);
}
