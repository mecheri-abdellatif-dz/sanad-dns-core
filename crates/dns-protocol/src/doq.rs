//! DNS over QUIC Listener

use anyhow::Result;

pub struct DoqListener {
    // TODO: Add fields
}

impl DoqListener {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn bind(addr: &str) -> Result<Self> {
        // TODO: Implement DoQ binding
        Ok(Self {})
    }
}

impl Default for DoqListener {
    fn default() -> Self {
        Self::new()
    }
}
