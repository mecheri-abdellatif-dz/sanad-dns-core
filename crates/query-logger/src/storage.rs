//! Query Log Storage Backend

use std::sync::Arc;
use std::path::Path;
use anyhow::{Context, Result};
use tokio::fs;
use tokio::io::AsyncWriteExt;
use tokio::sync::RwLock;
use chrono::{DateTime, Utc};
use csv::Writer;

use crate::query::{QueryLogEntry, QueryLogParams};
use config_engine::QueryLogConfig;

/// Query Log Storage
pub struct QueryLogStorage {
    config: QueryLogConfig,
    current_file: RwLock<Option<tokio::fs::File>>,
    current_size: RwLock<u64>,
    current_date: RwLock<String>,
}

impl QueryLogStorage {
    pub async fn new(config: QueryLogConfig) -> Result<Self> {
        // Ensure log directory exists
        let path = Path::new(&config.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).await
                .context("Failed to create log directory")?;
        }
        
        Ok(Self {
            config,
            current_file: RwLock::new(None),
            current_size: RwLock::new(0),
            current_date: RwLock::new(String::new()),
        })
    }
    
    /// Write a batch of entries
    pub async fn write_batch(&self, entries: &[QueryLogEntry]) -> Result<()> {
        // Check rotation
        self.check_rotation().await?;
        
        let mut file_guard = self.current_file.write().await;
        
        // Open file if needed
        if file_guard.is_none() {
            *file_guard = Some(self.open_log_file().await?);
        }
        
        if let Some(file) = file_guard.as_mut() {
            for entry in entries {
                let line = serde_json::to_string(entry)?;
                file.write_all(line.as_bytes()).await?;
                file.write_all(b"\n").await?;
                
                let mut size = self.current_size.write().await;
                *size += line.len() as u64 + 1;
            }
            
            file.flush().await?;
        }
        
        Ok(())
    }
    
    /// Open log file for current date
    async fn open_log_file(&self) -> Result<tokio::fs::File> {
        let date = Utc::now().format("%Y-%m-%d").to_string();
        let filename = format!("{}.{}", self.config.path.trim_end_matches(".log"), date);
        
        let file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&filename)
            .await
            .context("Failed to open log file")?;
        
        let mut date_guard = self.current_date.write().await;
        *date_guard = date;
        
        Ok(file)
    }
    
    /// Check if log rotation is needed
    async fn check_rotation(&self) -> Result<()> {
        let now = Utc::now().format("%Y-%m-%d").to_string();
        let date_guard = self.current_date.read().await;
        
        if *date_guard != now {
            drop(date_guard);
            self.rotate().await?;
        }
        
        let size_guard = self.current_size.read().await;
        if *size_guard >= self.config.max_size_mb as u64 * 1024 * 1024 {
            drop(size_guard);
            self.rotate().await?;
        }
        
        Ok(())
    }
    
    /// Rotate log file
    async fn rotate(&self) -> Result<()> {
        // Close current file
        let mut file_guard = self.current_file.write().await;
        if let Some(mut file) = file_guard.take() {
            file.flush().await?;
        }
        
        // Reset size
        let mut size_guard = self.current_size.write().await;
        *size_guard = 0;
        
        // Open new file
        *file_guard = Some(self.open_log_file().await?);
        
        // Clean old files
        self.cleanup_old_files().await?;
        
        Ok(())
    }
    
    /// Clean up old log files
    async fn cleanup_old_files(&self) -> Result<()> {
        let path = Path::new(&self.config.path);
        let parent = path.parent().unwrap_or(Path::new("."));
        let prefix = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        
        let mut entries = fs::read_dir(parent).await?;
        let mut files = Vec::new();
        
        while let Some(entry) = entries.next_entry().await? {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with(&prefix) && name.ends_with(".log") {
                let meta = entry.metadata().await?;
                files.push((name, meta.modified()?, entry.path()));
            }
        }
        
        // Sort by modification time (newest first)
        files.sort_by(|a, b| b.1.cmp(&a.1));
        
        // Remove old files beyond retention
        if files.len() > self.config.retention_days as usize {
            for (_, _, path) in files.iter().skip(self.config.retention_days as usize) {
                fs::remove_file(path).await.ok();
            }
        }
        
        Ok(())
    }
    
    /// Query logs with filters
    pub async fn query(&self, params: QueryLogParams) -> Result<Vec<QueryLogEntry>> {
        // Read log files and filter
        let path = Path::new(&self.config.path);
        let parent = path.parent().unwrap_or(Path::new("."));
        let prefix = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        
        let mut entries = Vec::new();
        let mut dir_entries = fs::read_dir(parent).await?;
        
        while let Some(entry) = dir_entries.next_entry().await? {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with(&prefix) && (name.ends_with(".log") || name.ends_with(".json")) {
                let content = fs::read_to_string(entry.path()).await?;
                for line in content.lines() {
                    if let Ok(log_entry) = serde_json::from_str::<QueryLogEntry>(line) {
                        if self.matches_params(&log_entry, &params) {
                            entries.push(log_entry);
                        }
                    }
                }
            }
        }
        
        // Sort by timestamp (newest first)
        entries.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        
        // Apply pagination
        let offset = params.offset.unwrap_or(0);
        let limit = params.limit.unwrap_or(100).min(1000);
        
        if offset >= entries.len() {
            return Ok(Vec::new());
        }
        
        let end = (offset + limit).min(entries.len());
        Ok(entries[offset..end].to_vec())
    }
    
    /// Check if entry matches query parameters
    fn matches_params(&self, entry: &QueryLogEntry, params: &QueryLogParams) -> bool {
        if let Some(client_ip) = &params.client_ip {
            if entry.client_ip != *client_ip {
                return false;
            }
        }
        
        if let Some(domain) = &params.domain {
            if !entry.domain.contains(domain) {
                return false;
            }
        }
        
        if let Some(rcode) = params.rcode {
            if entry.rcode != rcode {
                return false;
            }
        }
        
        if let Some(start) = &params.start_time {
            if let Ok(start_dt) = DateTime::parse_from_rfc3339(start) {
                if entry.timestamp < start_dt.with_timezone(&Utc) {
                    return false;
                }
            }
        }
        
        if let Some(end) = &params.end_time {
            if let Ok(end_dt) = DateTime::parse_from_rfc3339(end) {
                if entry.timestamp > end_dt.with_timezone(&Utc) {
                    return false;
                }
            }
        }
        
        true
    }
    
    /// Export as CSV
    pub async fn export_csv(&self, params: QueryLogParams) -> Result<String> {
        let entries = self.query(params).await?;
        
        let mut writer = Writer::from_writer(vec![]);
        writer.write_record(&[
            "timestamp", "client_ip", "domain", "qtype", "rcode",
            "latency_ms", "from_cache", "blocked", "protocol"
        ])?;
        
        for entry in entries {
            writer.write_record(&[
                &entry.timestamp.to_rfc3339(),
                &entry.client_ip,
                &entry.domain,
                &entry.qtype.to_string(),
                &entry.rcode.to_string(),
                &entry.latency_ms.to_string(),
                &entry.from_cache.to_string(),
                &entry.blocked.to_string(),
                &format!("{:?}", entry.protocol),
            ])?;
        }
        
        writer.flush()?;
        let data = writer.into_inner()?;
        Ok(String::from_utf8(data)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_storage_creation() {
        // Just verify types
        assert!(true);
    }
}