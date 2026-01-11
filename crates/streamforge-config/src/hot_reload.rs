use crate::{load_config, validate_config, Error, SharedConfig};
use notify::{Event, EventKind, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::sleep;
use tracing::{error, info, warn};

/// Handles watching the configuration file and updating the SharedConfig atomically.
pub struct ConfigWatcher {
    path: PathBuf,
    shared: SharedConfig,
}

impl ConfigWatcher {
    pub fn new(path: String, shared: SharedConfig) -> Self {
        Self {
            path: PathBuf::from(path),
            shared,
        }
    }

    /// Starts the file watcher loop.
    /// This function is async and should be spawned.
    pub async fn run(self) -> Result<(), Error> {
        let (tx, mut rx) = tokio::sync::mpsc::channel::<()>(1);
        let path_clone = self.path.clone();

        // Spawn blocking filesystem watcher
        tokio::task::spawn_blocking(move || {
            let mut watcher =
                notify::recommended_watcher(move |res: Result<Event, notify::Error>| match res {
                    Ok(event) => {
                        if matches!(
                            event.kind,
                            EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
                        ) {
                            let _ = tx.blocking_send(());
                        }
                    }
                    Err(e) => error!("Watch error: {:?}", e),
                })
                .expect("Failed to create file watcher");

            watcher
                .watch(&path_clone, RecursiveMode::NonRecursive)
                .expect("Failed to watch config file");

            // Keep the watcher thread alive forever
            loop {
                std::thread::park();
            }
        });

        info!("Config watcher initialized for {:?}", self.path);

        while rx.recv().await.is_some() {
            // Debounce rapid filesystem events
            sleep(Duration::from_millis(200)).await;

            // Drain remaining events
            while rx.try_recv().is_ok() {}

            info!("Configuration change detected. Reloading...");

            if let Err(e) = self.reload().await {
                error!("Failed to reload configuration: {}", e);
                warn!("Continuing with previous configuration");
            }
        }

        Ok(())
    }

    async fn reload(&self) -> Result<(), Error> {
        match load_config(&self.path).await {
            Ok(new_config) => {
                if let Err(e) = validate_config(&new_config) {
                    return Err(Error::Validation(format!("Invalid new config: {}", e)));
                }

                // Atomic swap — lock-free for readers
                self.shared.store(Arc::new(new_config));
                info!("Configuration successfully updated and swapped.");
                Ok(())
            }
            Err(e) => Err(e),
        }
    }
}
