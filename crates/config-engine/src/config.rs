//! SANAD-DNS Configuration

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SanadConfig {
    // TODO: Add configuration fields
}

impl Default for SanadConfig {
    fn default() -> Self {
        Self {}
    }
}
