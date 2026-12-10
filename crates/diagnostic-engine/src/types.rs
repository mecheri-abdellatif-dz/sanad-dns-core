//! Core types for the diagnostic system

use chrono::{DateTime, Utc};
use schemars::{schema::InstanceType, schema::SchemaObject, JsonSchema, SchemaGenerator};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use uuid::Uuid;

use crate::{Finding, RuntimeSnapshot};

/// JsonSchema implementation for Uuid
fn uuid_schema(_gen: &mut SchemaGenerator) -> schemars::schema::Schema {
    schemars::schema::Schema::Object(SchemaObject {
        instance_type: Some(InstanceType::String.into()),
        format: Some("uuid".to_string()),
        ..Default::default()
    })
}

/// Unique finding identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FindingId(pub Uuid);

impl JsonSchema for FindingId {
    fn schema_name() -> String {
        "FindingId".to_string()
    }

    fn json_schema(gen: &mut SchemaGenerator) -> schemars::schema::Schema {
        let mut schema = String::json_schema(gen);
        if let schemars::schema::Schema::Object(obj) = &mut schema {
            obj.format = Some("uuid".to_string());
        }
        schema
    }
}

impl FindingId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for FindingId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for FindingId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Finding severity
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Info => write!(f, "info"),
            Severity::Low => write!(f, "low"),
            Severity::Medium => write!(f, "medium"),
            Severity::High => write!(f, "high"),
            Severity::Critical => write!(f, "critical"),
        }
    }
}

/// Finding confidence level
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    Low,
    Medium,
    High,
    Verified,
}

/// Finding category
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Performance,
    Memory,
    Cpu,
    Network,
    DnsPipeline,
    Cache,
    Security,
    Reliability,
    Configuration,
    Dependency,
    AsyncRuntime,
    LockContention,
    Storage,
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Category::Performance => write!(f, "performance"),
            Category::Memory => write!(f, "memory"),
            Category::Cpu => write!(f, "cpu"),
            Category::Network => write!(f, "network"),
            Category::DnsPipeline => write!(f, "dns_pipeline"),
            Category::Cache => write!(f, "cache"),
            Category::Security => write!(f, "security"),
            Category::Reliability => write!(f, "reliability"),
            Category::Configuration => write!(f, "configuration"),
            Category::Dependency => write!(f, "dependency"),
            Category::AsyncRuntime => write!(f, "async_runtime"),
            Category::LockContention => write!(f, "lock_contention"),
            Category::Storage => write!(f, "storage"),
        }
    }
}

/// Component health status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ComponentHealth {
    Healthy,
    Degraded,
    Critical,
    Unknown,
}

/// Component identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, Default)]
pub struct ComponentId {
    pub subsystem: String,
    pub name: String,
    pub instance: Option<String>,
}

impl ComponentId {
    pub fn new(subsystem: &str, name: &str) -> Self {
        Self {
            subsystem: subsystem.to_string(),
            name: name.to_string(),
            instance: None,
        }
    }

    pub fn with_instance(subsystem: &str, name: &str, instance: &str) -> Self {
        Self {
            subsystem: subsystem.to_string(),
            name: name.to_string(),
            instance: Some(instance.to_string()),
        }
    }

    pub fn full_name(&self) -> String {
        if let Some(inst) = &self.instance {
            format!("{}.{}.{}", self.subsystem, self.name, inst)
        } else {
            format!("{}.{}", self.subsystem, self.name)
        }
    }
}

/// Source code location reference
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SourceLocation {
    pub file: String,
    pub module: Option<String>,
    pub symbol: Option<String>,
    pub line_start: Option<u32>,
    pub line_end: Option<u32>,
    #[schemars(schema_with = "uuid_schema")]
    pub evidence_id: Option<Uuid>,
}

impl SourceLocation {
    pub fn new(file: &str) -> Self {
        Self {
            file: file.to_string(),
            module: None,
            symbol: None,
            line_start: None,
            line_end: None,
            evidence_id: None,
        }
    }

    pub fn with_module(mut self, module: &str) -> Self {
        self.module = Some(module.to_string());
        self
    }

    pub fn with_symbol(mut self, symbol: &str) -> Self {
        self.symbol = Some(symbol.to_string());
        self
    }

    pub fn with_lines(mut self, start: u32, end: u32) -> Self {
        self.line_start = Some(start);
        self.line_end = Some(end);
        self
    }

    pub fn with_evidence(mut self, evidence_id: Uuid) -> Self {
        self.evidence_id = Some(evidence_id);
        self
    }
}

/// Evidence record
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Evidence {
    pub id: String,
    pub finding_id: String,
    pub evidence_type: EvidenceType,
    pub description: String,
    pub data: serde_json::Value,
    pub source_location: Option<SourceLocation>,
    pub timestamp: String,
    pub size_bytes: usize,
}

impl Evidence {
    pub const MAX_SIZE: usize = 16 * 1024; // 16 KiB

    pub fn new(
        finding_id: FindingId,
        evidence_type: EvidenceType,
        description: &str,
        data: serde_json::Value,
    ) -> Self {
        let json_str = serde_json::to_string(&data).unwrap_or_default();
        Self {
            id: Uuid::new_v4().to_string(),
            finding_id: finding_id.to_string(),
            evidence_type,
            description: description.to_string(),
            data,
            source_location: None,
            timestamp: Utc::now().to_rfc3339(),
            size_bytes: json_str.len(),
        }
    }

    pub fn with_location(mut self, location: SourceLocation) -> Self {
        self.source_location = Some(location);
        self
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.size_bytes > Self::MAX_SIZE {
            return Err(format!(
                "Evidence exceeds max size: {} > {}",
                self.size_bytes,
                Self::MAX_SIZE
            ));
        }
        Ok(())
    }
}

/// Evidence type classification
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceType {
    Metric,
    Log,
    Trace,
    Profile,
    Configuration,
    SourceCode,
    NetworkCapture,
    MemorySnapshot,
    CpuProfile,
    Custom(String),
}

/// Recommendation for remediation
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Recommendation {
    pub id: String,
    pub finding_id: String,
    pub title: String,
    pub description: String,
    pub priority: RecommendationPriority,
    pub effort: EffortLevel,
    pub risk: RiskLevel,
    pub affected_files: Vec<String>,
    pub verification_steps: Vec<String>,
}

impl Recommendation {
    pub fn new(finding_id: FindingId, title: &str, description: &str) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            finding_id: finding_id.to_string(),
            title: title.to_string(),
            description: description.to_string(),
            priority: RecommendationPriority::Medium,
            effort: EffortLevel::Medium,
            risk: RiskLevel::Low,
            affected_files: Vec::new(),
            verification_steps: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RecommendationPriority {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum EffortLevel {
    Trivial,
    Low,
    Medium,
    High,
    Significant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RiskLevel {
    None,
    Low,
    Medium,
    High,
}

/// Truncation information
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct TruncationInfo {
    pub truncated: bool,
    pub omitted_findings: usize,
    pub omitted_evidence: usize,
    pub reason: Option<String>,
    pub limit_exceeded: Option<String>,
}

impl TruncationInfo {
    pub fn none() -> Self {
        Self::default()
    }

    pub fn with_reason(reason: &str, limit: &str, omitted: usize) -> Self {
        Self {
            truncated: true,
            omitted_findings: omitted,
            omitted_evidence: 0,
            reason: Some(reason.to_string()),
            limit_exceeded: Some(limit.to_string()),
        }
    }
}

/// Investigation package for MCP
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestigationPackage {
    pub finding_id: FindingId,
    pub finding: Box<Finding>,
    pub evidence: Vec<Evidence>,
    pub component_map: ComponentMap,
    pub related_findings: Vec<FindingId>,
    pub runtime_snapshot: Option<RuntimeSnapshot>,
    pub reproduction_info: ReproductionInfo,
    pub generated_at: DateTime<Utc>,
}

impl InvestigationPackage {
    pub const MAX_SIZE: usize = 64 * 1024; // 64 KiB
}

/// Component dependency map
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComponentMap {
    pub component: ComponentId,
    pub upstream: Vec<ComponentId>,
    pub downstream: Vec<ComponentId>,
    pub related: Vec<ComponentId>,
}

/// Reproduction information
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ReproductionInfo {
    pub reproducible: bool,
    pub steps: Vec<String>,
    pub conditions: HashMap<String, String>,
    pub test_case: Option<String>,
    #[schemars(with = "Option<String>")]
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub last_reproduced: Option<DateTime<Utc>>,
}

/// Pagination cursor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cursor {
    pub token: String,
    pub direction: CursorDirection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CursorDirection {
    Forward,
    Backward,
}

/// Filter for findings queries
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FindingsFilter {
    pub severity: Option<Vec<Severity>>,
    pub category: Option<Vec<Category>>,
    pub component: Option<String>,
    pub confidence_min: Option<Confidence>,
    pub since: Option<DateTime<Utc>>,
    pub until: Option<DateTime<Utc>>,
    pub resolved: Option<bool>,
    pub limit: Option<usize>,
    pub cursor: Option<Cursor>,
}

impl FindingsFilter {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(limit) = self.limit {
            if limit == 0 || limit > 20 {
                return Err("Limit must be between 1 and 20".to_string());
            }
        }
        Ok(())
    }
}

/// MCP tool call result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
    pub truncation: Option<TruncationInfo>,
}

impl<T> ToolResult<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            truncation: None,
        }
    }

    pub fn err(error: &str) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error.to_string()),
            truncation: None,
        }
    }
}
