//! UDP Listener for DNS

use anyhow::Result;

pub struct UdpListener {
    // TODO: Add fields
}

impl UdpListener {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn bind(addr: &str) -> Result<Self> {
        // TODO: Implement UDP binding
        Ok(Self {})
    }

    pub async fn listen(&self) -> Result<()> {
        // TODO: Implement UDP listening loop
        Ok(())
    }
}

impl Default for UdpListener {
    fn default() -> Self {
        Self::new()
    }
}
