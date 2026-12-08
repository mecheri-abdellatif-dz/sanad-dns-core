//! Configuration Validator

use anyhow::Result;

pub struct ConfigValidator {
    // TODO: Add fields
}

impl ConfigValidator {
    pub fn new() -> Self {
        Self {}
    }

    pub fn validate(&self, config: &SanadConfig) -> Result<()> {
        // TODO: Implement configuration validation
        Ok(())
    }
}

impl Default for ConfigValidator {
    fn default() -> Self {
        Self::new()
    }
}
