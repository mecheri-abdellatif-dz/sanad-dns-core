//! Query Logger Implementation

use std::sync::Arc;
use std::time::Duration;
use anyhow::{Context, Result};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tracing::{debug, info, warn};
use chrono::{DateTime, Utc};

use crate::storage::QueryLogStorage;
use crate::query::{QueryLogEntry, QueryLogParams};
use crate::QueryLogStats;
use config_engine::QueryLogConfig;
use dns_engine::DnsEngine;

/// Query Logger
pub struct QueryLogger {
    config: QueryLogConfig,
    storage: Arc<QueryLogStorage>,
    tx: mpsc::UnboundedSender<QueryLogEntry>,
    worker_handle: Option<JoinHandle<()>>,
    stats: Arc<QueryLogStatsInner>,
}

#[derive(Debug, Default)]
struct QueryLogStatsInner {
    total_queries: std::sync::atomic::AtomicU64,
    blocked: std::sync::atomic::AtomicU64,
    allowed: std::sync::atomic::AtomicU64,
    cached: std::sync::atomic::AtomicU64,
    errors: std::sync::atomic::AtomicU64,
}

impl QueryLogger {
    pub async fn new(config: QueryLogConfig) -> Result<Arc<Self>> {
        let storage = Arc::new(QueryLogStorage::new(config.clone()).await?);
        let (tx, rx) = mpsc::unbounded_channel();
        let stats = Arc::new(QueryLogStatsInner::default());
        
        let logger = Arc::new(Self {
            config,
            storage: storage.clone(),
            tx,
            worker_handle: None,
            stats: stats.clone(),
        });
        
        // Start background worker
        let worker_handle = Self::start_worker(storage, rx, stats);
        // Note: In real implementation, store worker_handle
        
        info!("Query logger initialized");
        Ok(logger)
    }
    
    fn start_worker(
        storage: Arc<QueryLogStorage>,
        mut rx: mpsc::UnboundedReceiver<QueryLogEntry>,
        stats: Arc<QueryLogStatsInner>,
    ) -> JoinHandle<()> {
        tokio::spawn(async move {
            let mut batch = Vec::new();
            let mut flush_interval = tokio::time::interval(Duration::from_secs(5));
            
            loop {
                tokio::select! {
                    _ = flush_interval.tick() => {
                        if !batch.is_empty() {
                            if let Err(e) = storage.write_batch(&batch).await {
                                warn!("Failed to write query log batch: {}", e);
                            }
                            batch.clear();
                        }
                    }
                    entry = rx.recv() => {
                        match entry {
                            Some(entry) => {
                                batch.push(entry);
                                if batch.len() >= 1000 {
                                    if let Err(e) = storage.write_batch(&batch).await {
                                        warn!("Failed to write query log batch: {}", e);
                                    }
                                    batch.clear();
                                }
                            }
                            None => break, // Channel closed
                        }
                    }
                }
            }
            
            // Flush remaining
            if !batch.is_empty() {
                let _ = storage.write_batch(&batch).await;
            }
        })
    }
    
    /// Log a query
    pub async fn log(
        &self,
        result: &dns_engine::QueryResult,
        context: &dns_engine::context::QueryContext,
        latency_ms: u64,
    ) -> Result<()> {
        if !self.config.enabled {
            return Ok(());
        }
        
        let entry = QueryLogEntry::from_result(result, context, latency_ms);
        
        // Update stats
        self.stats.total_queries.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        match result {
            dns_engine::QueryResult::Blocked(_) => {
                self.stats.blocked.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            dns_engine::QueryResult::Cached(_) => {
                self.stats.cached.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            dns_engine::QueryResult::Resolved(_) => {
                self.stats.allowed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            dns_engine::QueryResult::Error(_) => {
                self.stats.errors.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            _ => {}
        }
        
        // Send to worker
        if let Err(e) = self.tx.send(entry) {
            warn!("Failed to queue query log entry: {}", e);
        }
        
        Ok(())
    }
    
    /// Query logs with filters
    pub async fn query(&self, params: QueryLogParams) -> Result<Vec<QueryLogEntry>> {
        self.storage.query(params).await
    }
    
    /// Get statistics
    pub async fn stats(&self) -> QueryLogStats {
        QueryLogStats {
            total_queries: self.stats.total_queries.load(std::sync::atomic::Ordering::Relaxed),
            blocked: self.stats.blocked.load(std::sync::atomic::Ordering::Relaxed),
            allowed: self.stats.allowed.load(std::sync::atomic::Ordering::Relaxed),
            cached: self.stats.cached.load(std::sync::atomic::Ordering::Relaxed),
            errors: self.stats.errors.load(std::sync::atomic::Ordering::Relaxed),
            unique_domains: 0, // Would compute from storage
            unique_clients: 0,
            top_blocked: Vec::new(),
            top_allowed: Vec::new(),
            top_clients: Vec::new(),
        }
    }
    
    /// Export as CSV
    pub async fn export_csv(&self, params: QueryLogParams) -> Result<String> {
        self.storage.export_csv(params).await
    }
    
    /// Reload configuration
    pub async fn reload(&self, config: QueryLogConfig) -> Result<()> {
        // In real implementation, would reload storage
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_stats_inner() {
        let stats = QueryLogStatsInner::default();
        stats.total_queries.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(stats.total_queries.load(std::sync::atomic::Ordering::Relaxed), 1);
    }
}