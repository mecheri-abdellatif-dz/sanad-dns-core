//! SANAD-DNS Core DNS Engine
//!
//! Orchestrates the full DNS resolution pipeline:
//! 1. Request filtering (blocklists, parental control, safe search)
//! 2. Cache lookup (with serve-stale support)
//! 3. Policy evaluation (client-specific rules)
//! 4. Upstream resolution (with DNSSEC)
//! 5. Response caching and logging

pub mod engine;
pub mod pipeline;
pub mod context;

pub use dns_protocol::DnsProtocol;

use std::sync::Arc;
use anyhow::Result;
use hickory_proto::op::Message;
use std::time::SystemTime;

pub use crate::engine::DnsEngine;
pub use crate::context::QueryContext;
use crate::pipeline::Pipeline;

use dns_cache::DnsCache;
use dns_protocol::{DnsRequest, DnsResponse, RequestHandler};
use filter_index::FilterEngine;
use policy_engine::PolicyEngine;
use query_logger::QueryLogger;

/// Main DNS Engine that coordinates all components
pub struct SanadDnsEngine {
    engine: DnsEngine,
}

impl SanadDnsEngine {
    /// Create a new DNS engine from configuration
    pub async fn new(config: config_engine::SanadConfig) -> Result<Self> {
        let engine = DnsEngine::new(config).await?;
        Ok(Self { engine })
    }
    
    /// Process a DNS query
    pub async fn process(&self, request: Message, context: QueryContext) -> Result<Message> {
        self.engine.process(request, context).await
    }
    
    /// Get engine statistics
    pub fn stats(&self) -> EngineStats {
        self.engine.stats()
    }
    
    /// Reload configuration
    pub async fn reload_config(&self, config: config_engine::SanadConfig) -> Result<()> {
        self.engine.reload_config(config).await
    }

    /// Get the DNS cache
    pub fn cache(&self) -> Arc<DnsCache> {
        self.engine.cache()
    }

    /// Get the filter engine
    pub fn filter_engine(&self) -> Arc<FilterEngine> {
        self.engine.filter_engine()
    }

    /// Get the policy engine
    pub fn policy_engine(&self) -> Arc<PolicyEngine> {
        self.engine.policy_engine()
    }

    /// Get the query logger
    pub fn query_logger(&self) -> Arc<QueryLogger> {
        self.engine.query_logger()
    }
}

#[async_trait::async_trait]
impl RequestHandler for SanadDnsEngine {
    async fn handle(&self, request: DnsRequest) -> DnsResponse {
        let start = SystemTime::now();
        let context = QueryContext::new(
            request.client_addr,
            request.protocol,
            request.message.clone(),
        );
        let result = self.process(request.message, context).await;
        let elapsed = start.elapsed().unwrap_or_default();
        match result {
            Ok(message) => DnsResponse {
                message,
                protocol: request.protocol,
                elapsed,
                from_cache: false,
                dnssec_validated: false,
            },
            Err(_) => DnsResponse {
                message: Message::new(0, hickory_proto::op::MessageType::Response, hickory_proto::op::OpCode::Query),
                protocol: request.protocol,
                elapsed,
                from_cache: false,
                dnssec_validated: false,
            },
        }
    }
}

/// Engine statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct EngineStats {
    pub total_queries: u64,
    pub blocked: u64,
    pub allowed: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub upstream_queries: u64,
    pub upstream_failures: u64,
    pub dnssec_validations: u64,
    pub dnssec_failures: u64,
    pub avg_latency_ms: f64,
}

impl Default for EngineStats {
    fn default() -> Self {
        Self {
            total_queries: 0,
            blocked: 0,
            allowed: 0,
            cache_hits: 0,
            cache_misses: 0,
            upstream_queries: 0,
            upstream_failures: 0,
            dnssec_validations: 0,
            dnssec_failures: 0,
            avg_latency_ms: 0.0,
        }
    }
}

/// Query processing result
#[derive(Debug, Clone)]
pub enum QueryResult {
    /// Query was answered from cache
    Cached(Message),
    /// Query was resolved from upstream
    Resolved(Message),
    /// Query was blocked by filter
    Blocked(Message),
    /// Query was rewritten
    Rewritten(Message),
    /// Query resulted in an error
    Error(hickory_proto::op::ResponseCode),
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_engine_stats() {
        let stats = EngineStats::default();
        assert_eq!(stats.total_queries, 0);
    }
}