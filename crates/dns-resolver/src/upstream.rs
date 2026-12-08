//! Upstream DNS Server

use anyhow::Result;

pub struct Upstream {
    // TODO: Add fields
}

impl Upstream {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn health_check(&self) -> Result<bool> {
        // TODO: Implement health check
        Ok(true)
    }
}

impl Default for Upstream {
    fn default() -> Self {
        Self::new()
    }
}
