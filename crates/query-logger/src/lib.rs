//! SANAD-DNS Query Logger
//!
//! Logs DNS queries for analysis, debugging, and compliance.
//! Supports multiple output formats and retention policies.

pub mod logger;
pub mod query;
pub mod storage;

pub use crate::query::QueryLogEntry;

use anyhow::Result;
use config_engine::QueryLogConfig;
use std::sync::Arc;

pub use crate::logger::QueryLogger;

/// Query log statistics
#[derive(Debug, Clone, Default, serde::Serialize)]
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
