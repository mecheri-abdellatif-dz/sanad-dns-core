//! Configuration Watcher for Hot-reloading
//!
//! Watches configuration file changes and triggers reload.

use anyhow::Result;
use std::path::Path;
use std::time::Duration;
use tokio::fs;
use tokio::sync::broadcast;
use tracing::{info, warn, error};

use crate::{ConfigLoader, ConfigValidator, SanadConfig, ConfigError};

pub struct ConfigWatcher {
    config_path: String,
    loader: ConfigLoader,
    validator: ConfigValidator,
    reload_tx: broadcast::Sender<SanadConfig>,
    reload_rx: broadcast::Receiver<SanadConfig>,
    debounce_ms: u64,
}

impl ConfigWatcher {
    pub fn new(config_path: impl Into<String>) -> Self {
        let (reload_tx, reload_rx) = broadcast::channel(16);
        Self {
            config_path: config_path.into(),
            loader: ConfigLoader::new(),
            validator: ConfigValidator::new(),
            reload_tx,
            reload_rx,
            debounce_ms: 500,
        }
    }

    pub fn with_debounce(mut self, ms: u64) -> Self {
        self.debounce_ms = ms;
        self
    }

    /// Subscribe to configuration reload events
    pub fn subscribe(&self) -> broadcast::Receiver<SanadConfig> {
        self.reload_tx.subscribe()
    }

    /// Start watching the configuration file
    pub async fn watch(&self) -> Result<()> {
        let path = self.config_path.clone();
        let loader = self.loader.clone();
        let validator = self.validator.clone();
        let reload_tx = self.reload_tx.clone();
        let debounce_ms = self.debounce_ms;

        info!("Starting config watcher for: {}", path);

        // Initial load
        let initial_config = loader.load(&path).await?;
        validator.validate(&initial_config)?;
        let _ = reload_tx.send(initial_config);

        // Watch for changes
        let mut last_modified = fs::metadata(&path).await?.modified()?;
        let mut debounce_timer = tokio::time::interval(Duration::from_millis(debounce_ms));

        loop {
            debounce_timer.tick().await;

            match fs::metadata(&path).await {
                Ok(metadata) => {
                    if let Ok(modified) = metadata.modified() {
                        if modified > last_modified {
                            last_modified = modified;
                            info!("Config file changed, reloading...");

                            match loader.load(&path).await {
                                Ok(new_config) => {
                                    match validator.validate(&new_config) {
                                        Ok(()) => {
                                            info!("Config reloaded successfully");
                                            if reload_tx.send(new_config).is_err() {
                                                warn!("No subscribers for config reload");
                                            }
                                        }
                                        Err(e) => {
                                            error!("Config validation failed: {}", e);
                                        }
                                    }
                                }
                                Err(e) => {
                                    error!("Failed to reload config: {}", e);
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("Failed to check config file: {}", e);
                }
            }
        }
    }

    /// Manually trigger a reload
    pub async fn reload(&self) -> Result<()> {
        let new_config = self.loader.load(&self.config_path).await?;
        self.validator.validate(&new_config)?;
        self.reload_tx.send(new_config)?;
        Ok(())
    }
}