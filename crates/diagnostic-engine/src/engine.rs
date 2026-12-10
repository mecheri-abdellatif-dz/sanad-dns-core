//! Main diagnostic engine

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::analyzer::{AnalyzerConfig, DiagnosticAnalyzer};
use super::collector::{CollectorConfig, DnsEngineMetrics, MetricsCollector};
use super::finding::Finding;
use super::repository::{DiagnosticReport, DiagnosticRepository, RepositoryConfig};
use super::snapshot::RuntimeSnapshot;
use super::types::{
    ComponentMap, FindingsFilter, InvestigationPackage, ReproductionInfo, ToolResult,
    TruncationInfo,
};

/// Diagnostic engine configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticConfig {
    pub enabled: bool,
    pub analyzer: AnalyzerConfig,
    pub collector: CollectorConfig,
    pub repository: RepositoryConfig,
    pub report_max_size: usize,
    pub report_max_findings: usize,
}

impl Default for DiagnosticConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            analyzer: AnalyzerConfig::default(),
            collector: CollectorConfig::default(),
            repository: RepositoryConfig::default(),
            report_max_size: 128 * 1024,
            report_max_findings: 20,
        }
    }
}

/// Diagnostic run result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticRun {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub duration_ms: u64,
    pub findings_count: usize,
    pub evidence_count: usize,
    pub truncation: TruncationInfo,
    pub status: RunStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Success,
    Partial,
    Failed,
    Cancelled,
}

/// Main diagnostic engine
pub struct DiagnosticEngine {
    config: DiagnosticConfig,
    analyzer: Arc<DiagnosticAnalyzer>,
    collector: Arc<MetricsCollector>,
    repository: Arc<DiagnosticRepository>,
    running: Arc<parking_lot::RwLock<bool>>,
}

impl DiagnosticEngine {
    pub fn new(config: DiagnosticConfig, dns_engine: Option<Arc<dyn DnsEngineMetrics>>) -> Self {
        let repository = Arc::new(DiagnosticRepository::new(config.repository.clone()));
        let analyzer = Arc::new(DiagnosticAnalyzer::new(
            config.analyzer.clone(),
            repository.clone(),
        ));
        let collector = Arc::new(
            MetricsCollector::new(
                config.collector.clone(),
                analyzer.clone(),
                repository.clone(),
            )
            .with_dns_engine(dns_engine.unwrap_or_else(|| panic!("DNS engine required"))),
        );

        Self {
            config,
            analyzer,
            collector,
            repository,
            running: Arc::new(parking_lot::RwLock::new(false)),
        }
    }

    /// Start the diagnostic engine
    pub async fn start(&self) -> Result<()> {
        let mut running = self.running.write();
        if *running {
            return Ok(());
        }
        *running = true;
        drop(running);

        self.collector.start().await?;

        tracing::info!("Diagnostic engine started");
        Ok(())
    }

    /// Stop the diagnostic engine
    pub async fn stop(&self) -> Result<()> {
        let mut running = self.running.write();
        *running = false;
        drop(running);

        self.collector.stop().await?;

        tracing::info!("Diagnostic engine stopped");
        Ok(())
    }

    /// Run a one-time diagnostic
    pub async fn run_diagnostic(&self) -> Result<DiagnosticRun> {
        let start = std::time::Instant::now();

        let snapshot = RuntimeSnapshot::capture().await?;
        let report_id = Uuid::new_v4();
        let findings = self.analyzer.analyze(&snapshot, report_id).await?;

        let mut evidence_count = 0;
        for finding in &findings {
            self.repository.store_finding(finding.clone())?;
            evidence_count += finding.evidence_refs.len();
        }

        let duration = start.elapsed();
        let truncation = if findings.len() > self.config.report_max_findings {
            TruncationInfo::with_reason(
                "Finding limit exceeded",
                "max_findings",
                findings.len() - self.config.report_max_findings,
            )
        } else {
            TruncationInfo::none()
        };

        Ok(DiagnosticRun {
            id: report_id,
            timestamp: Utc::now(),
            duration_ms: duration.as_millis() as u64,
            findings_count: findings.len(),
            evidence_count,
            truncation,
            status: RunStatus::Success,
        })
    }

    /// Get system status
    pub async fn get_status(&self) -> ToolResult<super::SystemStatus> {
        let snapshot = self.collector.latest();
        let repo_stats = self.repository.stats();
        let severity_counts = self.repository.get_severity_counts();

        let critical = severity_counts.get("critical").copied().unwrap_or(0);
        let high = severity_counts.get("high").copied().unwrap_or(0);
        let medium = severity_counts.get("medium").copied().unwrap_or(0);
        let low = severity_counts.get("low").copied().unwrap_or(0);

        let overall = if critical > 0 {
            super::HealthStatus::Critical
        } else if high > 0 {
            super::HealthStatus::Degraded
        } else if medium > 0 || low > 0 {
            super::HealthStatus::Degraded
        } else {
            super::HealthStatus::Healthy
        };

        let components = if let Some(snap) = &snapshot {
            snap.components.clone()
        } else {
            Vec::new()
        };

        let status = super::SystemStatus {
            overall,
            components,
            active_findings: repo_stats.active_findings as usize,
            critical_findings: critical,
            last_run: self
                .repository
                .get_latest_report()
                .map(|r| r.metadata.timestamp),
            next_scheduled_run: None, // Would calculate from collector interval
            diagnostic_enabled: *self.running.read(),
        };

        ToolResult::ok(status)
    }

    /// List findings with filter
    pub fn list_findings(&self, filter: FindingsFilter) -> ToolResult<Vec<Finding>> {
        if let Err(e) = filter.validate() {
            return ToolResult::err(&e);
        }

        let findings = self.repository.query_findings(filter);
        ToolResult::ok(findings)
    }

    /// Get a specific finding
    pub fn get_finding(&self, id: super::types::FindingId) -> ToolResult<Finding> {
        self.repository
            .get_finding(&id)
            .map(ToolResult::ok)
            .unwrap_or_else(|| ToolResult::err("Finding not found"))
    }

    /// Get performance hotspots
    pub fn get_hotspots(&self, limit: usize) -> ToolResult<Vec<Finding>> {
        let filter = FindingsFilter {
            category: Some(vec![
                super::types::Category::Performance,
                super::types::Category::Cpu,
                super::types::Category::Memory,
                super::types::Category::Network,
                super::types::Category::DnsPipeline,
            ]),
            limit: Some(limit.min(20)),
            ..Default::default()
        };

        self.list_findings(filter)
    }

    /// Get runtime snapshot
    pub fn get_runtime_snapshot(&self) -> ToolResult<RuntimeSnapshot> {
        self.collector
            .latest()
            .map(ToolResult::ok)
            .unwrap_or_else(|| ToolResult::err("No snapshot available"))
    }

    /// Get evidence for a finding
    pub fn get_evidence(
        &self,
        finding_id: super::types::FindingId,
    ) -> ToolResult<Vec<super::types::Evidence>> {
        let evidence = self.repository.get_finding_evidence(&finding_id);
        ToolResult::ok(evidence)
    }

    /// Get component map
    pub fn get_component_map(
        &self,
        component_id: super::types::ComponentId,
    ) -> ToolResult<super::types::ComponentMap> {
        // This would be enhanced with actual dependency analysis
        let map = super::types::ComponentMap {
            component: component_id.clone(),
            upstream: Vec::new(),
            downstream: Vec::new(),
            related: Vec::new(),
        };
        ToolResult::ok(map)
    }

    /// Get investigation context for a finding
    pub fn get_investigation_context(
        &self,
        finding_id: super::types::FindingId,
    ) -> ToolResult<super::types::InvestigationPackage> {
        let finding = match self.repository.get_finding(&finding_id) {
            Some(f) => f,
            None => return ToolResult::err("Finding not found"),
        };

        let evidence = self.repository.get_finding_evidence(&finding_id);
        let component_map = self.get_component_map(finding.component_id.clone());
        let snapshot = self.get_runtime_snapshot();

        let pkg = super::types::InvestigationPackage {
            finding_id,
            finding: Box::new(finding.clone()),
            evidence,
            component_map: component_map
                .data
                .unwrap_or_else(|| super::types::ComponentMap::default()),
            related_findings: finding.related_findings,
            runtime_snapshot: snapshot.data,
            reproduction_info: super::types::ReproductionInfo {
                reproducible: finding.reproduction_status
                    == super::finding::ReproductionStatus::Reproducible,
                steps: Vec::new(),
                conditions: HashMap::new(),
                test_case: None,
                last_reproduced: None,
            },
            generated_at: Utc::now(),
        };

        ToolResult::ok(pkg)
    }

    /// Get latest report
    pub fn get_report(&self) -> ToolResult<DiagnosticReport> {
        self.repository
            .get_latest_report()
            .map(ToolResult::ok)
            .unwrap_or_else(|| ToolResult::err("No report available"))
    }

    /// Get repository stats
    pub fn stats(&self) -> super::repository::RepositoryStats {
        self.repository.stats()
    }

    /// Check if running
    pub fn is_running(&self) -> bool {
        *self.running.read()
    }

    /// Get analyzer for direct access
    pub fn analyzer(&self) -> &Arc<DiagnosticAnalyzer> {
        &self.analyzer
    }

    /// Get collector for direct access
    pub fn collector(&self) -> &Arc<MetricsCollector> {
        &self.collector
    }

    /// Get repository for direct access
    pub fn repository(&self) -> &Arc<DiagnosticRepository> {
        &self.repository
    }
}
