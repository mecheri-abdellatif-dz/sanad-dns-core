//! Query Context for DNS Processing

use dns_protocol::dns_message::EcsOption;
use hickory_proto::op::{Message, MessageType, OpCode};
use hickory_proto::rr::RecordType;
use std::net::SocketAddr;
use std::sync::Arc;

/// Query processing context
#[derive(Debug, Clone)]
pub struct QueryContext {
    /// Client IP address
    pub client_addr: SocketAddr,
    /// Client identifiers (IP, MAC, etc.)
    pub client_ids: Vec<ClientIdentifier>,
    /// Client tags
    pub client_tags: Vec<String>,
    /// Protocol used (UDP, TCP, DoH, DoT, DoQ)
    pub protocol: super::DnsProtocol,
    /// TLS verified
    pub tls_verified: bool,
    /// EDNS Client Subnet
    pub ecs: Option<EcsOption>,
    /// Original query message
    pub query: Message,
    /// Timestamp
    pub timestamp: std::time::SystemTime,
}

/// Client identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ClientIdentifier {
    pub identifier_type: ClientIdentifierType,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClientIdentifierType {
    Ip,
    Ipv6,
    Mac,
    Username,
    DeviceId,
    Custom(String),
}

impl QueryContext {
    /// Create a new query context
    pub fn new(client_addr: SocketAddr, protocol: super::DnsProtocol, query: Message) -> Self {
        Self {
            client_addr,
            client_ids: Vec::new(),
            client_tags: Vec::new(),
            protocol,
            tls_verified: false,
            ecs: None,
            query,
            timestamp: std::time::SystemTime::now(),
        }
    }

    /// Add client identifier
    pub fn with_client_id(mut self, id: ClientIdentifier) -> Self {
        self.client_ids.push(id);
        self
    }

    /// Add client tag
    pub fn with_tag(mut self, tag: String) -> Self {
        self.client_tags.push(tag);
        self
    }

    /// Set TLS verified
    pub fn with_tls_verified(mut self, verified: bool) -> Self {
        self.tls_verified = verified;
        self
    }

    /// Set ECS
    pub fn with_ecs(mut self, ecs: EcsOption) -> Self {
        self.ecs = Some(ecs);
        self
    }

    /// Get client IP
    pub fn client_ip(&self) -> std::net::IpAddr {
        self.client_addr.ip()
    }

    /// Check if client has identifier of type
    pub fn has_identifier(&self, id_type: ClientIdentifierType) -> bool {
        self.client_ids
            .iter()
            .any(|id| id.identifier_type == id_type)
    }

    /// Get first identifier of type
    pub fn get_identifier(&self, id_type: ClientIdentifierType) -> Option<&ClientIdentifier> {
        self.client_ids
            .iter()
            .find(|id| id.identifier_type == id_type)
    }
}

impl Default for QueryContext {
    fn default() -> Self {
        Self::new(
            "0.0.0.0:0".parse().unwrap(),
            crate::DnsProtocol::Udp,
            Message::new(0, MessageType::Query, OpCode::Query),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::op::Message;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};

    #[test]
    fn test_query_context() {
        let ctx = QueryContext::new(
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1)), 12345),
            crate::DnsProtocol::Udp,
            Message::new(0, MessageType::Query, OpCode::Query),
        );

        assert_eq!(
            ctx.client_addr.ip(),
            IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1))
        );
        assert_eq!(ctx.protocol, crate::DnsProtocol::Udp);
    }

    #[test]
    fn test_client_identifier() {
        let id = ClientIdentifier {
            identifier_type: ClientIdentifierType::Ip,
            value: "192.168.1.1".to_string(),
        };

        let mut ctx = QueryContext::default();
        ctx = ctx.with_client_id(id);

        assert!(ctx.has_identifier(ClientIdentifierType::Ip));
        assert_eq!(
            ctx.get_identifier(ClientIdentifierType::Ip).unwrap().value,
            "192.168.1.1"
        );
    }
}
