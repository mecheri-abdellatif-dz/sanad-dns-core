//! SANAD-DNS Query Logger
//!
//! Logs DNS queries for analysis, debugging, and compliance.
//! Supports multiple output formats and retention policies.

pub mod logger;
pub mod storage;
pub mod query;

pub use crate::query::QueryLogEntry;

use std::sync::Arc;
use anyhow::Result;
use config_engine::QueryLogConfig;

pub use crate::logger::QueryLogger;

/// Query log statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct QueryLogStats {
    pub total_queries: u64,
    pub blocked: u64,
    pub allowed: u64,
    pub cached: u64,
    pub errors: u64,
    pub unique_domains: u64,
    pub unique_clients: u64,
    pub top_blocked: Vec<(String, u64)>,
    pub top_allowed: Vec<(String, u64)>,
    pub top_clients: Vec<(String, u64)>,
}

impl Default for QueryLogStats {
    fn default() -> Self {
        Self {
            total_queries: 0,
            blocked: 0,
            allowed: 0,
            cached: 0,
            errors: 0,
            unique_domains: 0,
            unique_clients: 0,
            top_blocked: Vec::new(),
            top_allowed: Vec::new(),
            top_clients: Vec::new(),
        }
    }
}

/// Create a new query logger
pub async fn create_logger(config: QueryLogConfig) -> Result<Arc<QueryLogger>> {
    QueryLogger::new(config).await
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_stats_default() {
        let stats = QueryLogStats::default();
        assert_eq!(stats.total_queries, 0);
    }
}