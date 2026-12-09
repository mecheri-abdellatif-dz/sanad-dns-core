//! Core DNS Engine Implementation

use std::sync::Arc;
use std::time::Instant;
use anyhow::{Context, Result};
use tracing::{debug, info, warn};
use hickory_proto::op::{Message, ResponseCode};
use hickory_proto::rr::RecordType;

use crate::pipeline::Pipeline;
use crate::context::QueryContext;
use crate::EngineStats;
use config_engine::SanadConfig;
use filter_index::FilterEngine;
use dns_cache::DnsCache;
use dns_resolver::DnsResolver;
use query_logger::QueryLogger;
use policy_engine::PolicyEngine;

/// DNS Engine - main processing component
pub struct DnsEngine {
    config: Arc<parking_lot::RwLock<SanadConfig>>,
    pipeline: Pipeline,
    filter_engine: Arc<FilterEngine>,
    cache: Arc<DnsCache>,
    resolver: Arc<DnsResolver>,
    query_logger: Arc<QueryLogger>,
    policy_engine: Arc<PolicyEngine>,
    stats: Arc<EngineStatsInner>,
}

#[derive(Debug, Default)]
struct EngineStatsInner {
    total_queries: std::sync::atomic::AtomicU64,
    blocked: std::sync::atomic::AtomicU64,
    allowed: std::sync::atomic::AtomicU64,
    cache_hits: std::sync::atomic::AtomicU64,
    cache_misses: std::sync::atomic::AtomicU64,
    upstream_queries: std::sync::atomic::AtomicU64,
    upstream_failures: std::sync::atomic::AtomicU64,
    dnssec_validations: std::sync::atomic::AtomicU64,
    dnssec_failures: std::sync::atomic::AtomicU64,
    total_latency_ms: std::sync::atomic::AtomicU64,
}

impl DnsEngine {
    pub async fn new(config: SanadConfig) -> Result<Self> {
        let config = Arc::new(parking_lot::RwLock::new(config));
        
        // Initialize filter engine
        let filter_engine = Arc::new(FilterEngine::new());
        
        // Load filter lists
        {
            let cfg = config.read();
            for list in &cfg.filtering.filter_lists {
                if let Some(url) = &list.url {
                    filter_engine.add_list_from_url(&list.name, url).await?;
                }
            }
            for rule in &cfg.filtering.custom_rules {
                filter_engine.add_rule(&rule)?;
            }
        }
        
        // Initialize cache
        let cache = Arc::new(DnsCache::new(
            config.read().dns.cache_size_mb as usize * 1024 * 1024 / 1000, // approximate entries
            16,
            dns_cache::TtlPolicy::default(),
        ));
        
        // Initialize resolver
        let resolver = Arc::new(DnsResolver::new(config.read().into()).await?);
        
        // Initialize query logger
        let query_logger = Arc::new(QueryLogger::new(config.read().query_log.clone()).await?);
        
        // Initialize policy engine
        let policy_engine = Arc::new(PolicyEngine::new(config.read().into()));
        
        // Initialize pipeline
        let pipeline = Pipeline::new(
            filter_engine.clone(),
            cache.clone(),
            resolver.clone(),
            query_logger.clone(),
            policy_engine.clone(),
        );
        
        let stats = Arc::new(EngineStatsInner::default());
        
        Ok(Self {
            config,
            pipeline,
            filter_engine,
            cache,
            resolver,
            query_logger,
            policy_engine,
            stats,
        })
    }
    
    /// Process a DNS query through the full pipeline
    pub async fn process(&self, request: Message, context: QueryContext) -> Result<Message> {
        let start = Instant::now();
        self.stats.total_queries.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        
        // Get client policy
        let policy = self.policy_engine.get_policy(&context).await;
        
        // Run pipeline
        let result = self.pipeline.run(request, context, policy).await?;
        
        // Update stats based on result
        match &result {
            crate::QueryResult::Cached(_) => {
                self.stats.cache_hits.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            crate::QueryResult::Resolved(_) => {
                self.stats.cache_misses.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                self.stats.upstream_queries.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            crate::QueryResult::Blocked(_) => {
                self.stats.blocked.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            crate::QueryResult::Rewritten(_) => {
                self.stats.allowed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            crate::QueryResult::Error(_) => {
                self.stats.upstream_failures.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
        
        let latency = start.elapsed().as_millis() as u64;
        self.stats.total_latency_ms.fetch_add(latency, std::sync::atomic::Ordering::Relaxed);
        
        // Log query
        if let Err(e) = self.query_logger.log(&result, &context, latency).await {
            warn!("Failed to log query: {}", e);
        }
        
        // Convert result to response message
        let response = match result {
            crate::QueryResult::Cached(msg) => msg,
            crate::QueryResult::Resolved(msg) => msg,
            crate::QueryResult::Blocked(msg) => msg,
            crate::QueryResult::Rewritten(msg) => msg,
            crate::QueryResult::Error(rcode) => Self::build_error_response(&request, rcode),
        };
        
        Ok(response)
    }
    
    fn build_error_response(request: &Message, rcode: ResponseCode) -> Message {
        let mut response = Message::new();
        response.set_id(request.id());
        response.set_message_type(hickory_proto::op::MessageType::Response);
        response.set_response_code(rcode);
        response.set_recursion_desired(request.recursion_desired());
        response.set_recursion_available(true);
        
        for question in request.queries() {
            response.add_query(question.clone());
        }
        
        response
    }
    
    pub fn stats(&self) -> EngineStats {
        let total = self.stats.total_queries.load(std::sync::atomic::Ordering::Relaxed);
        let latency = self.stats.total_latency_ms.load(std::sync::atomic::Ordering::Relaxed);
        
        EngineStats {
            total_queries: total,
            blocked: self.stats.blocked.load(std::sync::atomic::Ordering::Relaxed),
            allowed: self.stats.allowed.load(std::sync::atomic::Ordering::Relaxed),
            cache_hits: self.stats.cache_hits.load(std::sync::atomic::Ordering::Relaxed),
            cache_misses: self.stats.cache_misses.load(std::sync::atomic::Ordering::Relaxed),
            upstream_queries: self.stats.upstream_queries.load(std::sync::atomic::Ordering::Relaxed),
            upstream_failures: self.stats.upstream_failures.load(std::sync::atomic::Ordering::Relaxed),
            dnssec_validations: self.stats.dnssec_validations.load(std::sync::atomic::Ordering::Relaxed),
            dnssec_failures: self.stats.dnssec_failures.load(std::sync::atomic::Ordering::Relaxed),
            avg_latency_ms: if total > 0 { latency as f64 / total as f64 } else { 0.0 },
        }
    }
    
    pub async fn reload_config(&self, config: SanadConfig) -> Result<()> {
        // Update config
        *self.config.write() = config.clone();
        
        // Reload filter engine
        self.filter_engine.clear();
        for list in &config.filtering.filter_lists {
            if let Some(url) = &list.url {
                self.filter_engine.add_list_from_url(&list.name, url).await?;
            }
        }
        for rule in &config.filtering.custom_rules {
            self.filter_engine.add_rule(&rule)?;
        }
        
        // Update policy engine
        self.policy_engine.reload(config.clone());
        
        // Update query logger
        self.query_logger.reload(config.query_log.clone()).await?;
        
        info!("Configuration reloaded");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_build_error_response() {
        let mut request = Message::new();
        request.set_id(1234);
        
        let response = DnsEngine::build_error_response(&request, ResponseCode::ServFail);
        
        assert_eq!(response.id(), 1234);
        assert_eq!(response.response_code(), ResponseCode::ServFail);
    }
}