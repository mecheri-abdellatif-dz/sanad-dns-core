//! SANAD-DNS Bounded Diagnostic & Engineering Intelligence (BDEI)
//!
//! Provides continuous runtime diagnostics, bottleneck detection, and
//! structured findings for both UI and MCP integration.

pub mod analyzer;
pub mod collector;
pub mod engine;
pub mod finding;
pub mod repository;
pub mod schema;
pub mod snapshot;
pub mod types;

use std::sync::Arc;

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use self::analyzer::{AnalyzerConfig, DiagnosticAnalyzer};
pub use self::collector::{CollectorConfig, DnsEngineMetrics, MetricsCollector};
pub use self::engine::{DiagnosticConfig, DiagnosticEngine, DiagnosticRun};
pub use self::finding::{Finding, FindingBuilder, ReproductionStatus};
pub use self::repository::{DiagnosticReport, DiagnosticRepository, RepositoryConfig};
pub use self::schema::{validate_report, FindingSchema, ReportSchema};
pub use self::snapshot::{
    CacheSnapshot, DnsEngineSnapshot, FilterSnapshot, RuntimeSnapshot, UpstreamSnapshot,
};
pub use self::types::{Category, Confidence, FindingId, Severity};
pub use self::types::{
    ComponentHealth, ComponentId, ComponentMap, Cursor, CursorDirection, Evidence, EvidenceType,
    FindingsFilter, InvestigationPackage, Recommendation, ReproductionInfo, SourceLocation,
    ToolResult, TruncationInfo,
};

/// Diagnostic system health status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Critical,
    Unknown,
}

/// Diagnostic system status summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStatus {
    pub overall: HealthStatus,
    pub components: Vec<ComponentHealth>,
    pub active_findings: usize,
    pub critical_findings: usize,
    pub last_run: Option<DateTime<Utc>>,
    pub next_scheduled_run: Option<DateTime<Utc>>,
    pub diagnostic_enabled: bool,
}

/// Report metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportMetadata {
    pub schema_version: u32,
    pub application_version: String,
    pub build_id: String,
    pub run_id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub duration_ms: u64,
    pub truncation: TruncationInfo,
}
