//! Upstream DNS Client Implementation
//!
//! Provides clients for querying upstream DNS servers over various protocols:
//! UDP, TCP, DoT (DNS over TLS), DoH (DNS over HTTPS), DoQ (DNS over QUIC)

use anyhow::{Context, Result};
use hickory_proto::op::{Message, ResponseCode};
use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper_util::{client::legacy::Client, rt::TokioExecutor};
use quinn::{ClientConfig as QuinnClientConfig, Endpoint, TransportConfig};
use rustls::ClientConfig as TlsClientConfig;
use rustls::RootCertStore;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};
use tokio::sync::Semaphore;
use tokio_rustls::rustls::{
    ClientConfig as TokioRustlsClientConfig, RootCertStore as TokioRootCertStore,
    ServerName as TokioRustlsServerName,
};
use tokio_rustls::TlsConnector;
use tracing::debug;

use crate::dns_message::{parse_message, serialize_message};
use crate::{DnsProtocol, DnsRequest, DnsResponse};

/// Upstream server configuration
#[derive(Debug, Clone)]
pub struct UpstreamConfig {
    pub name: String,
    pub protocol: DnsProtocol,
    pub address: SocketAddr,
    pub hostname: Option<String>, // For TLS SNI and certificate verification
    pub tls_config: Option<TlsClientConfig>,
    pub http_config: Option<HttpConfig>,
    pub bootstrap: Vec<SocketAddr>, // For DoQ initial connection
    pub timeout: Duration,
    pub max_concurrent: usize,
    pub enable_dnssec: bool,
    pub validate_hostname: bool,
}

/// HTTP/DoH specific configuration
#[derive(Debug, Clone)]
pub struct HttpConfig {
    pub path: String,
    pub method: String, // GET or POST
    pub headers: Vec<(String, String)>,
    pub use_json: bool, // Use application/dns-json instead of application/dns-message
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            path: "/dns-query".to_string(),
            method: "POST".to_string(),
            headers: Vec::new(),
            use_json: false,
        }
    }
}

/// Upstream DNS client supporting multiple protocols
pub struct UpstreamClient {
    config: UpstreamConfig,
    udp_socket: Option<UdpSocket>,
    tcp_connector: Option<TlsConnector>,
    http_client: Option<Client<hyper_util::client::legacy::connect::HttpConnector, Full<Bytes>>>,
    quinn_endpoint: Option<Endpoint>,
    semaphore: Arc<Semaphore>,
    stats: Arc<UpstreamStats>,
}

#[derive(Debug, Default)]
pub struct UpstreamStats {
    pub queries: std::sync::atomic::AtomicU64,
    pub successes: std::sync::atomic::AtomicU64,
    pub failures: std::sync::atomic::AtomicU64,
    pub timeouts: std::sync::atomic::AtomicU64,
    pub total_latency_ms: std::sync::atomic::AtomicU64,
}

impl UpstreamStats {
    pub fn record_success(&self, latency_ms: u64) {
        self.queries
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.successes
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.total_latency_ms
            .fetch_add(latency_ms, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn record_failure(&self) {
        self.queries
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.failures
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn record_timeout(&self) {
        self.queries
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.timeouts
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn avg_latency_ms(&self) -> f64 {
        let queries = self.successes.load(std::sync::atomic::Ordering::Relaxed);
        if queries == 0 {
            0.0
        } else {
            let total = self
                .total_latency_ms
                .load(std::sync::atomic::Ordering::Relaxed);
            total as f64 / queries as f64
        }
    }
}

impl UpstreamClient {
    /// Create a new upstream client
    pub async fn new(config: UpstreamConfig) -> Result<Self> {
        let semaphore = Arc::new(Semaphore::new(config.max_concurrent));
        let stats = Arc::new(UpstreamStats::default());

        let mut client = Self {
            config: config.clone(),
            udp_socket: None,
            tcp_connector: None,
            http_client: None,
            quinn_endpoint: None,
            semaphore,
            stats,
        };

        // Initialize protocol-specific connections
        client.init_connections().await?;

        Ok(client)
    }

    async fn init_connections(&mut self) -> Result<()> {
        match self.config.protocol {
            DnsProtocol::Udp | DnsProtocol::Tcp => {
                self.init_udp_tcp().await?;
            }
            DnsProtocol::DoT => {
                self.init_dot().await?;
            }
            DnsProtocol::DoH => {
                self.init_doh().await?;
            }
            DnsProtocol::DoQ => {
                self.init_doq().await?;
            }
        }
        Ok(())
    }

    async fn init_udp_tcp(&mut self) -> Result<()> {
        // Create UDP socket
        let socket = UdpSocket::bind("0.0.0.0:0")
            .await
            .context("Failed to bind UDP socket")?;
        socket
            .connect(self.config.address)
            .await
            .context("Failed to connect UDP socket")?;
        self.udp_socket = Some(socket);

        Ok(())
    }

    async fn init_dot(&mut self) -> Result<()> {
        let _tls_config = self
            .config
            .tls_config
            .clone()
            .unwrap_or_else(|| Self::default_tls_config());

        let connector = TlsConnector::from(Arc::new(Self::build_tokio_rustls_config()));
        self.tcp_connector = Some(connector);

        Ok(())
    }

    async fn init_doh(&mut self) -> Result<()> {
        let mut connector = hyper_util::client::legacy::connect::HttpConnector::new();
        connector.set_nodelay(true);
        connector.set_keepalive(Some(Duration::from_secs(30)));

        let client: Client<_, Full<Bytes>> = Client::builder(TokioExecutor::new())
            .pool_idle_timeout(Duration::from_secs(30))
            .build(connector);

        self.http_client = Some(client);
        Ok(())
    }

    async fn init_doq(&mut self) -> Result<()> {
        let tls_config = self
            .config
            .tls_config
            .as_ref()
            .cloned()
            .unwrap_or_else(|| Self::default_tls_config());

        // quinn 0.11 with rustls-aws-lc-rs: use QuicClientConfig
        let crypto = quinn::crypto::rustls::QuicClientConfig::try_from(tls_config)
            .context("Failed to create QUIC client crypto config")?;

        let mut client_config = QuinnClientConfig::new(Arc::new(crypto));
        let mut transport_config = TransportConfig::default();
        transport_config.max_idle_timeout(Some(Duration::from_secs(30).try_into().unwrap()));
        transport_config.keep_alive_interval(Some(Duration::from_secs(10)));
        client_config.transport_config(Arc::new(transport_config));

        let endpoint = Endpoint::client("0.0.0.0:0".parse().unwrap())
            .context("Failed to bind QUIC endpoint")?;

        self.quinn_endpoint = Some(endpoint);
        Ok(())
    }

    fn default_tls_config() -> TlsClientConfig {
        let mut root_store = RootCertStore::empty();
        for ta in webpki_roots::TLS_SERVER_ROOTS.iter() {
            let _ = root_store.add(rustls::pki_types::CertificateDer::from(ta.subject.to_vec()));
        }

        TlsClientConfig::builder()
            .with_root_certificates(root_store)
            .with_no_client_auth()
    }

    fn build_tokio_rustls_config() -> TokioRustlsClientConfig {
        // Build a tokio-rustls ClientConfig (rustls 0.21) for TlsConnector
        let mut root_store = TokioRootCertStore::empty();
        for ta in webpki_roots::TLS_SERVER_ROOTS.iter() {
            let _ = root_store.add(&tokio_rustls::rustls::Certificate(ta.subject.to_vec()));
        }

        TokioRustlsClientConfig::builder()
            .with_safe_defaults()
            .with_root_certificates(root_store)
            .with_no_client_auth()
    }

    /// Query the upstream server
    pub async fn query(&self, request: &Message) -> Result<Message> {
        let _permit = self.semaphore.acquire().await?;
        let start = Instant::now();

        let result = match self.config.protocol {
            DnsProtocol::Udp => self.query_udp(request).await,
            DnsProtocol::Tcp => self.query_tcp(request).await,
            DnsProtocol::DoT => self.query_dot(request).await,
            DnsProtocol::DoH => self.query_doh(request).await,
            DnsProtocol::DoQ => self.query_doq(request).await,
        };

        let latency = start.elapsed().as_millis() as u64;

        match &result {
            Ok(response) => {
                if response.metadata.response_code == ResponseCode::NoError {
                    self.stats.record_success(latency);
                } else {
                    self.stats.record_failure();
                }
            }
            Err(_) => {
                self.stats.record_failure();
            }
        }

        result
    }

    /// Query via UDP
    async fn query_udp(&self, request: &Message) -> Result<Message> {
        let socket = self
            .udp_socket
            .as_ref()
            .context("UDP socket not initialized")?;

        let data = serialize_message(request)?;

        // Send with timeout
        let send_fut = socket.send(&data);
        let _ = tokio::time::timeout(self.config.timeout, send_fut).await??;

        // Receive with timeout
        let mut buf = vec![0u8; 4096];
        let recv_fut = socket.recv(&mut buf);
        let len = tokio::time::timeout(self.config.timeout, recv_fut).await??;

        buf.truncate(len);
        let response = parse_message(&buf)?;

        if response.metadata.id != request.metadata.id {
            return Err(anyhow::anyhow!("Response ID mismatch"));
        }

        Ok(response)
    }

    /// Query via TCP
    async fn query_tcp(&self, request: &Message) -> Result<Message> {
        let mut stream = TcpStream::connect(self.config.address)
            .await
            .context("Failed to connect TCP")?;

        let data = serialize_message(request)?;
        let len = (data.len() as u16).to_be_bytes();

        // Send length + data
        tokio::time::timeout(self.config.timeout, async {
            stream.write_all(&len).await?;
            stream.write_all(&data).await?;
            Ok::<(), anyhow::Error>(())
        })
        .await??;

        // Read length
        let mut len_buf = [0u8; 2];
        tokio::time::timeout(self.config.timeout, async {
            stream.read_exact(&mut len_buf).await
        })
        .await??;
        let msg_len = u16::from_be_bytes(len_buf) as usize;

        // Read message
        let mut buf = vec![0u8; msg_len];
        tokio::time::timeout(self.config.timeout, async {
            stream.read_exact(&mut buf).await
        })
        .await??;

        let response = parse_message(&buf)?;

        if response.metadata.id != request.metadata.id {
            return Err(anyhow::anyhow!("Response ID mismatch"));
        }

        Ok(response)
    }

    /// Query via DoT (DNS over TLS)
    async fn query_dot(&self, request: &Message) -> Result<Message> {
        let connector = self
            .tcp_connector
            .as_ref()
            .context("DoT connector not initialized")?;

        let stream = TcpStream::connect(self.config.address)
            .await
            .context("Failed to connect TCP for DoT")?;

        let ip_str = self.config.address.ip().to_string();
        let hostname = self
            .config
            .hostname
            .as_ref()
            .map(|h| TokioRustlsServerName::try_from(h.as_str()).unwrap())
            .or_else(|| TokioRustlsServerName::try_from(ip_str.as_str()).ok())
            .context("No hostname for DoT SNI")?;

        let tls_stream = connector
            .connect(hostname, stream)
            .await
            .context("TLS handshake failed")?;

        let (mut reader, mut writer) = tokio::io::split(tls_stream);

        let data = serialize_message(request)?;
        let len = (data.len() as u16).to_be_bytes();

        // Send
        tokio::time::timeout(self.config.timeout, async {
            writer.write_all(&len).await?;
            writer.write_all(&data).await?;
            writer.flush().await?;
            Ok::<(), anyhow::Error>(())
        })
        .await??;

        // Read response
        let mut len_buf = [0u8; 2];
        tokio::time::timeout(self.config.timeout, async {
            reader.read_exact(&mut len_buf).await
        })
        .await??;
        let msg_len = u16::from_be_bytes(len_buf) as usize;

        let mut buf = vec![0u8; msg_len];
        tokio::time::timeout(self.config.timeout, async {
            reader.read_exact(&mut buf).await
        })
        .await??;

        let response = parse_message(&buf)?;

        if response.metadata.id != request.metadata.id {
            return Err(anyhow::anyhow!("Response ID mismatch"));
        }

        Ok(response)
    }

    /// Query via DoH (DNS over HTTPS)
    async fn query_doh(&self, request: &Message) -> Result<Message> {
        let client = self
            .http_client
            .as_ref()
            .context("DoH client not initialized")?;

        let data = serialize_message(request)?;

        let url = if self.config.address.port() == 443 {
            format!(
                "https://{}{}",
                self.config
                    .hostname
                    .as_ref()
                    .unwrap_or(&self.config.address.ip().to_string()),
                self.config
                    .http_config
                    .as_ref()
                    .map(|c| c.path.as_str())
                    .unwrap_or("/dns-query")
            )
        } else {
            format!(
                "https://{}:{}{}",
                self.config
                    .hostname
                    .as_ref()
                    .unwrap_or(&self.config.address.ip().to_string()),
                self.config.address.port(),
                self.config
                    .http_config
                    .as_ref()
                    .map(|c| c.path.as_str())
                    .unwrap_or("/dns-query")
            )
        };

        let default_http = HttpConfig::default();
        let http_config = self.config.http_config.as_ref().unwrap_or(&default_http);

        let req = if http_config.method == "GET" && !http_config.use_json {
            // GET with base64url encoded body
            use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
            let encoded = URL_SAFE_NO_PAD.encode(&data);
            let url_with_query = format!("{}?dns={}", url, encoded);

            hyper::Request::builder()
                .method("GET")
                .uri(url_with_query)
                .header("accept", "application/dns-message")
                .body(Full::new(Bytes::new()))?
        } else {
            // POST with body
            let mut builder = hyper::Request::builder()
                .method("POST")
                .uri(url)
                .header("content-type", "application/dns-message")
                .header("accept", "application/dns-message");

            for (k, v) in &http_config.headers {
                builder = builder.header(k, v);
            }

            builder.body(Full::new(Bytes::from(data)))?
        };

        let response = tokio::time::timeout(self.config.timeout, client.request(req)).await??;

        if response.status() != 200 {
            return Err(anyhow::anyhow!("DoH HTTP error: {}", response.status()));
        }

        let body = response.into_body();
        let bytes = body.collect().await?.to_bytes();
        let response_msg = parse_message(&bytes)?;

        if response_msg.metadata.id != request.metadata.id {
            return Err(anyhow::anyhow!("Response ID mismatch"));
        }

        Ok(response_msg)
    }

    /// Query via DoQ (DNS over QUIC)
    async fn query_doq(&self, request: &Message) -> Result<Message> {
        let endpoint = self
            .quinn_endpoint
            .as_ref()
            .context("DoQ endpoint not initialized")?;

        let hostname_str = self
            .config
            .hostname
            .clone()
            .unwrap_or_else(|| self.config.address.ip().to_string());

        let connection = endpoint
            .connect(self.config.address, &hostname_str)?
            .await
            .context("QUIC connection failed")?;

        let (mut send, mut recv) = connection
            .open_bi()
            .await
            .context("Failed to open QUIC stream")?;

        let data = serialize_message(request)?;
        let len = (data.len() as u16).to_be_bytes();

        // Send
        tokio::time::timeout(self.config.timeout, async {
            send.write_all(&len).await?;
            send.write_all(&data).await?;
            send.finish()?;
            Ok::<(), anyhow::Error>(())
        })
        .await??;

        // Read response
        let mut len_buf = [0u8; 2];
        tokio::time::timeout(self.config.timeout, async {
            recv.read_exact(&mut len_buf).await
        })
        .await??;
        let msg_len = u16::from_be_bytes(len_buf) as usize;

        let mut buf = vec![0u8; msg_len];
        tokio::time::timeout(self.config.timeout, async {
            recv.read_exact(&mut buf).await
        })
        .await??;

        let response = parse_message(&buf)?;

        if response.metadata.id != request.metadata.id {
            return Err(anyhow::anyhow!("Response ID mismatch"));
        }

        Ok(response)
    }

    /// Get upstream statistics
    pub fn stats(&self) -> UpstreamStatsSnapshot {
        UpstreamStatsSnapshot {
            queries: self
                .stats
                .queries
                .load(std::sync::atomic::Ordering::Relaxed),
            successes: self
                .stats
                .successes
                .load(std::sync::atomic::Ordering::Relaxed),
            failures: self
                .stats
                .failures
                .load(std::sync::atomic::Ordering::Relaxed),
            timeouts: self
                .stats
                .timeouts
                .load(std::sync::atomic::Ordering::Relaxed),
            avg_latency_ms: self.stats.avg_latency_ms(),
        }
    }

    /// Get config
    pub fn config(&self) -> &UpstreamConfig {
        &self.config
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct UpstreamStatsSnapshot {
    pub queries: u64,
    pub successes: u64,
    pub failures: u64,
    pub timeouts: u64,
    pub avg_latency_ms: f64,
}

/// Upstream pool for managing multiple upstream servers
pub struct UpstreamPool {
    clients: Vec<UpstreamClient>,
    strategy: UpstreamSelectionStrategy,
}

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
}

impl UpstreamPool {
    pub fn new(clients: Vec<UpstreamClient>, strategy: UpstreamSelectionStrategy) -> Self {
        Self { clients, strategy }
    }

    pub async fn query(&self, request: &Message) -> Result<Message> {
        match self.strategy {
            UpstreamSelectionStrategy::Parallel => self.query_parallel(request).await,
            UpstreamSelectionStrategy::Sequential => self.query_sequential(request).await,
            UpstreamSelectionStrategy::Fastest => self.query_fastest(request).await,
            UpstreamSelectionStrategy::Random => self.query_random(request).await,
        }
    }

    async fn query_parallel(&self, request: &Message) -> Result<Message> {
        use futures::future::join_all;

        let futures: Vec<_> = self.clients.iter().map(|c| c.query(request)).collect();

        let results = join_all(futures).await;
        results
            .into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("All upstreams failed"))?
    }

    async fn query_sequential(&self, request: &Message) -> Result<Message> {
        for client in &self.clients {
            match client.query(request).await {
                Ok(response) => return Ok(response),
                Err(e) => {
                    debug!("Upstream {} failed: {}", client.config().name, e);
                    continue;
                }
            }
        }
        Err(anyhow::anyhow!("All upstreams failed"))
    }

    async fn query_fastest(&self, request: &Message) -> Result<Message> {
        use futures::future::join_all;

        let futures: Vec<_> = self.clients.iter().map(|c| c.query(request)).collect();

        let results = join_all(futures).await;
        for result in results {
            if let Ok(r) = result {
                return Ok(r);
            }
        }
        Err(anyhow::anyhow!("All upstreams failed"))
    }

    async fn query_random(&self, request: &Message) -> Result<Message> {
        use rand::seq::SliceRandom;
        use rand::thread_rng;

        let mut indices: Vec<usize> = (0..self.clients.len()).collect();
        indices.shuffle(&mut thread_rng());

        for idx in indices {
            match self.clients[idx].query(request).await {
                Ok(response) => return Ok(response),
                Err(e) => {
                    debug!("Upstream {} failed: {}", self.clients[idx].config().name, e);
                    continue;
                }
            }
        }
        Err(anyhow::anyhow!("All upstreams failed"))
    }

    pub fn stats(&self) -> Vec<UpstreamStatsSnapshot> {
        self.clients.iter().map(|c| c.stats()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::op::Message;
    use hickory_proto::rr::{DNSClass, Name, RecordType};
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};

    #[test]
    fn test_upstream_config() {
        let config = UpstreamConfig {
            name: "test".to_string(),
            protocol: DnsProtocol::Udp,
            address: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1)), 53),
            hostname: None,
            tls_config: None,
            http_config: None,
            bootstrap: Vec::new(),
            timeout: Duration::from_secs(5),
            max_concurrent: 100,
            enable_dnssec: false,
            validate_hostname: true,
        };

        assert_eq!(config.protocol, DnsProtocol::Udp);
        assert_eq!(config.address.port(), 53);
    }

    #[test]
    fn test_upstream_selection_strategy() {
        assert_eq!(UpstreamSelectionStrategy::Parallel as u8, 0);
        assert_eq!(UpstreamSelectionStrategy::Fastest as u8, 2);
    }
}
