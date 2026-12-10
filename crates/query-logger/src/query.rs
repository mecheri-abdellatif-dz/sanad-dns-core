//! Query Log Entry Types

use chrono::{DateTime, Utc};
use dns_protocol::DnsProtocol;
use hickory_proto::rr::RecordType;
use serde::{Deserialize, Serialize};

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
    /// Create a new query log entry
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        client_ip: String,
        domain: String,
        qtype: RecordType,
        rcode: u16,
        latency_ms: u64,
        from_cache: bool,
        blocked: bool,
        protocol: DnsProtocol,
        client_id: Option<String>,
        tags: Vec<String>,
    ) -> Self {
        Self {
            timestamp: Utc::now(),
            client_ip,
            domain,
            qtype,
            rcode,
            latency_ms,
            from_cache,
            blocked,
            protocol,
            client_id,
            tags,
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
        let entry = QueryLogEntry::new(
            "192.168.1.1".to_string(),
            "example.com".to_string(),
            RecordType::A,
            0,
            50,
            true,
            false,
            DnsProtocol::Udp,
            None,
            Vec::new(),
        );

        assert_eq!(entry.domain, "example.com");
        assert_eq!(entry.qtype, RecordType::A);
    }
}
