//! TCP Listener for DNS

use anyhow::Result;

pub struct TcpListener {
    // TODO: Add fields
}

impl TcpListener {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn bind(addr: &str) -> Result<Self> {
        // TODO: Implement TCP binding
        Ok(Self {})
    }

    pub async fn listen(&self) -> Result<()> {
        // TODO: Implement TCP listening loop
        Ok(())
    }
}

impl Default for TcpListener {
    fn default() -> Self {
        Self::new()
    }
}
