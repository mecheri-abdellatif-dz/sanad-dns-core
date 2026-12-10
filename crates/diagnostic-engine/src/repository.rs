//! Diagnostic data repository

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use chrono::{DateTime, Utc};
use dashmap::DashMap;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Finding, FindingId, Evidence, ComponentId, ComponentHealth, TruncationInfo};

/// Repository configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepositoryConfig {
    pub max_findings: usize,
    pub max_evidence: usize,
    pub max_reports: usize,
    pub retention_days: u32,
    pub cleanup_interval_hours: u64,
}

impl Default for RepositoryConfig {
    fn default() -> Self {
        Self {
            max_findings: 10000,
            max_evidence: 5000,
            max_reports: 1000,
            retention_days: 30,
            cleanup_interval_hours: 24,
        }
    }
}

/// Diagnostic repository
pub struct DiagnosticRepository {
    config: RepositoryConfig,
    findings: DashMap<FindingId, Finding>,
    evidence: DashMap<String, Evidence>,
    reports: DashMap<Uuid, DiagnosticReport>,
    component_index: DashMap<ComponentId, Vec<FindingId>>,
    category_index: DashMap<String, Vec<FindingId>>,
    severity_index: DashMap<String, Vec<FindingId>>,
    active_findings: DashMap<FindingId, ()>,
    stats: Arc<RwLock<RepositoryStats>>,
}

/// Repository statistics
#[derive(Debug, Default, Clone, Serialize)]
pub struct RepositoryStats {
    pub total_findings: u64,
    pub active_findings: u64,
    pub resolved_findings: u64,
    pub total_evidence: u64,
    pub total_reports: u64,
    pub storage_bytes: u64,
    pub last_cleanup: Option<DateTime<Utc>>,
}

/// Diagnostic report stored in repository
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticReport {
    pub id: Uuid,
    pub metadata: super::ReportMetadata,
    pub summary: String,
    pub finding_ids: Vec<FindingId>,
    pub evidence_ids: Vec<Uuid>,
    pub recommendations: Vec<super::Recommendation>,
    pub truncation: TruncationInfo,
}

impl DiagnosticRepository {
    pub fn new(config: RepositoryConfig) -> Self {
        let repo = Self {
            config: config.clone(),
            findings: DashMap::new(),
            evidence: DashMap::new(),
            reports: DashMap::new(),
            component_index: DashMap::new(),
            category_index: DashMap::new(),
            severity_index: DashMap::new(),
            active_findings: DashMap::new(),
            stats: Arc::new(RwLock::new(RepositoryStats::default())),
        };
        
        // Spawn cleanup task
        repo.spawn_cleanup_task();
        repo
    }
    
    fn spawn_cleanup_task(&self) {
        let config = self.config.clone();
        let findings = self.findings.clone();
        let evidence = self.evidence.clone();
        let reports = self.reports.clone();
        let stats = self.stats.clone();
        let active_findings = self.active_findings.clone();
        let component_index = self.component_index.clone();
        let category_index = self.category_index.clone();
        let severity_index = self.severity_index.clone();
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(config.cleanup_interval_hours * 3600));
            loop {
                interval.tick().await;
                Self::cleanup(
                    &config,
                    &findings,
                    &evidence,
                    &reports,
                    &component_index,
                    &category_index,
                    &severity_index,
                    &active_findings,
                    &stats,
                ).await;
            }
        });
    }
    
    async fn cleanup(
        config: &RepositoryConfig,
        findings: &DashMap<FindingId, Finding>,
        evidence: &DashMap<String, Evidence>,
        reports: &DashMap<Uuid, DiagnosticReport>,
        component_index: &DashMap<ComponentId, Vec<FindingId>>,
        category_index: &DashMap<String, Vec<FindingId>>,
        severity_index: &DashMap<String, Vec<FindingId>>,
        active_findings: &DashMap<FindingId, ()>,
        stats: &Arc<RwLock<RepositoryStats>>,
    ) {
        let cutoff = Utc::now() - chrono::Duration::days(config.retention_days as i64);
        let mut removed_findings = 0;
        let mut removed_evidence = 0;
        let mut removed_reports = 0;
        
        // Clean old findings
        let finding_ids: Vec<FindingId> = findings.iter()
            .filter(|f| f.last_detected < cutoff && f.resolved)
            .map(|f| *f.key())
            .collect();
        
        for id in finding_ids {
            if let Some((_, finding)) = findings.remove(&id) {
                // Remove from indexes
                if let Some(mut comp_vec) = component_index.get_mut(&finding.component_id) {
                    comp_vec.retain(|fid| *fid != id);
                }
                if let Some(mut cat_vec) = category_index.get_mut(&finding.category.to_string()) {
                    cat_vec.retain(|fid| *fid != id);
                }
                if let Some(mut sev_vec) = severity_index.get_mut(&finding.severity.to_string()) {
                    sev_vec.retain(|fid| *fid != id);
                }
                active_findings.remove(&id);
                removed_findings += 1;
                
                // Remove associated evidence
                for ev_id in &finding.evidence_refs {
                    evidence.remove(ev_id);
                    removed_evidence += 1;
                }
            }
        }
        
        // Clean old reports
        let report_ids: Vec<Uuid> = reports.iter()
            .filter(|r| r.metadata.timestamp < cutoff)
            .map(|r| *r.key())
            .collect();
        
        for id in report_ids {
            reports.remove(&id);
            removed_reports += 1;
        }
        
        // Update stats
        let mut s = stats.write();
        s.total_findings = findings.len() as u64;
        s.active_findings = active_findings.len() as u64;
        s.resolved_findings = findings.iter().filter(|f| f.resolved).count() as u64;
        s.total_evidence = evidence.len() as u64;
        s.total_reports = reports.len() as u64;
        s.last_cleanup = Some(Utc::now());
        
        tracing::debug!("Repository cleanup: removed {} findings, {} evidence, {} reports", 
            removed_findings, removed_evidence, removed_reports);
    }
    
    /// Store a finding
    pub fn store_finding(&self, finding: Finding) -> Result<FindingId> {
        let id = finding.id;
        
        // Check capacity
        if self.findings.len() >= self.config.max_findings {
            // Remove oldest resolved finding
            self.evict_oldest_resolved();
        }
        
        // Update indexes
        self.component_index
            .entry(finding.component_id.clone())
            .or_default()
            .push(id);
        
        self.category_index
            .entry(finding.category.to_string())
            .or_default()
            .push(id);
        
        self.severity_index
            .entry(finding.severity.to_string())
            .or_default()
            .push(id);
        
        if !finding.resolved {
            self.active_findings.insert(id, ());
        }
        
        self.findings.insert(id, finding);
        
        // Update stats
        let mut s = self.stats.write();
        s.total_findings = self.findings.len() as u64;
        s.active_findings = self.active_findings.len() as u64;
        
        Ok(id)
    }
    
    fn evict_oldest_resolved(&self) {
        if let Some((id, _)) = self.findings.iter()
            .filter(|f| f.resolved)
            .min_by_key(|f| f.first_detected)
            .map(|f| (*f.key(), f.value().clone()))
        {
            self.remove_finding(&id);
        }
    }
    
    /// Remove a finding and its evidence
    pub fn remove_finding(&self, id: &FindingId) -> bool {
        if let Some((_, finding)) = self.findings.remove(id) {
            for ev_id in &finding.evidence_refs {
                self.evidence.remove(ev_id);
            }
            self.active_findings.remove(id);
            
            // Update indexes
            if let Some(mut vec) = self.component_index.get_mut(&finding.component_id) {
                vec.retain(|fid| fid != id);
            }
            if let Some(mut vec) = self.category_index.get_mut(&finding.category.to_string()) {
                vec.retain(|fid| fid != id);
            }
            if let Some(mut vec) = self.severity_index.get_mut(&finding.severity.to_string()) {
                vec.retain(|fid| fid != id);
            }
            
            // Update stats
            let mut s = self.stats.write();
            s.total_findings = self.findings.len() as u64;
            s.active_findings = self.active_findings.len() as u64;
            
            true
        } else {
            false
        }
    }
    
    /// Get a finding by ID
    pub fn get_finding(&self, id: &FindingId) -> Option<Finding> {
        self.findings.get(id).map(|f| f.clone())
    }
    
    /// Store evidence
    pub fn store_evidence(&self, evidence: Evidence) -> Result<String> {
        if self.evidence.len() >= self.config.max_evidence {
            // Remove oldest evidence
            if let Some((id, _)) = self.evidence.iter()
                .min_by_key(|e| e.value().timestamp.clone())
                .map(|e| (e.key().clone(), e.value().clone()))
            {
                self.evidence.remove(&id);
            }
        }
        
        let id = evidence.id.clone();
        self.evidence.insert(id.clone(), evidence);
        
        let mut s = self.stats.write();
        s.total_evidence = self.evidence.len() as u64;
        
        Ok(id)
    }
    
    /// Get evidence by ID
    pub fn get_evidence(&self, id: &str) -> Option<Evidence> {
        self.evidence.get(id).map(|e| e.clone())
    }
    
    /// Get evidence for a finding
    pub fn get_finding_evidence(&self, finding_id: &FindingId) -> Vec<Evidence> {
        if let Some(finding) = self.findings.get(finding_id) {
            finding.evidence_refs.iter()
                .filter_map(|id| self.evidence.get(id).map(|e| e.clone()))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Query findings with filter
    pub fn query_findings(&self, filter: super::types::FindingsFilter) -> Vec<Finding> {
        let mut results: Vec<Finding> = self.findings.iter()
            .filter(|f| self.matches_filter(f.value(), &filter))
            .map(|f| f.clone())
            .collect();
        
        // Sort by priority score (highest first)
        results.sort_by(|a, b| b.priority_score().partial_cmp(&a.priority_score()).unwrap());
        
        // Apply limit
        let limit = filter.limit.unwrap_or(20).min(20);
        results.truncate(limit);
        
        results
    }
    
    fn matches_filter(&self, finding: &Finding, filter: &super::types::FindingsFilter) -> bool {
        if let Some(severities) = &filter.severity {
            if !severities.contains(&finding.severity) {
                return false;
            }
        }
        
        if let Some(categories) = &filter.category {
            if !categories.contains(&finding.category) {
                return false;
            }
        }
        
        if let Some(component) = &filter.component {
            if !finding.component_id.full_name().contains(component) {
                return false;
            }
        }
        
        if let Some(confidence) = &filter.confidence_min {
            if finding.confidence < *confidence {
                return false;
            }
        }
        
        if let Some(since) = &filter.since {
            if finding.timestamp < *since {
                return false;
            }
        }
        
        if let Some(until) = &filter.until {
            if finding.timestamp > *until {
                return false;
            }
        }
        
        if let Some(resolved) = &filter.resolved {
            if finding.resolved != *resolved {
                return false;
            }
        }
        
        true
    }
    
    /// Get active findings count by severity
    pub fn get_severity_counts(&self) -> HashMap<String, usize> {
        let mut counts = HashMap::new();
        for finding in self.findings.iter() {
            if !finding.resolved {
                *counts.entry(finding.severity.to_string()).or_insert(0) += 1;
            }
        }
        counts
    }
    
    /// Store a report
    pub fn store_report(&self, report: DiagnosticReport) -> Result<Uuid> {
        if self.reports.len() >= self.config.max_reports {
            // Remove oldest report
            if let Some((id, _)) = self.reports.iter()
                .min_by_key(|r| r.metadata.timestamp)
                .map(|r| (*r.key(), r.value().clone()))
            {
                self.reports.remove(&id);
            }
        }
        
        let id = report.id;
        self.reports.insert(id, report);
        
        let mut s = self.stats.write();
        s.total_reports = self.reports.len() as u64;
        
        Ok(id)
    }
    
    /// Get a report by ID
    pub fn get_report(&self, id: &Uuid) -> Option<DiagnosticReport> {
        self.reports.get(id).map(|r| r.clone())
    }
    
    /// Get latest report
    pub fn get_latest_report(&self) -> Option<DiagnosticReport> {
        self.reports.iter()
            .max_by_key(|r| r.metadata.timestamp)
            .map(|r| r.clone())
    }
    
    /// Get repository stats
    pub fn stats(&self) -> RepositoryStats {
        self.stats.read().clone()
    }
    
    /// Get component health overview
    pub fn get_component_health(&self) -> Vec<ComponentHealth> {
        // This would be populated by the diagnostic engine
        Vec::new()
    }
}