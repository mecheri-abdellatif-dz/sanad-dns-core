//! SANAD-DNS Upstream Resolver
//!
//! Handles upstream DNS resolution with support for:
//! - Parallel/fastest/random/sequential upstream selection
//! - DNSSEC validation
//! - EDNS Client Subnet (ECS)
//! - Response caching integration

pub mod resolver;
pub mod dnssec;
pub mod selection;

use std::sync::Arc;
use anyhow::Result;
use hickory_proto::op::Message;
use hickory_proto::rr::Record;

use crate::resolver::{Resolver, ResolverConfig};
use crate::selection::{UpstreamSelector, UpstreamSelectionStrategy};
use crate::dnssec::DnssecValidator;

/// Main resolver interface
pub struct DnsResolver {
    resolver: Resolver,
    selector: UpstreamSelector,
    dnssec_validator: DnssecValidator,
}

impl DnsResolver {
    /// Create a new DNS resolver
    pub async fn new(config: ResolverConfig) -> Result<Self> {
        let selector = UpstreamSelector::new(config.upstreams.clone(), config.strategy);
        let dnssec_validator = DnssecValidator::new(config.dnssec_config.clone());
        let resolver = Resolver::new(config).await?;
        
        Ok(Self {
            resolver,
            selector,
            dnssec_validator,
        })
    }
    
    /// Resolve a DNS query
    pub async fn resolve(&self, request: &Message) -> Result<Message> {
        // Select upstream(s)
        let upstreams = self.selector.select(&request);
        
        // Try each upstream based on strategy
        let response = self.resolver.query(upstreams, request).await?;
        
        // Validate DNSSEC if requested
        if self.dnssec_validator.is_enabled() {
            self.dnssec_validator.validate(&response)?;
        }
        
        Ok(response)
    }
    
    /// Get resolver statistics
    pub fn stats(&self) -> ResolverStats {
        self.resolver.stats()
    }
}

/// Resolver statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct ResolverStats {
    pub total_queries: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub upstream_failures: u64,
    pub dnssec_failures: u64,
    pub avg_latency_ms: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_resolver_stats() {
        let stats = ResolverStats {
            total_queries: 100,
            cache_hits: 80,
            cache_misses: 20,
            upstream_failures: 2,
            dnssec_failures: 1,
            avg_latency_ms: 25.5,
        };
        
        assert_eq!(stats.total_queries, 100);
    }
}