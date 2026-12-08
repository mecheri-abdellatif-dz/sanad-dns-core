//! DNS Engine Core
//!
//! The main DNS processing engine that coordinates all components:
//! - DNS Protocol handling (UDP, TCP, DoH, DoT, DoQ)
//! - Upstream resolution and routing
//! - DNS caching
//! - Filter engine integration
//! - Query logging and statistics

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use hickory_proto::op::{Message, MessageType, OpCode, ResponseCode};
use hickory_proto::rr::{Name, RecordType};
use parking_lot::RwLock;
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

use crate::request_handler::DnsRequestHandler;
use filter_index::{FilterIndex, FilterSnapshot};

/// DNS Engine configuration
#[derive(Debug, Clone)]
pub struct DnsEngineConfig {
    /// Listen addresses for UDP
    pub udp_listen: Vec<SocketAddr>,
    /// Listen addresses for TCP
    pub tcp_listen: Vec<SocketAddr>,
    /// Maximum UDP packet size
    pub max_udp_size: usize,
    /// Query timeout
    pub query_timeout: Duration,
    /// Enable DNSSEC validation
    pub enable_dnssec: bool,
    /// Maximum concurrent queries
    pub max_concurrent_queries: usize,
}

impl Default for DnsEngineConfig {
    fn default() -> Self {
        Self {
            udp_listen: vec!["0.0.0.0:53".parse().unwrap(), "[::]:53".parse().unwrap()],
            tcp_listen: vec!["0.0.0.0:53".parse().unwrap(), "[::]:53".parse().unwrap()],
            max_udp_size: 512,
            query_timeout: Duration::from_secs(5),
            enable_dnssec: false,
            max_concurrent_queries: 10000,
        }
    }
}

/// DNS Query context
#[derive(Debug, Clone)]
pub struct QueryContext {
    /// Client IP address
    pub client_addr: SocketAddr,
    /// Query ID
    pub query_id: u16,
    /// Query timestamp
    pub timestamp: std::time::Instant,
    /// Whether query is over TCP
    pub is_tcp: bool,
    /// Whether query is over TLS (DoT/DoH)
    pub is_tls: bool,
    /// Client identifier (for policy matching)
    pub client_id: Option<String>,
}

/// DNS Response context
#[derive(Debug, Clone)]
pub struct ResponseContext {
    /// Original query context
    pub query_ctx: QueryContext,
    /// Response processing time
    pub processing_time: Duration,
    /// Whether response was from cache
    pub from_cache: bool,
    /// Whether response was filtered/blocked
    pub filtered: bool,
    /// Filter rule that matched (if any)
    pub matched_rule: Option<String>,
    /// Upstream server used
    pub upstream_used: Option<String>,
    /// DNSSEC validation result
    pub dnssec_valid: Option<bool>,
}

/// Core DNS Engine
pub struct DnsEngine {
    config: DnsEngineConfig,
    request_handler: Arc<DnsRequestHandler>,
    filter_snapshot: Arc<FilterSnapshot>,
    query_sender: mpsc::UnboundedSender<(Message, QueryContext, mpsc::UnboundedSender<Message>)>,
    stats: Arc<RwLock<EngineStats>>,
    running: Arc<std::sync::atomic::AtomicBool>,
}

/// Engine statistics
#[derive(Debug, Default, Clone)]
pub struct EngineStats {
    pub total_queries: u64,
    pub udp_queries: u64,
    pub tcp_queries: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub filtered_queries: u64,
    pub upstream_queries: u64,
    pub upstream_errors: u64,
    pub dnssec_validations: u64,
    pub dnssec_failures: u64,
    pub total_latency_us: u64,
    pub errors: u64,
}

impl DnsEngine {
    /// Create a new DNS engine
    pub fn new(
        config: DnsEngineConfig,
        request_handler: Arc<DnsRequestHandler>,
        filter_snapshot: Arc<FilterSnapshot>,
    ) -> (Self, mpsc::UnboundedReceiver<(Message, QueryContext, mpsc::UnboundedSender<Message>)>) {
        let (query_sender, query_receiver) = mpsc::unbounded_channel();
        
        let engine = Self {
            config,
            request_handler,
            filter_snapshot,
            query_sender,
            stats: Arc::new(RwLock::new(EngineStats::default())),
            running: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        };
        
        (engine, query_receiver)
    }
    
    /// Start the DNS engine
    pub async fn start(&self) -> Result<()> {
        info!("Starting SANAD-DNS engine");
        self.running.store(true, std::sync::atomic::Ordering::Release);
        info!("SANAD-DNS engine started successfully");
        Ok(())
    }
    
    /// Stop the DNS engine
    pub async fn stop(&self) -> Result<()> {
        info!("Stopping SANAD-DNS engine");
        self.running.store(false, std::sync::atomic::Ordering::Release);
        info!("SANAD-DNS engine stopped");
        Ok(())
    }
    
    /// Process a DNS query
    pub async fn process_query(
        &self,
        mut query: Message,
        ctx: QueryContext,
    ) -> Result<Message> {
        let start_time = std::time::Instant::now();
        
        // Update stats
        {
            let mut stats = self.stats.write();
            stats.total_queries += 1;
            if ctx.is_tcp {
                stats.tcp_queries += 1;
            } else {
                stats.udp_queries += 1;
            }
        }
        
        // Extract query information
        let query_name = query.query().map(|q| q.name().to_string()).unwrap_or_default();
        let query_type = query.query().map(|q| q.query_type()).unwrap_or(RecordType::A);
        
        debug!("Processing query: {} {:?} from {}", query_name, query_type, ctx.client_addr);
        
        // Check filter engine
        let filter_snapshot = self.filter_snapshot.load();
        let filter_index = filter_snapshot.load();
        
        // Check if domain is blocked
        if let Ok(Some(filter_action)) = filter_index.lookup(&query_name).await {
            // Domain is filtered
            let mut stats = self.stats.write();
            stats.filtered_queries += 1;
            
            // Return blocked response (NXDOMAIN or empty)
            let mut response = Message::new();
            response.set_id(query.id());
            response.set_message_type(MessageType::Response);
            response.set_op_code(OpCode::Query);
            response.set_response_code(hickory_proto::op::ResponseCode::NXDomain);
            response.set_recursion_desired(true);
            response.set_recursion_available(true);
            
            // Update stats
            {
                let mut stats = self.stats.write();
                stats.total_latency_us += start_time.elapsed().as_micros() as u64;
            }
            
            return Ok(response);
        }
        
        // Check cache
        let cache_key = format!("{}:{:?}", query_name, query_type);
        if let Some(cached_response) = self.request_handler.check_cache(&cache_key).await {
            let mut stats = self.stats.write();
            stats.cache_hits += 1;
            stats.total_latency_us += start_time.elapsed().as_micros() as u64;
            return Ok(cached_response);
        }
        
        let mut stats = self.stats.write();
        stats.cache_misses += 1;
        drop(stats);
        
        // Forward to upstream
        let response = self.request_handler.resolve_upstream(query, ctx).await?;
        
        // Update stats
        {
            let mut stats = self.stats.write();
            stats.upstream_queries += 1;
            stats.total_latency_us += start_time.elapsed().as_micros() as u64;
        }
        
        Ok(response)
    }
    
    /// Get current statistics
    pub fn stats(&self) -> EngineStats {
        self.stats.read().clone()
    }
    
    /// Reset statistics
    pub fn reset_stats(&self) {
        *self.stats.write() = EngineStats::default();
    }
    
    /// Check if engine is running
    pub fn is_running(&self) -> bool {
        self.running.load(std::sync::atomic::Ordering::Acquire)
    }
    
    /// Get query sender for external use
    pub fn query_sender(&self) -> mpsc::UnboundedSender<(Message, QueryContext, mpsc::UnboundedSender<Message>)> {
        self.query_sender.clone()
    }
}

impl Default for DnsEngine {
    fn default() -> Self {
        let config = DnsEngineConfig::default();
        let (engine, _) = Self::new(config, Arc::new(DnsRequestHandler::new()), Arc::new(FilterSnapshot::new()));
        engine
    }
}
