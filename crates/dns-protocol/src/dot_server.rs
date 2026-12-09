//! DoT (DNS over TLS) Server Implementation

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use anyhow::{Context, Result};
use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::task::JoinHandle;
use tokio_rustls::TlsAcceptor;
use tracing::{debug, error, info, warn};
use rustls::ServerConfig;
use hickory_proto::op::Message;

use crate::{DnsProtocol, DnsRequest, DnsResponse, DnsServer};
use crate::codec::DnsDotCodec;
use crate::dns_message::{is_valid_query, build_error_response, ResponseCode, serialize_message};

/// DoT Server configuration
#[derive(Debug, Clone)]
pub struct DotServerConfig {
    pub bind_addr: SocketAddr,
    pub tls_config: Arc<ServerConfig>,
    pub max_packet_size: usize,
    pub max_connections: usize,
    pub request_timeout: Duration,
    pub keepalive: Option<Duration>,
}

/// DoT DNS Server
pub struct DotServer {
    config: DotServerConfig,
    handler: Arc<dyn crate::RequestHandler>,
    listener: Option<TcpListener>,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
    worker_handles: Vec<JoinHandle<()>>,
}

impl DotServer {
    pub fn new(config: DotServerConfig, handler: Arc<dyn crate::RequestHandler>) -> Self {
        Self {
            config,
            handler,
            listener: None,
            shutdown_tx: None,
            worker_handles: Vec::new(),
        }
    }
    
    pub async fn bind(&mut self) -> Result<()> {
        let listener = TcpListener::bind(self.config.bind_addr).await
            .context("Failed to bind DoT listener")?;
        
        let local_addr = listener.local_addr()?;
        info!("DoT server listening on {}", local_addr);
        
        self.listener = Some(listener);
        Ok(())
    }
}

#[async_trait::async_trait]
impl DnsServer for DotServer {
    async fn start(&mut self) -> Result<()> {
        let listener = self.listener.take()
            .context("Server not bound")?;
        
        let tls_acceptor = TlsAcceptor::from(self.config.tls_config.clone());
        let handler = self.handler.clone();
        let config = self.config.clone();
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel();
        self.shutdown_tx = Some(shutdown_tx);
        
        let handle = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = &mut shutdown_rx => {
                        info!("DoT server shutdown requested");
                        break;
                    }
                    result = listener.accept() => {
                        match result {
                            Ok((stream, client_addr)) => {
                                let tls_acceptor = tls_acceptor.clone();
                                let handler = handler.clone();
                                let config = config.clone();
                                
                                tokio::spawn(async move {
                                    // Perform TLS handshake
                                    let tls_stream = match tls_acceptor.accept(stream).await {
                                        Ok(s) => s,
                                        Err(e) => {
                                            warn!("TLS handshake failed from {}: {}", client_addr, e);
                                            return;
                                        }
                                    };
                                    
                                    if let Err(e) = handle_dot_connection(tls_stream, client_addr, handler, config).await {
                                        debug!("DoT connection error from {}: {}", client_addr, e);
                                    }
                                });
                            }
                            Err(e) => {
                                error!("DoT accept error: {}", e);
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
        
        for handle in self.worker_handles.drain(..) {
            handle.await?;
        }
        
        info!("DoT server stopped");
        Ok(())
    }
    
    fn local_addr(&self) -> SocketAddr {
        self.listener.as_ref()
            .map(|l| l.local_addr().unwrap())
            .unwrap_or(self.config.bind_addr)
    }
    
    fn protocol(&self) -> DnsProtocol {
        DnsProtocol::DoT
    }
}

async fn handle_dot_connection(
    mut stream: tokio_rustls::server::TlsStream<tokio::net::TcpStream>,
    client_addr: SocketAddr,
    handler: Arc<dyn crate::RequestHandler>,
    config: DotServerConfig,
) -> Result<()> {
    let mut codec = DnsDotCodec;
    
    loop {
        // Read length prefix
        let mut len_buf = [0u8; 2];
        match tokio::time::timeout(config.request_timeout, stream.read_exact(&mut len_buf)).await {
            Ok(Ok(_)) => {}
            Ok(Err(e)) => {
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    return Ok(()); // Client closed connection
                }
                return Err(e.into());
            }
            Err(_) => {
                return Err(anyhow::anyhow!("Read timeout"));
            }
        }
        
        let msg_len = u16::from_be_bytes(len_buf) as usize;
        if msg_len > config.max_packet_size {
            return Err(anyhow::anyhow!("Message too large: {}", msg_len));
        }
        
        // Read message
        let mut buf = vec![0u8; msg_len];
        tokio::time::timeout(config.request_timeout, stream.read_exact(&mut buf)).await
            .context("Read timeout")??;
        
        // Parse message
        let mut bytes = bytes::BytesMut::from(&buf[..]);
        let request_msg = match codec.decode(&mut bytes) {
            Ok(Some(msg)) => msg,
            Ok(None) => continue,
            Err(e) => {
                warn!("Failed to parse DNS query from {}: {}", client_addr, e);
                let error_resp = build_error_response(&Message::new(), ResponseCode::FormErr);
                send_dot_response(&mut stream, &error_resp).await?;
                continue;
            }
        };
        
        // Validate query
        if !is_valid_query(&request_msg) {
            warn!("Invalid DNS query from {}", client_addr);
            let error_resp = build_error_response(&request_msg, ResponseCode::FormErr);
            send_dot_response(&mut stream, &error_resp).await?;
            continue;
        }
        
        // Create request context
        let request = DnsRequest {
            message: request_msg,
            protocol: DnsProtocol::DoT,
            client_addr,
            local_addr: stream.get_ref().0.local_addr().unwrap_or(config.bind_addr),
            tls_verified: true, // TLS verified
            ecs: None,
        };
        
        // Handle request
        let response = handler.handle(request).await;
        
        // Send response
        send_dot_response(&mut stream, &response.message).await?;
    }
}

async fn send_dot_response(
    stream: &mut tokio_rustls::server::TlsStream<tokio::net::TcpStream>,
    response: &Message,
) -> Result<()> {
    let data = serialize_message(response)?;
    let len = (data.len() as u16).to_be_bytes();
    
    stream.write_all(&len).await?;
    stream.write_all(&data).await?;
    stream.flush().await?;
    
    Ok(())
}

impl Drop for DotServer {
    fn drop(&mut self) {
        if self.shutdown_tx.is_some() {
            let _ = self.shutdown_tx.take().unwrap().send(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    
    #[test]
    fn test_dot_server_config() {
        let config = DotServerConfig {
            bind_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0)), 853),
            tls_config: Arc::new(ServerConfig::builder()
                .with_no_client_auth()
                .with_single_cert(vec![], rustls::pki_types::PrivateKeyDer::Pkcs8(vec![].into()))
                .unwrap()),
            max_packet_size: 4096,
            max_connections: 1000,
            request_timeout: Duration::from_secs(10),
            keepalive: Some(Duration::from_secs(30)),
        };
        
        assert_eq!(config.bind_addr.port(), 853);
    }
}