//! DoQ (DNS over QUIC) Server Implementation

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use anyhow::{Context, Result};
use tokio::task::JoinHandle;
use tracing::{debug, error, info, warn};
use quinn::{ServerConfig as QuinnServerConfig, Endpoint, EndpointConfig, TransportConfig, Connection, RecvStream, SendStream};
use rustls::ServerConfig as TlsServerConfig;
use rustls::pki_types::PrivateKeyDer;
use hickory_proto::op::Message;

use crate::{DnsProtocol, DnsRequest, DnsResponse, DnsServer};
use crate::codec::DnsDoqCodec;
use crate::dns_message::{is_valid_query, build_error_response, ResponseCode, serialize_message};

/// DoQ Server configuration
#[derive(Debug, Clone)]
pub struct DoqServerConfig {
    pub bind_addr: SocketAddr,
    pub tls_config: Arc<TlsServerConfig>,
    pub max_packet_size: usize,
    pub max_connections: usize,
    pub request_timeout: Duration,
    pub idle_timeout: Duration,
    pub keepalive_interval: Duration,
}

/// DoQ DNS Server
pub struct DoqServer {
    config: DoqServerConfig,
    handler: Arc<dyn crate::RequestHandler>,
    endpoint: Option<Endpoint>,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
    worker_handles: Vec<JoinHandle<()>>,
}

impl DoqServer {
    pub fn new(config: DoqServerConfig, handler: Arc<dyn crate::RequestHandler>) -> Self {
        Self {
            config,
            handler,
            endpoint: None,
            shutdown_tx: None,
            worker_handles: Vec::new(),
        }
    }
    
    pub async fn bind(&mut self) -> Result<()> {
        // Configure QUIC endpoint
        let mut endpoint_config = EndpointConfig::default();
        endpoint_config.max_idle_timeout(Some(self.config.idle_timeout.try_into().unwrap()));
        endpoint_config.keep_alive_interval(Some(self.config.keepalive_interval));
        
        let mut transport_config = TransportConfig::default();
        transport_config.max_idle_timeout(Some(self.config.idle_timeout.try_into().unwrap()));
        transport_config.keep_alive_interval(Some(self.config.keepalive_interval));
        endpoint_config.transport_config(Arc::new(transport_config));
        
        // Create QUIC server config
        let quinn_config = QuinnServerConfig::with_crypto(
            quinn::crypto::rustls::QuicServerConfig::try_from(self.config.tls_config.clone())
                .context("Failed to create QUIC server config")?
        );
        
        let endpoint = Endpoint::new(endpoint_config, Some(quinn_config), self.config.bind_addr)
            .context("Failed to create QUIC endpoint")?;
        
        let local_addr = endpoint.local_addr()?;
        info!("DoQ server listening on {}", local_addr);
        
        self.endpoint = Some(endpoint);
        Ok(())
    }
}

#[async_trait::async_trait]
impl DnsServer for DoqServer {
    async fn start(&mut self) -> Result<()> {
        let endpoint = self.endpoint.take()
            .context("Server not bound")?;
        
        let handler = self.handler.clone();
        let config = self.config.clone();
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel();
        self.shutdown_tx = Some(shutdown_tx);
        
        let handle = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = &mut shutdown_rx => {
                        info!("DoQ server shutdown requested");
                        break;
                    }
                    connecting = endpoint.accept() => {
                        if let Some(conn_fut) = connecting {
                            match conn_fut.await {
                                Ok(connection) => {
                                    let handler = handler.clone();
                                    let config = config.clone();
                                    let client_addr = connection.remote_address();
                                    
                                    tokio::spawn(async move {
                                        if let Err(e) = handle_doq_connection(connection, client_addr, handler, config).await {
                                            debug!("DoQ connection error from {}: {}", client_addr, e);
                                        }
                                    });
                                }
                                Err(e) => {
                                    error!("DoQ connection failed: {}", e);
                                }
                            }
                        }
                    }
                }
            }
        });
        
        self.worker_handles.push(handle);
        Ok(())
    }
    
    async fn stop(&mut self) -> Result<()> {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        
        if let Some(endpoint) = self.endpoint.take() {
            endpoint.close(0u32.into(), b"shutdown");
            endpoint.wait_idle().await;
        }
        
        for handle in self.worker_handles.drain(..) {
            handle.await?;
        }
        
        info!("DoQ server stopped");
        Ok(())
    }
    
    fn local_addr(&self) -> SocketAddr {
        self.endpoint.as_ref()
            .map(|e| e.local_addr().unwrap())
            .unwrap_or(self.config.bind_addr)
    }
    
    fn protocol(&self) -> DnsProtocol {
        DnsProtocol::DoQ
    }
}

async fn handle_doq_connection(
    connection: Connection,
    client_addr: SocketAddr,
    handler: Arc<dyn crate::RequestHandler>,
    config: DoqServerConfig,
) -> Result<()> {
    loop {
        // Accept bidirectional stream
        let (mut send, mut recv) = match tokio::time::timeout(
            config.request_timeout,
            connection.accept_bi()
        ).await {
            Ok(Ok(streams)) => streams,
            Ok(Err(e)) => {
                if e.to_string().contains("ApplicationClosed") {
                    return Ok(()); // Connection closed
                }
                return Err(e.into());
            }
            Err(_) => {
                return Err(anyhow::anyhow!("Accept stream timeout"));
            }
        };
        
        // Read length prefix
        let mut len_buf = [0u8; 2];
        match tokio::time::timeout(config.request_timeout, recv.read_exact(&mut len_buf)).await {
            Ok(Ok(_)) => {}
            Ok(Err(e)) => {
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    return Ok(()); // Stream closed
                }
                return Err(e.into());
            }
            Err(_) => {
                return Err(anyhow::anyhow!("Read length timeout"));
            }
        }
        
        let msg_len = u16::from_be_bytes(len_buf) as usize;
        if msg_len > config.max_packet_size {
            return Err(anyhow::anyhow!("Message too large: {}", msg_len));
        }
        
        // Read message
        let mut buf = vec![0u8; msg_len];
        match tokio::time::timeout(config.request_timeout, recv.read_exact(&mut buf)).await {
            Ok(Ok(_)) => {}
            Ok(Err(e)) => return Err(e.into()),
            Err(_) => return Err(anyhow::anyhow!("Read message timeout")),
        }
        
        // Parse message
        let request_msg = DnsDoqCodec::decode(&buf)?;
        
        // Validate query
        if !is_valid_query(&request_msg) {
            warn!("Invalid DNS query from {}", client_addr);
            let error_resp = build_error_response(&request_msg, ResponseCode::FormErr);
            send_doq_response(&mut send, &error_resp).await?;
            continue;
        }
        
        // Create request context
        let request = DnsRequest {
            message: request_msg,
            protocol: DnsProtocol::DoQ,
            client_addr,
            local_addr: connection.local_addr(),
            tls_verified: true, // QUIC provides TLS
            ecs: None,
        };
        
        // Handle request
        let response = handler.handle(request).await;
        
        // Send response
        send_doq_response(&mut send, &response.message).await?;
        
        // Finish stream
        send.finish().await?;
    }
}

async fn send_doq_response(send: &mut SendStream, response: &Message) -> Result<()> {
    let data = DnsDoqCodec::encode(response)?;
    send.write_all(&data).await?;
    Ok(())
}

impl Drop for DoqServer {
    fn drop(&mut self) {
        if self.shutdown_tx.is_some() {
            let _ = self.shutdown_tx.take().unwrap().send(());
        }
        
        if let Some(endpoint) = self.endpoint.take() {
            endpoint.close(0u32.into(), b"shutdown");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    
    #[test]
    fn test_doq_server_config() {
        let config = DoqServerConfig {
            bind_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0)), 853),
            tls_config: Arc::new(TlsServerConfig::builder()
                .with_no_client_auth()
                .with_single_cert(vec![], PrivateKeyDer::Pkcs8(vec![].into()))
                .unwrap()),
            max_packet_size: 4096,
            max_connections: 1000,
            request_timeout: Duration::from_secs(10),
            idle_timeout: Duration::from_secs(30),
            keepalive_interval: Duration::from_secs(10),
        };
        
        assert_eq!(config.bind_addr.port(), 853);
        assert_eq!(config.idle_timeout, Duration::from_secs(30));
    }
}