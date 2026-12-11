//! Management API

use anyhow::Result;

pub struct ManagementApi {
    // TODO: Add fields
}

impl ManagementApi {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn start(&self) -> Result<()> {
        // TODO: Implement API startup
        Ok(())
    }
}

impl Default for ManagementApi {
    fn default() -> Self {
        Self::new()
    }
}
