//! Metrics collector for continuous monitoring

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use uuid::Uuid;

use super::analyzer::DiagnosticAnalyzer;
use super::repository::DiagnosticRepository;
use super::snapshot::{RuntimeSnapshot, DnsEngineSnapshot};

/// Trait for DNS engine metrics - implemented by DNS engine crates
pub trait DnsEngineMetrics: Send + Sync {
    fn get_engine_stats(&self) -> DnsEngineSnapshot;
}

/// Collector configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectorConfig {
    pub interval_seconds: u64,
    pub enable_dns_metrics: bool,
    pub enable_system_metrics: bool,
    pub enable_deep_collection: bool,
    pub max_history: usize,
}

impl Default for CollectorConfig {
    fn default() -> Self {
        Self {
            interval_seconds: 30,
            enable_dns_metrics: true,
            enable_system_metrics: true,
            enable_deep_collection: false,
            max_history: 1000,
        }
    }
}

/// Metrics collector
pub struct MetricsCollector {
    config: CollectorConfig,
    analyzer: Arc<DiagnosticAnalyzer>,
    repository: Arc<DiagnosticRepository>,
    dns_engine: Option<Arc<dyn DnsEngineMetrics>>,
    history: Arc<RwLock<Vec<RuntimeSnapshot>>>,
    shutdown_tx: RwLock<Option<broadcast::Sender<()>>>,
    running: Arc<RwLock<bool>>,
}

impl MetricsCollector {
    pub fn new(
        config: CollectorConfig,
        analyzer: Arc<DiagnosticAnalyzer>,
        repository: Arc<DiagnosticRepository>,
    ) -> Self {
        Self {
            config,
            analyzer,
            repository,
            dns_engine: None,
            history: Arc::new(RwLock::new(Vec::new())),
            shutdown_tx: RwLock::new(None),
            running: Arc::new(RwLock::new(false)),
        }
    }
    
    pub fn with_dns_engine(mut self, engine: Arc<dyn DnsEngineMetrics>) -> Self {
        self.dns_engine = Some(engine);
        self
    }
    
    /// Start the collector
    pub async fn start(&self) -> Result<()> {
        let mut running = self.running.write();
        if *running {
            return Ok(());
        }
        *running = true;
        drop(running);
        
        let (tx, mut rx) = broadcast::channel(1);
        *self.shutdown_tx.write() = Some(tx);
        
        let config = self.config.clone();
        let analyzer = self.analyzer.clone();
        let repository = self.repository.clone();
        let dns_engine = self.dns_engine.clone();
        let history = self.history.clone();
        let running = self.running.clone();
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(config.interval_seconds));
            
            loop {
                tokio::select! {
                    _ = interval.tick() => {
                        if !*running.read() {
                            break;
                        }
                        
                        if let Err(e) = Self::collect_once(
                            &config,
                            &analyzer,
                            &repository,
                            &dns_engine,
                            &history,
                        ).await {
                            tracing::error!("Metrics collection failed: {}", e);
                        }
                    }
                    _ = rx.recv() => {
                        break;
                    }
                }
            }
        });
        
        Ok(())
    }
    
    /// Stop the collector
    pub async fn stop(&self) -> Result<()> {
        let mut running = self.running.write();
        *running = false;
        drop(running);
        
        if let Some(tx) = self.shutdown_tx.write().take() {
            let _ = tx.send(());
        }
        
        Ok(())
    }
    
    async fn collect_once(
        config: &CollectorConfig,
        analyzer: &Arc<DiagnosticAnalyzer>,
        repository: &Arc<DiagnosticRepository>,
        dns_engine: &Option<Arc<dyn DnsEngineMetrics>>,
        history: &Arc<RwLock<Vec<RuntimeSnapshot>>>,
    ) -> Result<()> {
        // Capture runtime snapshot
        let mut snapshot = RuntimeSnapshot::capture().await?;
        
        // Add DNS engine snapshot if available
        if config.enable_dns_metrics {
            if let Some(engine) = dns_engine {
                let dns_snapshot = Self::capture_dns_snapshot(engine).await;
                snapshot = snapshot.with_dns_engine(dns_snapshot);
            }
        }
        
        // Run analysis
        let report_id = Uuid::new_v4();
        let findings = analyzer.analyze(&snapshot, report_id).await?;
        
        // Store findings
        for finding in &findings {
            repository.store_finding(finding.clone())?;
        }
        
        // Store evidence (would be created during analysis)
        // For now, skip evidence storage
        
        // Store snapshot in history
        {
            let mut hist = history.write();
            hist.push(snapshot);
            if hist.len() > config.max_history {
                hist.remove(0);
            }
        }
        
        Ok(())
    }
    
    async fn capture_dns_snapshot(engine: &Arc<dyn DnsEngineMetrics>) -> DnsEngineSnapshot {
        engine.get_engine_stats()
    }
    
    /// Get recent history
    pub fn history(&self) -> Vec<RuntimeSnapshot> {
        self.history.read().clone()
    }
    
    /// Get latest snapshot
    pub fn latest(&self) -> Option<RuntimeSnapshot> {
        self.history.read().last().cloned()
    }
    
    /// Check if running
    pub fn is_running(&self) -> bool {
        *self.running.read()
    }
    
    /// Force a collection cycle
    pub async fn collect_now(&self) -> Result<()> {
        Self::collect_once(
            &self.config,
            &self.analyzer,
            &self.repository,
            &self.dns_engine,
            &self.history,
        ).await
    }
}