//! DNS over HTTPS Listener

use anyhow::Result;

pub struct DohListener {
    // TODO: Add fields
}

impl DohListener {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn bind(addr: &str) -> Result<Self> {
        // TODO: Implement DoH binding
        Ok(Self {})
    }
}

impl Default for DohListener {
    fn default() -> Self {
        Self::new()
    }
}
