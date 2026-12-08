//! Configuration Loader

use anyhow::Result;

pub struct ConfigLoader {
    // TODO: Add fields
}

impl ConfigLoader {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn load(&self, path: &str) -> Result<SanadConfig> {
        // TODO: Implement configuration loading
        Ok(SanadConfig::default())
    }
}

impl Default for ConfigLoader {
    fn default() -> Self {
        Self::new()
    }
}
