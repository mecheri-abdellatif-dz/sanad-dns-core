//! Query Log Entry

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryLogEntry {
    // TODO: Add fields
}

impl Default for QueryLogEntry {
    fn default() -> Self {
        Self {}
    }
}
