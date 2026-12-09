//! SANAD-DNS Internal MCP Server
//!
//! Secure local MCP (Model Context Protocol) server for AI agent integration.
//! Runs via Unix Domain Socket with zero network exposure.
//!
//! Security features:
//! - Unix Domain Socket only (no TCP/Network)
//! - Per-session authentication tokens stored in Android Keystore
//! - RBAC: read (default) vs write (requires user consent)
//! - Full audit logging
//! - Rate limiting
//! - Sandboxed within app process

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{Mutex, RwLock, mpsc, oneshot};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tracing::{info, warn, error, debug, instrument};
use anyhow::{Result, Context, bail};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;
use ring::rand::{SecureRandom, SystemRandom};
use zeroize::Zeroize;

// Re-export core types
pub use config_engine::SanadConfig;
pub use dns_engine::{SanadDnsEngine, EngineStats, QueryContext, DnsProtocol};
pub use dns_cache::CacheStatsSnapshot;
pub use filter_index::FilterStats;
pub use policy_engine::PolicyEngine;
pub use query_logger::{QueryLogger, QueryLogStats};
pub use query_logger::query::QueryLogParams;

mod protocol;
mod auth;
mod tools;
mod audit;
mod rate_limit;
mod security;

use protocol::{McpRequest, McpResponse, McpNotification, JsonRpcMessage};
use auth::{AuthManager, Session, Permission};
use tools::{ToolRegistry, ToolContext, ToolResult};
use audit::{AuditLogger, AuditEntry};
use rate_limit::RateLimiter;
use security::SecurityManager;

/// MCP Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConfig {
    /// Unix socket path (relative to app files dir)
    pub socket_path: String,
    /// Max concurrent connections
    pub max_connections: usize,
    /// Request timeout
    pub request_timeout_secs: u64,
    /// Enable write operations (requires user consent per operation)
    pub enable_write_tools: bool,
    /// Rate limit: requests per second per session
    pub rate_limit_rps: u32,
    /// Rate limit burst allowance
    pub rate_limit_burst: u32,
    /// Require user confirmation for write operations
    pub require_user_consent: bool,
    /// Audit log retention days
    pub audit_retention_days: u32,
    /// Max audit log entries
    pub max_audit_entries: usize,
}

impl Default for McpServerConfig {
    fn default() -> Self {
        Self {
            socket_path: "mcp.sock".to_string(),
            max_connections: 10,
            request_timeout_secs: 30,
            enable_write_tools: false,
            rate_limit_rps: 30,
            rate_limit_burst: 50,
            require_user_consent: true,
            audit_retention_days: 30,
            max_audit_entries: 10000,
        }
    }
}

/// MCP Server state
pub struct McpServer {
    config: McpServerConfig,
    auth: Arc<AuthManager>,
    tools: Arc<ToolRegistry>,
    audit: Arc<AuditLogger>,
    rate_limiter: Arc<RateLimiter>,
    security: Arc<SecurityManager>,
    engine: Arc<SanadDnsEngine>,
    shutdown_tx: Mutex<Option<oneshot::Sender<()>>>,
    active_sessions: Arc<RwLock<HashMap<String, Session>>>,
    stats: Arc<RwLock<ServerStats>>,
}

/// Server statistics
#[derive(Debug, Default, Clone, Serialize)]
pub struct ServerStats {
    pub total_connections: u64,
    pub active_connections: u32,
    pub total_requests: u64,
    pub successful_requests: u64,
    pub failed_requests: u64,
    pub write_operations: u64,
    pub blocked_write_operations: u64,
    pub rate_limited_requests: u64,
    pub auth_failures: u64,
    pub uptime_secs: u64,
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl McpServer {
    /// Create new MCP server instance
    pub async fn new(
        config: McpServerConfig,
        engine: Arc<SanadDnsEngine>,
        security: Arc<SecurityManager>,
    ) -> Result<Self> {
        let auth = Arc::new(AuthManager::new(security.clone()).await?);
        let audit = Arc::new(AuditLogger::new(
            config.audit_retention_days,
            config.max_audit_entries,
        )?);
        let rate_limiter = Arc::new(RateLimiter::new(
            config.rate_limit_rps,
            config.rate_limit_burst,
        ));
        let tools = Arc::new(ToolRegistry::new(
            engine.clone(),
            auth.clone(),
            audit.clone(),
            config.enable_write_tools,
            config.require_user_consent,
        ));

        Ok(Self {
            config,
            auth,
            tools,
            audit,
            rate_limiter,
            security,
            engine,
            shutdown_tx: Mutex::new(None),
            active_sessions: Arc::new(RwLock::new(HashMap::new())),
            stats: Arc::new(RwLock::new(ServerStats::default())),
        })
    }

    /// Start the MCP server
    #[instrument(skip(self))]
    pub async fn start(&self) -> Result<()> {
        let socket_path = self.get_socket_path().await?;
        
        // Remove stale socket
        let _ = tokio::fs::remove_file(&socket_path).await;

        let listener = UnixListener::bind(&socket_path)
            .context("Failed to bind Unix socket")?;

        // Set secure permissions (owner only)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = tokio::fs::metadata(&socket_path).await?.permissions();
            perms.set_mode(0o600);
            tokio::fs::set_permissions(&socket_path, perms).await?;
        }

        info!("MCP Server listening on {}", socket_path.display());

        // Update stats
        {
            let mut stats = self.stats.write().await;
            stats.started_at = Some(chrono::Utc::now());
        }

        // Spawn stats updater
        let stats_clone = self.stats.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(60));
            let start = std::time::Instant::now();
            loop {
                interval.tick().await;
                let mut stats = stats_clone.write().await;
                stats.uptime_secs = start.elapsed().as_secs();
            }
        });

        // Spawn cleanup task
        self.spawn_cleanup_task().await;

        // Accept connections
        let server = self.clone_for_accept();
        tokio::spawn(async move {
            server.accept_loop(listener).await;
        });

        Ok(())
    }

    /// Stop the MCP server
    pub async fn stop(&self) -> Result<()> {
        // Send shutdown signal
        if let Some(tx) = self.shutdown_tx.lock().await.take() {
            let _ = tx.send(());
        }

        // Close all active sessions
        let mut sessions = self.active_sessions.write().await;
        for (_, mut session) in sessions.drain() {
            session.terminate();
        }

        // Remove socket file
        let socket_path = self.get_socket_path().await?;
        let _ = tokio::fs::remove_file(&socket_path).await;

        info!("MCP Server stopped");
        Ok(())
    }

    /// Get socket path in app files directory
    async fn get_socket_path(&self) -> Result<std::path::PathBuf> {
        // This would be provided by Kotlin side via JNI
        // For now, use a default
        Ok(std::path::PathBuf::from(&self.config.socket_path))
    }

    /// Clone for accept loop (workaround for self reference)
    fn clone_for_accept(&self) -> AcceptServer {
        AcceptServer {
            config: self.config.clone(),
            auth: self.auth.clone(),
            tools: self.tools.clone(),
            audit: self.audit.clone(),
            rate_limiter: self.rate_limiter.clone(),
            engine: self.engine.clone(),
            active_sessions: self.active_sessions.clone(),
            stats: self.stats.clone(),
        }
    }

    /// Spawn periodic cleanup tasks
    async fn spawn_cleanup_task(&self) {
        let auth = self.auth.clone();
        let audit = self.audit.clone();
        let sessions = self.active_sessions.clone();
        let retention = Duration::from_secs(self.config.audit_retention_days as u64 * 86400);

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(3600)); // Hourly
            loop {
                interval.tick().await;
                auth.cleanup_expired_sessions().await;
                audit.cleanup_old_entries(retention).await;
                
                // Clean terminated sessions
                let mut sess = sessions.write().await;
                sess.retain(|_, s| !s.is_terminated());
            }
        });
    }

    /// Get server statistics
    pub async fn stats(&self) -> ServerStats {
        self.stats.read().await.clone()
    }

    /// Get audit log entries
    pub async fn audit_log(&self, limit: usize, offset: usize) -> Vec<AuditEntry> {
        self.audit.get_entries(limit, offset).await
    }

    /// Generate new auth token (for initial setup)
    pub async fn generate_token(&self, permissions: Vec<Permission>) -> Result<String> {
        self.auth.generate_token(permissions).await
    }

    /// Revoke a token
    pub async fn revoke_token(&self, token: &str) -> Result<bool> {
        self.auth.revoke_token(token).await
    }

    /// List active tokens
    pub async fn list_tokens(&self) -> Vec<Session> {
        self.auth.list_sessions().await
    }
}

/// Server handle for accept loop (avoids self-referential issues)
struct AcceptServer {
    config: McpServerConfig,
    auth: Arc<AuthManager>,
    tools: Arc<ToolRegistry>,
    audit: Arc<AuditLogger>,
    rate_limiter: Arc<RateLimiter>,
    engine: Arc<SanadDnsEngine>,
    active_sessions: Arc<RwLock<HashMap<String, Session>>>,
    stats: Arc<RwLock<ServerStats>>,
}

impl AcceptServer {
    async fn accept_loop(self, listener: UnixListener) {
        let mut connection_count = 0;
        
        loop {
            match listener.accept().await {
                Ok((mut stream, _addr)) => {
                    // Check connection limit
                    if connection_count >= self.config.max_connections {
                        warn!("Max connections reached, rejecting new connection");
                        let _ = stream.shutdown().await;
                        continue;
                    }

                    connection_count += 1;
                    let server = self.clone();
                    
                    tokio::spawn(async move {
                        let result = server.handle_connection(stream).await;
                        connection_count -= 1;
                        if let Err(e) = result {
                            error!("Connection error: {}", e);
                        }
                    });
                }
                Err(e) => {
                    error!("Accept error: {}", e);
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    }

    async fn handle_connection(self, stream: UnixStream) -> Result<()> {
        let peer_cred = Self::get_peer_credentials(&stream)?;
        debug!("New connection from UID: {:?}", peer_cred);

        // Verify same UID (same app sandbox)
        if !Self::verify_same_app(&peer_cred).await {
            warn!("Connection from different UID rejected");
            bail!("Permission denied: different user");
        }

        let (rd, wr) = stream.into_split();
        let mut reader = BufReader::new(rd);
        let mut writer = wr;

        let mut line = String::new();
        let mut session_id: Option<String> = None;
        let mut authenticated = false;

        loop {
            line.clear();
            let bytes_read = tokio::time::timeout(
                Duration::from_secs(self.config.request_timeout_secs),
                reader.read_line(&mut line),
            ).await??;

            if bytes_read == 0 {
                break; // EOF
            }

            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            // Parse JSON-RPC message
            let msg: JsonRpcMessage = match serde_json::from_str(line) {
                Ok(msg) => msg,
                Err(e) => {
                    let resp = McpResponse::error(
                        None,
                        -32700,
                        "Parse error",
                        Some(json!({ "details": e.to_string() })),
                    );
                    Self::send_response(&mut writer, &resp).await?;
                    continue;
                }
            };

            // Handle authentication
            if !authenticated {
                match self.handle_auth(&msg, &mut writer, &mut session_id).await? {
                    AuthResult::Authenticated(sid) => {
                        authenticated = true;
                        session_id = Some(sid);
                    }
                    AuthResult::Pending => continue,
                    AuthResult::Rejected => break,
                }
                continue;
            }

            // Rate limiting
            if let Some(sid) = &session_id {
                if !self.rate_limiter.check_limit(sid).await {
                    let mut stats = self.stats.write().await;
                    stats.rate_limited_requests += 1;
                    
                    let resp = McpResponse::error(
                        msg.id.clone(),
                        -32000,
                        "Rate limit exceeded",
                        None,
                    );
                    Self::send_response(&mut writer, &resp).await?;
                    continue;
                }
            }

            // Process request
            self.process_request(msg, &mut writer, session_id.as_deref()).await?;
        }

        // Cleanup session
        if let Some(sid) = session_id {
            self.active_sessions.write().await.remove(&sid);
            let mut stats = self.stats.write().await;
            if stats.active_connections > 0 {
                stats.active_connections -= 1;
            }
        }

        Ok(())
    }

    async fn handle_auth(
        &self,
        msg: &JsonRpcMessage,
        writer: &mut tokio::net::unix::OwnedWriteHalf,
        session_id: &mut Option<String>,
    ) -> Result<AuthResult> {
        // Expect initialize request with auth token
        if msg.method == "initialize" {
            let params = msg.params.as_ref().and_then(|v| v.as_object());
            let token = params.and_then(|p| p.get("auth_token")).and_then(|v| v.as_str());
            
            if let Some(token) = token {
                match self.auth.validate_token(token).await {
                    Ok(session) => {
                        let sid = session.id.clone();
                        self.active_sessions.write().await.insert(sid.clone(), session);
                        *session_id = Some(sid.clone());
                        
                        let mut stats = self.stats.write().await;
                        stats.total_connections += 1;
                        stats.active_connections += 1;
                        
                        // Send initialize response
                        let resp = McpResponse::success(
                            msg.id.clone(),
                            json!({
                                "protocolVersion": "2024-11-05",
                                "capabilities": {
                                    "tools": {}
                                },
                                "serverInfo": {
                                    "name": "sanad-dns",
                                    "version": env!("CARGO_PKG_VERSION"),
                                },
                                "sessionId": sid,
                            }),
                        );
                        Self::send_response(writer, &resp).await?;
                        
                        Ok(AuthResult::Authenticated(sid))
                    }
                    Err(e) => {
                        let mut stats = self.stats.write().await;
                        stats.auth_failures += 1;
                        
                        let resp = McpResponse::error(
                            msg.id.clone(),
                            -32001,
                            "Authentication failed",
                            Some(json!({ "details": e.to_string() })),
                        );
                        Self::send_response(writer, &resp).await?;
                        Ok(AuthResult::Rejected)
                    }
                }
            } else {
                // Request auth token
                let resp = McpResponse::error(
                    msg.id.clone(),
                    -32002,
                    "Authentication required",
                    Some(json!({ 
                        "message": "Provide auth_token in initialize params",
                        "token_endpoint": "sanad://mcp/token"
                    })),
                );
                Self::send_response(writer, &resp).await?;
                Ok(AuthResult::Pending)
            }
        } else {
            let resp = McpResponse::error(
                msg.id.clone(),
                -32600,
                "Invalid request: must initialize first",
                None,
            );
            Self::send_response(writer, &resp).await?;
            Ok(AuthResult::Rejected)
        }
    }

    async fn process_request(
        &self,
        msg: JsonRpcMessage,
        writer: &mut tokio::net::unix::OwnedWriteHalf,
        session_id: Option<&str>,
    ) -> Result<()> {
        let start = Instant::now();
        
        let response = match msg.method.as_str() {
            "tools/list" => self.handle_tools_list(msg.id).await,
            "tools/call" => self.handle_tool_call(msg, session_id).await,
            "resources/list" => self.handle_resources_list(msg.id).await,
            "resources/read" => self.handle_resource_read(msg, session_id).await,
            "prompts/list" => self.handle_prompts_list(msg.id).await,
            "prompts/get" => self.handle_prompt_get(msg, session_id).await,
            "ping" => McpResponse::success(msg.id, json!({})),
            _ => McpResponse::error(
                msg.id,
                -32601,
                "Method not found",
                Some(json!({ "method": msg.method })),
            ),
        };

        // Update stats
        let mut stats = self.stats.write().await;
        stats.total_requests += 1;
        if response.error.is_none() {
            stats.successful_requests += 1;
        } else {
            stats.failed_requests += 1;
        }

        Self::send_response(writer, &response).await?;
        
        debug!("Request processed in {:?}", start.elapsed());
        Ok(())
    }

    async fn handle_tools_list(&self, id: Option<Value>) -> McpResponse {
        let tools = self.tools.list_tools().await;
        McpResponse::success(id, json!({ "tools": tools }))
    }

    async fn handle_tool_call(
        &self,
        msg: JsonRpcMessage,
        session_id: Option<&str>,
    ) -> McpResponse {
        let params = match msg.params {
            Some(p) => p,
            None => return McpResponse::error(msg.id, -32602, "Missing params", None),
        };

        let tool_name = match params.get("name").and_then(|v| v.as_str()) {
            Some(n) => n,
            None => return McpResponse::error(msg.id, -32602, "Missing tool name", None),
        };

        let arguments = params.get("arguments").cloned().unwrap_or(json!({}));

        let session = session_id.and_then(|sid| {
            futures::executor::block_on(async {
                self.active_sessions.read().await.get(sid).cloned()
            })
        });

        match self.tools.call_tool(tool_name, arguments, session).await {
            Ok(result) => {
                if tool_name.starts_with("write_") || tool_name.starts_with("delete_") || tool_name.starts_with("update_") {
                    let mut stats = self.stats.write().await;
                    stats.write_operations += 1;
                }
                McpResponse::success(msg.id, json!({ "content": result.content, "isError": result.is_error }))
            }
            Err(e) => {
                if tool_name.starts_with("write_") || tool_name.starts_with("delete_") || tool_name.starts_with("update_") {
                    let mut stats = self.stats.write().await;
                    stats.blocked_write_operations += 1;
                }
                McpResponse::error(msg.id, -32003, "Tool execution failed", Some(json!({ "error": e.to_string() })))
            }
        }
    }

    async fn handle_resources_list(&self, id: Option<Value>) -> McpResponse {
        let resources = vec![
            json!({
                "uri": "sanad://stats",
                "name": "Server Statistics",
                "description": "Real-time DNS server statistics",
                "mimeType": "application/json",
            }),
            json!({
                "uri": "sanad://cache-stats",
                "name": "Cache Statistics",
                "description": "DNS cache performance metrics",
                "mimeType": "application/json",
            }),
            json!({
                "uri": "sanad://filter-stats",
                "name": "Filter Statistics",
                "description": "Filtering engine statistics",
                "mimeType": "application/json",
            }),
            json!({
                "uri": "sanad://query-log",
                "name": "Query Log",
                "description": "Recent DNS queries",
                "mimeType": "application/json",
            }),
            json!({
                "uri": "sanad://config",
                "name": "Current Configuration",
                "description": "Active SANAD-DNS configuration",
                "mimeType": "application/yaml",
            }),
        ];
        McpResponse::success(id, json!({ "resources": resources }))
    }

    async fn handle_resource_read(&self, msg: JsonRpcMessage, session_id: Option<&str>) -> McpResponse {
        let params = match msg.params {
            Some(p) => p,
            None => return McpResponse::error(msg.id, -32602, "Missing params", None),
        };

        let uri = match params.get("uri").and_then(|v| v.as_str()) {
            Some(u) => u,
            None => return McpResponse::error(msg.id, -32602, "Missing URI", None),
        };

        let content = match uri {
            "sanad://stats" => self.get_stats_resource().await,
            "sanad://cache-stats" => self.get_cache_stats_resource().await,
            "sanad://filter-stats" => self.get_filter_stats_resource().await,
            "sanad://query-log" => self.get_query_log_resource().await,
            "sanad://config" => self.get_config_resource().await,
            _ => return McpResponse::error(msg.id, -32004, "Resource not found", Some(json!({ "uri": uri }))),
        };

        McpResponse::success(msg.id, json!({
            "contents": [{
                "uri": uri,
                "mimeType": "application/json",
                "text": content,
            }]
        }))
    }

    async fn handle_prompts_list(&self, id: Option<Value>) -> McpResponse {
        let prompts = vec![
            json!({
                "name": "analyze-traffic",
                "description": "Analyze DNS traffic patterns and suggest optimizations",
                "arguments": [
                    { "name": "duration", "description": "Analysis duration (e.g., '1h', '24h')", "required": true },
                ],
            }),
            json!({
                "name": "block-domain",
                "description": "Generate rule to block a domain with proper syntax",
                "arguments": [
                    { "name": "domain", "description": "Domain to block", "required": true },
                    { "name": "reason", "description": "Reason for blocking", "required": false },
                ],
            }),
            json!({
                "name": "troubleshoot-resolution",
                "description": "Troubleshoot DNS resolution issues for a domain",
                "arguments": [
                    { "name": "domain", "description": "Domain to troubleshoot", "required": true },
                ],
            }),
        ];
        McpResponse::success(id, json!({ "prompts": prompts }))
    }

    async fn handle_prompt_get(&self, msg: JsonRpcMessage, session_id: Option<&str>) -> McpResponse {
        let params = match msg.params {
            Some(p) => p,
            None => return McpResponse::error(msg.id, -32602, "Missing params", None),
        };

        let name = match params.get("name").and_then(|v| v.as_str()) {
            Some(n) => n,
            None => return McpResponse::error(msg.id, -32602, "Missing prompt name", None),
        };

        let prompt = match name {
            "analyze-traffic" => self.prompt_analyze_traffic(params).await,
            "block-domain" => self.prompt_block_domain(params).await,
            "troubleshoot-resolution" => self.prompt_troubleshoot(params).await,
            _ => return McpResponse::error(msg.id, -32005, "Prompt not found", Some(json!({ "name": name }))),
        };

        McpResponse::success(msg.id, json!({ "description": prompt.description, "messages": prompt.messages }))
    }

    // Resource getters
    async fn get_stats_resource(&self) -> String {
        let stats = self.engine.stats();
        serde_json::to_string_pretty(&stats).unwrap_or_default()
    }

    async fn get_cache_stats_resource(&self) -> String {
        let stats = self.engine.cache().stats();
        serde_json::to_string_pretty(&stats).unwrap_or_default()
    }

    async fn get_filter_stats_resource(&self) -> String {
        let stats = self.engine.filter_engine().stats();
        serde_json::to_string_pretty(&stats).unwrap_or_default()
    }

    async fn get_query_log_resource(&self) -> String {
        let logger = self.engine.query_logger();
        let params = QueryLogParams { limit: Some(100), ..Default::default() };
        match logger.query(params).await {
            Ok(entries) => serde_json::to_string_pretty(&entries).unwrap_or_default(),
            Err(_) => "[]".to_string(),
        }
    }

    async fn get_config_resource(&self) -> String {
        // Return sanitized config (no secrets)
        "{}".to_string()
    }

    // Prompt generators
    async fn prompt_analyze_traffic(&self, params: Value) -> PromptResult {
        let duration = params.get("arguments").and_then(|a| a.get("duration")).and_then(|v| v.as_str()).unwrap_or("1h");
        PromptResult {
            description: format!("Analyze DNS traffic for the last {}", duration),
            messages: vec![
                json!({
                    "role": "user",
                    "content": format!("Analyze DNS traffic patterns for the last {}. Look for: 1) Top blocked domains, 2) Unusual query patterns, 3) Cache efficiency, 4) Upstream latency, 5) Security anomalies. Provide actionable recommendations.", duration),
                }),
            ],
        }
    }

    async fn prompt_block_domain(&self, params: Value) -> PromptResult {
        let domain = params.get("arguments").and_then(|a| a.get("domain")).and_then(|v| v.as_str()).unwrap_or("");
        let reason = params.get("arguments").and_then(|a| a.get("reason")).and_then(|v| v.as_str()).unwrap_or("Security policy");
        PromptResult {
            description: format!("Generate block rule for {}", domain),
            messages: vec![
                json!({
                    "role": "user",
                    "content": format!("Create an AdGuard-compatible filter rule to block '{}'. Reason: {}. Provide the exact rule syntax and explain any wildcards used.", domain, reason),
                }),
            ],
        }
    }

    async fn prompt_troubleshoot(&self, params: Value) -> PromptResult {
        let domain = params.get("arguments").and_then(|a| a.get("domain")).and_then(|v| v.as_str()).unwrap_or("");
        PromptResult {
            description: format!("Troubleshoot DNS resolution for {}", domain),
            messages: vec![
                json!({
                    "role": "user",
                    "content": format!("Troubleshoot DNS resolution for '{}'. Check: 1) Is it blocked by filters? 2) Upstream resolution, 3) Cache status, 4) DNSSEC validation, 5) Network connectivity. Provide step-by-step diagnosis.", domain),
                }),
            ],
        }
    }

    // Helpers
    #[cfg(unix)]
    fn get_peer_credentials(stream: &UnixStream) -> Result<u32> {
        use std::os::unix::io::AsRawFd;
        use libc::{getsockopt, SOL_SOCKET, SO_PEERCRED, ucred, socklen_t};

        let fd = stream.as_raw_fd();
        let mut cred: ucred = unsafe { std::mem::zeroed() };
        let mut len: socklen_t = std::mem::size_of::<ucred>() as socklen_t;

        let result = unsafe {
            getsockopt(fd, SOL_SOCKET, SO_PEERCRED, &mut cred as *mut _ as *mut _, &mut len)
        };

        if result == 0 {
            Ok(cred.uid)
        } else {
            bail!("Failed to get peer credentials")
        }
    }

    #[cfg(not(unix))]
    fn get_peer_credentials(_stream: &UnixStream) -> Result<u32> {
        Ok(0)
    }

    async fn verify_same_app(peer_uid: &u32) -> bool {
        let current_uid = unsafe { libc::getuid() };
        *peer_uid == current_uid
    }

    async fn send_response(
        writer: &mut tokio::net::unix::OwnedWriteHalf,
        response: &McpResponse,
    ) -> Result<()> {
        let json = serde_json::to_string(response)?;
        writer.write_all(json.as_bytes()).await?;
        writer.write_all(b"\n").await?;
        writer.flush().await?;
        Ok(())
    }
}

impl Clone for AcceptServer {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            auth: self.auth.clone(),
            tools: self.tools.clone(),
            audit: self.audit.clone(),
            rate_limiter: self.rate_limiter.clone(),
            engine: self.engine.clone(),
            active_sessions: self.active_sessions.clone(),
            stats: self.stats.clone(),
        }
    }
}

// Auth result enum
enum AuthResult {
    Authenticated(String),
    Pending,
    Rejected,
}

// Prompt result
struct PromptResult {
    description: String,
    messages: Vec<Value>,
}

// JNI exports for Kotlin
#[cfg(target_os = "android")]
mod jni_exports {
    use super::*;
    use jni::objects::{JClass, JString};
    use jni::sys::{jlong, jboolean, jstring};
    use jni::JNIEnv;
    use std::sync::Arc;

    static mut MCP_SERVER: Option<Arc<McpServer>> = None;

    #[no_mangle]
    pub extern "system" fn Java_com_sanad_dns_McpService_startServer(
        mut env: JNIEnv,
        _class: JClass,
        config_json: JString,
    ) -> jboolean {
        let config_str: String = env.get_string(&config_json).unwrap_or_default().into();
        let config: McpServerConfig = serde_json::from_str(&config_str).unwrap_or_default();

        // This would need the engine from the main app
        // For now, return false - needs integration with SanadManager
        0
    }

    #[no_mangle]
    pub extern "system" fn Java_com_sanad_dns_McpService_stopServer(
        _env: JNIEnv,
        _class: JClass,
    ) {
        unsafe {
            if let Some(server) = MCP_SERVER.take() {
                let _ = tokio::runtime::Handle::current().block_on(server.stop());
            }
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_sanad_dns_McpService_getStats(
        mut env: JNIEnv,
        _class: JClass,
    ) -> jstring {
        unsafe {
            if let Some(server) = &MCP_SERVER {
                let stats = tokio::runtime::Handle::current().block_on(server.stats());
                let json = serde_json::to_string(&stats).unwrap_or_default();
                env.new_string(json).unwrap().into_raw()
            } else {
                env.new_string("{}").unwrap().into_raw()
            }
        }
    }
}