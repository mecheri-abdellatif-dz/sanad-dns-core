//! Finding data structures

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::types::{
    Category, ComponentId, Confidence, FindingId, Severity, SourceLocation,
};

/// Complete diagnostic finding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub id: FindingId,
    pub report_id: Uuid,
    pub severity: Severity,
    pub confidence: Confidence,
    pub category: Category,
    pub component_id: ComponentId,
    pub component_name: String,
    pub affected_subsystem: String,
    pub title: String,
    pub observation: String,
    pub expected_baseline: Option<String>,
    pub actual_measurement: Option<String>,
    pub impact: String,
    pub evidence_refs: Vec<String>,
    pub source_locations: Vec<SourceLocation>,
    pub related_findings: Vec<FindingId>,
    pub recommended_investigation: Option<String>,
    pub reproduction_status: ReproductionStatus,
    pub timestamp: DateTime<Utc>,
    pub first_detected: DateTime<Utc>,
    pub last_detected: DateTime<Utc>,
    pub occurrence_count: u64,
    pub resolved: bool,
    pub resolved_at: Option<DateTime<Utc>>,
    pub resolution_notes: Option<String>,
}

impl Finding {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        report_id: Uuid,
        severity: Severity,
        confidence: Confidence,
        category: Category,
        component_id: ComponentId,
        title: &str,
        observation: &str,
        impact: &str,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: FindingId::new(),
            report_id,
            severity,
            confidence,
            category,
            component_id: component_id.clone(),
            component_name: component_id.full_name(),
            affected_subsystem: component_id.subsystem.clone(),
            title: title.to_string(),
            observation: observation.to_string(),
            expected_baseline: None,
            actual_measurement: None,
            impact: impact.to_string(),
            evidence_refs: Vec::new(),
            source_locations: Vec::new(),
            related_findings: Vec::new(),
            recommended_investigation: None,
            reproduction_status: ReproductionStatus::Unknown,
            timestamp: now,
            first_detected: now,
            last_detected: now,
            occurrence_count: 1,
            resolved: false,
            resolved_at: None,
            resolution_notes: None,
        }
    }

    pub fn with_baseline(mut self, expected: &str, actual: &str) -> Self {
        self.expected_baseline = Some(expected.to_string());
        self.actual_measurement = Some(actual.to_string());
        self
    }

    pub fn with_evidence(mut self, evidence_ids: Vec<String>) -> Self {
        self.evidence_refs = evidence_ids;
        self
    }

    pub fn with_source_location(mut self, location: SourceLocation) -> Self {
        self.source_locations.push(location);
        self
    }

    pub fn with_recommendation(mut self, investigation: &str) -> Self {
        self.recommended_investigation = Some(investigation.to_string());
        self
    }

    pub fn with_related(mut self, finding_ids: Vec<FindingId>) -> Self {
        self.related_findings = finding_ids;
        self
    }

    pub fn mark_resolved(&mut self, notes: &str) {
        self.resolved = true;
        self.resolved_at = Some(Utc::now());
        self.resolution_notes = Some(notes.to_string());
    }

    pub fn update_occurrence(&mut self) {
        self.occurrence_count += 1;
        self.last_detected = Utc::now();
    }

    /// Calculate priority score for sorting (higher = more important)
    pub fn priority_score(&self) -> f64 {
        let severity_weight = match self.severity {
            Severity::Critical => 100.0,
            Severity::High => 75.0,
            Severity::Medium => 50.0,
            Severity::Low => 25.0,
            Severity::Info => 10.0,
        };

        let confidence_weight = match self.confidence {
            Confidence::Verified => 1.0,
            Confidence::High => 0.8,
            Confidence::Medium => 0.6,
            Confidence::Low => 0.4,
        };

        let recency_bonus = if self.last_detected > Utc::now() - chrono::Duration::hours(1) {
            1.2
        } else if self.last_detected > Utc::now() - chrono::Duration::hours(24) {
            1.1
        } else {
            1.0
        };

        severity_weight * confidence_weight * recency_bonus
    }
}

/// Reproduction status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReproductionStatus {
    Unknown,
    Reproducible,
    NotReproducible,
    PartiallyReproducible,
    RequiresSpecificConditions,
}

/// Finding builder for fluent construction
pub struct FindingBuilder {
    finding: Finding,
}

impl FindingBuilder {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        report_id: Uuid,
        severity: Severity,
        confidence: Confidence,
        category: Category,
        component_id: ComponentId,
        title: &str,
        observation: &str,
        impact: &str,
    ) -> Self {
        Self {
            finding: Finding::new(
                report_id,
                severity,
                confidence,
                category,
                component_id,
                title,
                observation,
                impact,
            ),
        }
    }

    pub fn expected_baseline(mut self, expected: &str, actual: &str) -> Self {
        self.finding = self.finding.with_baseline(expected, actual);
        self
    }

    pub fn evidence(mut self, evidence_ids: Vec<String>) -> Self {
        self.finding = self.finding.with_evidence(evidence_ids);
        self
    }

    pub fn source_location(mut self, location: SourceLocation) -> Self {
        self.finding = self.finding.with_source_location(location);
        self
    }

    pub fn recommended_investigation(mut self, investigation: &str) -> Self {
        self.finding = self.finding.with_recommendation(investigation);
        self
    }

    pub fn related(mut self, finding_ids: Vec<FindingId>) -> Self {
        self.finding = self.finding.with_related(finding_ids);
        self
    }

    pub fn build(self) -> Finding {
        self.finding
    }
}
