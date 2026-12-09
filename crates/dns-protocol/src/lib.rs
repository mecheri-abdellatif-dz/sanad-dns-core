//! SANAD-DNS Protocol Handling
//!
//! Implements DNS over UDP, TCP, DoH (HTTPS), DoT (TLS), and DoQ (QUIC).
//! Provides unified interface for all DNS transport protocols.

pub mod dns_message;
pub mod udp_server;
pub mod tcp_server;
pub mod doh_server;
pub mod dot_server;
pub mod doq_server;
pub mod upstream;
pub mod codec;

use std::sync::Arc;
use anyhow::Result;
use hickory_proto::rr::Record;
use hickory_proto::op::{Message, MessageType, OpCode, ResponseCode};

use crate::upstream::{UpstreamClient, UpstreamConfig};

/// DNS Protocol type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DnsProtocol {
    Udp,
    Tcp,
    DoH,
    DoT,
    DoQ,
}

/// DNS request context
#[derive(Debug, Clone)]
pub struct DnsRequest {
    pub message: Message,
    pub protocol: DnsProtocol,
    pub client_addr: std::net::SocketAddr,
    pub local_addr: std::net::SocketAddr,
    pub tls_verified: bool,
    pub ecs: Option<crate::dns_message::EcsOption>,
}

/// DNS response context
#[derive(Debug, Clone)]
pub struct DnsResponse {
    pub message: Message,
    pub protocol: DnsProtocol,
    pub elapsed: std::time::Duration,
    pub from_cache: bool,
    pub dnssec_validated: bool,
}

/// Unified DNS server trait
#[async_trait::async_trait]
pub trait DnsServer: Send + Sync {
    /// Start the server
    async fn start(&mut self) -> Result<()>;
    
    /// Stop the server
    async fn stop(&mut self) -> Result<()>;
    
    /// Get the local address the server is bound to
    fn local_addr(&self) -> std::net::SocketAddr;
    
    /// Get the protocol type
    fn protocol(&self) -> DnsProtocol;
}

/// Server handle for managing a running DNS server
pub struct ServerHandle {
    pub protocol: DnsProtocol,
    pub local_addr: std::net::SocketAddr,
    pub shutdown_tx: tokio::sync::oneshot::Sender<()>,
    pub join_handle: tokio::task::JoinHandle<Result<()>>,
}

impl ServerHandle {
    /// Wait for the server to finish
    pub async fn wait(self) -> Result<()> {
        self.join_handle.await?
    }
    
    /// Gracefully shutdown the server
    pub async fn shutdown(self) -> Result<()> {
        let _ = self.shutdown_tx.send(());
        self.wait().await
    }
}

/// Multi-protocol DNS server manager
pub struct DnsServerManager {
    servers: Vec<Box<dyn DnsServer>>,
    handles: Vec<ServerHandle>,
}

impl DnsServerManager {
    pub fn new() -> Self {
        Self {
            servers: Vec::new(),
            handles: Vec::new(),
        }
    }
    
    /// Add a DNS server
    pub fn add_server(&mut self, server: Box<dyn DnsServer>) {
        self.servers.push(server);
    }
    
    /// Start all servers
    pub async fn start_all(&mut self) -> Result<()> {
        for server in self.servers.drain(..) {
            let protocol = server.protocol();
            let local_addr = server.local_addr();
            
            let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel();
            
            let handle = tokio::spawn(async move {
                tokio::select! {
                    result = server.start() => result,
                    _ = shutdown_rx => Ok(()),
                }
            });
            
            self.handles.push(ServerHandle {
                protocol,
                local_addr,
                shutdown_tx,
                join_handle: handle,
            });
        }
        Ok(())
    }
    
    /// Stop all servers
    pub async fn stop_all(&mut self) -> Result<()> {
        for handle in self.handles.drain(..) {
            handle.shutdown().await?;
        }
        Ok(())
    }
    
    /// Get running server handles
    pub fn handles(&self) -> &[ServerHandle] {
        &self.handles
    }
}

impl Default for DnsServerManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Build a DNS response message
pub fn build_response(
    request: &Message,
    records: Vec<Record>,
    rcode: ResponseCode,
    ttl: u32,
) -> Message {
    let mut response = Message::new();
    response.set_id(request.id());
    response.set_message_type(MessageType::Response);
    response.set_op_code(OpCode::Query);
    response.set_response_code(rcode);
    response.set_recursion_desired(request.recursion_desired());
    response.set_recursion_available(true);
    response.set_authoritative(false);
    response.set_checking_disabled(request.checking_disabled());
    response.set_authentic_data(false);
    
    // Copy questions
    for question in request.queries() {
        response.add_query(question.clone());
    }
    
    // Add answer records with TTL
    for mut record in records {
        record.set_ttl(ttl);
        response.add_answer(record);
    }
    
    response
}

/// Build an error response
pub fn build_error_response(request: &Message, rcode: ResponseCode) -> Message {
    build_response(request, Vec::new(), rcode, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::op::{Message, MessageType, OpCode};
    use hickory_proto::rr::{Name, RecordType};
    
    #[test]
    fn test_build_response() {
        let mut request = Message::new();
        request.set_id(1234);
        request.set_message_type(MessageType::Query);
        request.set_op_code(OpCode::Query);
        request.set_recursion_desired(true);
        request.add_query(hickory_proto::op::Query::query("example.com".parse().unwrap(), RecordType::A));
        
        let response = build_response(&request, Vec::new(), ResponseCode::NoError, 3600);
        
        assert_eq!(response.id(), 1234);
        assert_eq!(response.message_type(), MessageType::Response);
        assert_eq!(response.response_code(), ResponseCode::NoError);
        assert!(response.recursion_available());
    }
    
    #[test]
    fn test_build_error_response() {
        let mut request = Message::new();
        request.set_id(5678);
        
        let response = build_error_response(&request, ResponseCode::ServFail);
        
        assert_eq!(response.id(), 5678);
        assert_eq!(response.response_code(), ResponseCode::ServFail);
    }
}