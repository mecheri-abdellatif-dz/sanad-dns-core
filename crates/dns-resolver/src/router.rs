//! Upstream Router

use anyhow::Result;

pub struct UpstreamRouter {
    // TODO: Add fields
}

impl UpstreamRouter {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn select_upstream(&self) -> Result<String> {
        // TODO: Implement upstream selection logic
        Ok("8.8.8.8".to_string())
    }
}

impl Default for UpstreamRouter {
    fn default() -> Self {
        Self::new()
    }
}
