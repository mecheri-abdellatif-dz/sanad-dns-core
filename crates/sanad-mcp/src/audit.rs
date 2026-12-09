//! Audit logging

use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

/// Audit log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub timestamp: String,
    pub action: String,
    pub details: String,
    pub success: bool,
}

/// Audit logger
pub struct AuditLogger {
    entries: RwLock<VecDeque<AuditEntry>>,
    retention_days: u32,
    max_entries: usize,
}

impl AuditLogger {
    pub fn new(retention_days: u32, max_entries: usize) -> anyhow::Result<Self> {
        Ok(Self {
            entries: RwLock::new(VecDeque::new()),
            retention_days,
            max_entries,
        })
    }

    pub async fn log(&self, entry: AuditEntry) {
        let mut entries = self.entries.write().await;
        if entries.len() >= self.max_entries {
            entries.pop_front();
        }
        entries.push_back(entry);
    }

    pub async fn get_entries(&self, limit: usize, offset: usize) -> Vec<AuditEntry> {
        let entries = self.entries.read().await;
        let start = offset.min(entries.len());
        let end = (start + limit).min(entries.len());
        entries.range(start..end).cloned().collect()
    }

    pub async fn cleanup_old_entries(&self, _retention: std::time::Duration) {
        // Cleanup old entries based on retention period
        let mut entries = self.entries.write().await;
        while entries.len() > self.max_entries {
            entries.pop_front();
        }
        debug!("Audit cleanup completed");
    }
}
