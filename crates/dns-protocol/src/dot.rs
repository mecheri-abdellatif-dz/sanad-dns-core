//! DNS over TLS Listener

use anyhow::Result;

pub struct DotListener {
    // TODO: Add fields
}

impl DotListener {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn bind(addr: &str) -> Result<Self> {
        // TODO: Implement DoT binding
        Ok(Self {})
    }
}

impl Default for DotListener {
    fn default() -> Self {
        Self::new()
    }
}
