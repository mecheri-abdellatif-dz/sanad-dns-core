//! Filter Index

use anyhow::Result;

pub struct FilterIndex {
    // TODO: Add fields
}

impl FilterIndex {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn lookup(&self, domain: &str) -> Result<bool> {
        // TODO: Implement filter lookup
        Ok(false)
    }
}

impl Default for FilterIndex {
    fn default() -> Self {
        Self::new()
    }
}
