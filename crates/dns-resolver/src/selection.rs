//! Upstream Selection Strategies

use std::sync::Arc;
use std::time::Instant;
use rand::seq::SliceRandom;
use rand::thread_rng;
use hickory_proto::op::Message;
use tracing::debug;

use crate::UpstreamConfig;
use dns_protocol::upstream::UpstreamClient as ProtoUpstreamClient;

/// Upstream selection strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpstreamSelectionStrategy {
    /// Query all upstreams in parallel, return first successful response
    Parallel,
    /// Query upstreams in order, return first successful response
    Sequential,
    /// Query all upstreams in parallel, return fastest response
    Fastest,
    /// Randomly select one upstream
    Random,
    /// Select based on lowest latency (requires history)
    LowestLatency,
    /// Weighted random based on configured weights
    WeightedRandom,
}

/// Upstream client wrapper for selection
#[derive(Clone)]
pub struct UpstreamClient {
    pub config: UpstreamConfig,
    pub client: Arc<ProtoUpstreamClient>,
    pub stats: UpstreamStats,
}

#[derive(Debug, Clone, Default)]
pub struct UpstreamStats {
    pub queries: u64,
    pub successes: u64,
    pub failures: u64,
    pub total_latency_ms: u64,
    pub avg_latency_ms: f64,
}

impl UpstreamClient {
    pub fn new(config: UpstreamConfig, client: Arc<ProtoUpstreamClient>) -> Self {
        Self {
            config,
            client,
            stats: UpstreamStats::default(),
        }
    }
    
    pub fn record_success(&mut self, latency_ms: u64) {
        self.stats.queries += 1;
        self.stats.successes += 1;
        self.stats.total_latency_ms += latency_ms;
        self.stats.avg_latency_ms = self.stats.total_latency_ms as f64 / self.stats.successes as f64;
    }
    
    pub fn record_failure(&mut self) {
        self.stats.queries += 1;
        self.stats.failures += 1;
    }
    
    pub fn success_rate(&self) -> f64 {
        if self.stats.queries == 0 {
            1.0
        } else {
            self.stats.successes as f64 / self.stats.queries as f64
        }
    }
}

/// Upstream Selector
pub struct UpstreamSelector {
    clients: Vec<UpstreamClient>,
    strategy: UpstreamSelectionStrategy,
}

impl UpstreamSelector {
    pub fn new(configs: Vec<UpstreamConfig>, strategy: UpstreamSelectionStrategy) -> Self {
        // In a real implementation, clients would be created here
        // For now, create empty selector - clients are added via add_client
        Self {
            clients: Vec::new(),
            strategy,
        }
    }
    
    pub fn add_client(&mut self, client: UpstreamClient) {
        self.clients.push(client);
    }
    
    pub fn set_strategy(&mut self, strategy: UpstreamSelectionStrategy) {
        self.strategy = strategy;
    }
    
    /// Select upstreams for a query based on strategy
    pub fn select(&self, _request: &Message) -> Vec<&UpstreamClient> {
        match self.strategy {
            UpstreamSelectionStrategy::Parallel => self.select_parallel(),
            UpstreamSelectionStrategy::Sequential => self.select_sequential(),
            UpstreamSelectionStrategy::Fastest => self.select_fastest(),
            UpstreamSelectionStrategy::Random => self.select_random(),
            UpstreamSelectionStrategy::LowestLatency => self.select_lowest_latency(),
            UpstreamSelectionStrategy::WeightedRandom => self.select_weighted_random(),
        }
    }
    
    fn select_parallel(&self) -> Vec<&UpstreamClient> {
        self.clients.iter().collect()
    }
    
    fn select_sequential(&self) -> Vec<&UpstreamClient> {
        self.clients.iter().collect()
    }
    
    fn select_fastest(&self) -> Vec<&UpstreamClient> {
        self.clients.iter().collect()
    }
    
    fn select_random(&self) -> Vec<&UpstreamClient> {
        let mut clients: Vec<&UpstreamClient> = self.clients.iter().collect();
        clients.shuffle(&mut thread_rng());
        clients
    }
    
    fn select_lowest_latency(&self) -> Vec<&UpstreamClient> {
        let mut clients: Vec<&UpstreamClient> = self.clients.iter().collect();
        clients.sort_by(|a, b| {
            a.stats.avg_latency_ms
                .partial_cmp(&b.stats.avg_latency_ms)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        clients
    }
    
    fn select_weighted_random(&self) -> Vec<&UpstreamClient> {
        // Weighted random selection based on config weight
        let total_weight: u32 = self.clients.iter().map(|c| c.config.weight).sum();
        if total_weight == 0 {
            return self.select_random();
        }
        
        let mut clients: Vec<&UpstreamClient> = self.clients.iter().collect();
        clients.shuffle(&mut thread_rng());
        
        // Sort by weight (higher weight first)
        clients.sort_by(|a, b| b.config.weight.cmp(&a.config.weight));
        clients
    }
    
    /// Get all clients
    pub fn clients(&self) -> &[UpstreamClient] {
        &self.clients
    }
    
    /// Get client by name
    pub fn get_client(&self, name: &str) -> Option<&UpstreamClient> {
        self.clients.iter().find(|c| c.config.name == name)
    }
}

/// Parallel query executor
pub struct ParallelQueryExecutor;

impl ParallelQueryExecutor {
    /// Execute query against multiple upstreams in parallel
    pub async fn execute(
        clients: &[&UpstreamClient],
        request: &Message,
    ) -> Result<Message, Vec<anyhow::Error>> {
        use futures::future::select_all;
        
        let futures: Vec<_> = clients.iter()
            .map(|c| c.client.query(request))
            .collect();
        
        let (result, _, _) = select_all(futures).await;
        result.map_err(|e| vec![e])
    }
}

/// Sequential query executor
pub struct SequentialQueryExecutor;

impl SequentialQueryExecutor {
    /// Execute query against upstreams sequentially
    pub async fn execute(
        clients: &[&UpstreamClient],
        request: &Message,
    ) -> Result<Message, Vec<anyhow::Error>> {
        let mut errors = Vec::new();
        
        for client in clients {
            match client.client.query(request).await {
                Ok(response) => return Ok(response),
                Err(e) => {
                    debug!("Upstream {} failed: {}", client.config.name, e);
                    errors.push(e);
                }
            }
        }
        
        Err(errors)
    }
}

/// Fastest query executor
pub struct FastestQueryExecutor;

impl FastestQueryExecutor {
    /// Execute query against all upstreams, return fastest successful response
    pub async fn execute(
        clients: &[&UpstreamClient],
        request: &Message,
    ) -> Result<Message, Vec<anyhow::Error>> {
        use futures::future::{select_all, JoinAll};
        use futures::FutureExt;
        
        let futures: Vec<_> = clients.iter()
            .map(|c| {
                let start = Instant::now();
                let client = c.clone();
                let req = request.clone();
                
                async move {
                    let result = client.client.query(&req).await;
                    let latency = start.elapsed().as_millis() as u64;
                    (result, latency, client)
                }
            })
            .collect();
        
        // Wait for all and find fastest successful
        let results = futures::future::join_all(futures).await;
        
        let mut fastest: Option<(Message, u64)> = None;
        let mut errors = Vec::new();
        
        for (result, latency, client) in results {
            match result {
                Ok(response) => {
                    if fastest.is_none() || latency < fastest.as_ref().unwrap().1 {
                        fastest = Some((response, latency));
                    }
                }
                Err(e) => {
                    debug!("Upstream {} failed: {}", client.config.name, e);
                    errors.push(e);
                }
            }
        }
        
        if let Some((response, latency)) = fastest {
            debug!("Fastest response in {}ms", latency);
            Ok(response)
        } else {
            Err(errors)
        }
    }
}

/// Query executor factory
pub fn create_executor(
    strategy: UpstreamSelectionStrategy,
) -> Box<dyn QueryExecutor> {
    match strategy {
        UpstreamSelectionStrategy::Parallel => Box::new(ParallelQueryExecutor),
        UpstreamSelectionStrategy::Sequential => Box::new(SequentialQueryExecutor),
        UpstreamSelectionStrategy::Fastest => Box::new(FastestQueryExecutor),
        _ => Box::new(SequentialQueryExecutor), // Default fallback
    }
}

/// Query executor trait
#[async_trait::async_trait]
pub trait QueryExecutor: Send + Sync {
    async fn execute(
        &self,
        clients: &[&UpstreamClient],
        request: &Message,
    ) -> Result<Message, Vec<anyhow::Error>>;
}

#[async_trait::async_trait]
impl QueryExecutor for ParallelQueryExecutor {
    async fn execute(
        &self,
        clients: &[&UpstreamClient],
        request: &Message,
    ) -> Result<Message, Vec<anyhow::Error>> {
        ParallelQueryExecutor::execute(clients, request).await
    }
}

#[async_trait::async_trait]
impl QueryExecutor for SequentialQueryExecutor {
    async fn execute(
        &self,
        clients: &[&UpstreamClient],
        request: &Message,
    ) -> Result<Message, Vec<anyhow::Error>> {
        SequentialQueryExecutor::execute(clients, request).await
    }
}

#[async_trait::async_trait]
impl QueryExecutor for FastestQueryExecutor {
    async fn execute(
        &self,
        clients: &[&UpstreamClient],
        request: &Message,
    ) -> Result<Message, Vec<anyhow::Error>> {
        FastestQueryExecutor::execute(clients, request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::op::Message;
    use hickory_proto::rr::{Name, RecordType};
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    
    #[test]
    fn test_upstream_selection_strategy() {
        assert_eq!(UpstreamSelectionStrategy::Parallel as u8, 0);
        assert_eq!(UpstreamSelectionStrategy::Fastest as u8, 2);
        assert_eq!(UpstreamSelectionStrategy::Random as u8, 3);
    }
    
    #[test]
    fn test_upstream_stats() {
        let mut stats = UpstreamStats::default();
        
        stats.record_success(50);
        stats.record_success(30);
        stats.record_failure();
        
        assert_eq!(stats.queries, 3);
        assert_eq!(stats.successes, 2);
        assert_eq!(stats.failures, 1);
        assert!((stats.avg_latency_ms - 40.0).abs() < 0.01);
        assert!((stats.success_rate() - 2.0/3.0).abs() < 0.01);
    }
    
    #[test]
    fn test_upstream_selector() {
        let configs = vec![
            UpstreamConfig {
                name: "upstream1".to_string(),
                protocol: dns_protocol::DnsProtocol::Udp,
                address: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(1,1,1,1)), 53),
                hostname: None,
                tls_config: None,
                http_config: None,
                bootstrap: Vec::new(),
                timeout: std::time::Duration::from_secs(5),
                weight: 10,
                tags: Vec::new(),
            },
            UpstreamConfig {
                name: "upstream2".to_string(),
                protocol: dns_protocol::DnsProtocol::Udp,
                address: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(8,8,8,8)), 53),
                hostname: None,
                tls_config: None,
                http_config: None,
                bootstrap: Vec::new(),
                timeout: std::time::Duration::from_secs(5),
                weight: 5,
                tags: Vec::new(),
            },
        ];
        
        let selector = UpstreamSelector::new(configs, UpstreamSelectionStrategy::Parallel);
        assert_eq!(selector.clients().len(), 0); // No clients added yet
    }
}