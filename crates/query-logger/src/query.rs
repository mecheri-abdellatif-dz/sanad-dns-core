//! Query Log Entry Types

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use hickory_proto::rr::RecordType;
use config_engine::QueryLogConfig;
use dns_engine::{DnsProtocol, QueryResult};

/// Query log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryLogEntry {
    /// Timestamp of the query
    pub timestamp: DateTime<Utc>,
    /// Client IP address
    pub client_ip: String,
    /// Domain queried
    pub domain: String,
    /// Query type
    pub qtype: RecordType,
    /// Response code
    pub rcode: u16,
    /// Latency in milliseconds
    pub latency_ms: u64,
    /// Whether response was from cache
    pub from_cache: bool,
    /// Whether query was blocked
    pub blocked: bool,
    /// Protocol used
    pub protocol: DnsProtocol,
    /// Client identifier (optional)
    pub client_id: Option<String>,
    /// Tags (optional)
    pub tags: Vec<String>,
    /// Upstream server used (optional)
    pub upstream: Option<String>,
    /// DNSSEC validated (optional)
    pub dnssec_validated: Option<bool>,
}

impl QueryLogEntry {
    /// Create from query result
    pub fn from_result(
        result: &QueryResult,
        context: &dns_engine::context::QueryContext,
        latency_ms: u64,
    ) -> Self {
        let (domain, qtype, blocked, from_cache, rcode) = match result {
            QueryResult::Cached(msg) => (
                msg.queries().next().map(|q| q.name().to_string()).unwrap_or_default(),
                msg.queries().next().map(|q| q.query_type()).unwrap_or(RecordType::A),
                false,
                true,
                msg.response_code() as u16,
            ),
            QueryResult::Resolved(msg) => (
                msg.queries().next().map(|q| q.name().to_string()).unwrap_or_default(),
                msg.queries().next().map(|q| q.query_type()).unwrap_or(RecordType::A),
                false,
                false,
                msg.response_code() as u16,
            ),
            QueryResult::Blocked(msg) => (
                msg.queries().next().map(|q| q.name().to_string()).unwrap_or_default(),
                msg.queries().next().map(|q| q.query_type()).unwrap_or(RecordType::A),
                true,
                false,
                msg.response_code() as u16,
            ),
            QueryResult::Rewritten(msg) => (
                msg.queries().next().map(|q| q.name().to_string()).unwrap_or_default(),
                msg.queries().next().map(|q| q.query_type()).unwrap_or(RecordType::A),
                false,
                false,
                msg.response_code() as u16,
            ),
            QueryResult::Error(rc) => (
                context.query.queries().next().map(|q| q.name().to_string()).unwrap_or_default(),
                context.query.queries().next().map(|q| q.query_type()).unwrap_or(RecordType::A),
                true,
                false,
                *rc as u16,
            ),
        };
        
        Self {
            timestamp: Utc::now(),
            client_ip: context.client_addr.ip().to_string(),
            domain,
            qtype,
            rcode,
            latency_ms,
            from_cache,
            blocked,
            protocol: context.protocol,
            client_id: context.client_ids.first().map(|id| id.value.clone()),
            tags: context.client_tags.clone(),
            upstream: None,
            dnssec_validated: None,
        }
    }
}

/// Query log query parameters
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryLogParams {
    /// Maximum number of entries to return
    pub limit: Option<usize>,
    /// Offset for pagination
    pub offset: Option<usize>,
    /// Filter by client IP
    pub client_ip: Option<String>,
    /// Filter by domain (substring match)
    pub domain: Option<String>,
    /// Filter by response code
    pub rcode: Option<u16>,
    /// Start time (RFC3339)
    pub start_time: Option<String>,
    /// End time (RFC3339)
    pub end_time: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::rr::RecordType;
    
    #[test]
    fn test_query_log_entry() {
        let entry = QueryLogEntry {
            timestamp: Utc::now(),
            client_ip: "192.168.1.1".to_string(),
            domain: "example.com".to_string(),
            qtype: RecordType::A,
            rcode: 0,
            latency_ms: 50,
            from_cache: true,
            blocked: false,
            protocol: DnsProtocol::Udp,
            client_id: None,
            tags: Vec::new(),
            upstream: None,
            dnssec_validated: None,
        };
        
        assert_eq!(entry.domain, "example.com");
        assert_eq!(entry.qtype, RecordType::A);
    }
}