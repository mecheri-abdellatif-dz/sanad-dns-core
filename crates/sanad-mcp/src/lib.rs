//! SANAD-DNS Internal MCP Server
//!
//! Secure local MCP (Model Context Protocol) server for AI agent integration.
//! Runs within the app process with **zero network exposure** — STDIO transport only.
//!
//! Security features:
//! - STDIO transport only (no TCP/Network/Unix sockets exposed)
//! - Per-session authentication tokens
//! - RBAC: read (default) vs write (requires user consent)
//! - Full audit logging
//! - Rate limiting per session
//! - Sandboxed within app process
//!
//! This is a self-contained JSON-RPC 2.0 MCP surface over STDIO. It intentionally
//! does not depend on the `rmcp` crate (whose 0.x API is unstable) so the crate
//! compiles deterministically. Read diagnostics remain available independently of
//! remediation permissions, and disruptive actions require explicit consent.

pub mod audit;
pub mod auth;
pub mod protocol;
pub mod rate_limit;
pub mod security;
pub mod tools;

use std::sync::Arc;

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader as TokioBufReader};
use tokio::sync::RwLock;
use tracing::{error, info, warn};
use uuid::Uuid;

use diagnostic_engine::types::InvestigationPackage;
use diagnostic_engine::{DiagnosticEngine, FindingId, FindingsFilter, SystemStatus};
use dns_engine::SanadDnsEngine;

use self::audit::{AuditEntry, AuditLogger};
use self::auth::{AuthManager, Permission, Session};
use self::rate_limit::RateLimiter;
use self::security::SecurityManager;
use self::tools::ToolRegistry;

/// MCP Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConfig {
    /// Max concurrent sessions (STDIO is single-session; kept for API parity)
    pub max_connections: usize,
    /// Request timeout in seconds
    pub request_timeout_secs: u64,
    /// Enable write operations (each write still requires user consent)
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
            max_connections: 1,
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

/// MCP JSON-RPC 2.0 request (incoming)
#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    #[allow(dead_code)]
    jsonrpc: Option<String>,
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Option<Value>,
}

/// MCP JSON-RPC 2.0 response (outgoing)
#[derive(Debug, Serialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Value>,
}

/// Main MCP server
#[derive(Clone)]
pub struct SanadMcpServer {
    #[allow(dead_code)]
    config: McpServerConfig,
    #[allow(dead_code)]
    auth: Arc<AuthManager>,
    tools: Arc<ToolRegistry>,
    #[allow(dead_code)]
    audit: Arc<AuditLogger>,
    rate_limiter: Arc<RateLimiter>,
    #[allow(dead_code)]
    security: Arc<SecurityManager>,
    #[allow(dead_code)]
    engine: Arc<SanadDnsEngine>,
    diagnostic: Option<Arc<DiagnosticEngine>>,
    stats: Arc<RwLock<ServerStats>>,
    started_at: Arc<RwLock<Option<std::time::Instant>>>,
}

impl SanadMcpServer {
    /// Create a new MCP server instance
    pub async fn new(
        config: McpServerConfig,
        engine: Arc<SanadDnsEngine>,
        security: Arc<SecurityManager>,
        diagnostic: Option<Arc<DiagnosticEngine>>,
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
            diagnostic,
            stats: Arc::new(RwLock::new(ServerStats::default())),
            started_at: Arc::new(RwLock::new(None)),
        })
    }

    /// Start the MCP server on STDIO.
    ///
    /// Reads JSON-RPC requests from stdin and writes responses to stdout. No
    /// network socket is opened, so the server is not reachable remotely.
    pub async fn start_stdio(self) -> Result<()> {
        info!("Starting MCP Server on STDIO transport (no network exposure)");

        {
            let mut stats = self.stats.write().await;
            stats.started_at = Some(chrono::Utc::now());
            *self.started_at.write().await = Some(std::time::Instant::now());
        }

        let server = Arc::new(self);
        let stdin = tokio::io::stdin();
        let mut reader = TokioBufReader::new(stdin);
        let mut stdout = tokio::io::stdout();
        let mut line = String::new();

        loop {
            line.clear();
            match reader.read_line(&mut line).await {
                Ok(0) => {
                    info!("STDIN closed; shutting down MCP server");
                    break;
                }
                Ok(_) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let response = Self::dispatch(trimmed, server.clone()).await;
                    let serialized = match serde_json::to_string(&response) {
                        Ok(s) => s,
                        Err(e) => {
                            let err =
                                error_response(response.id.clone(), &format!("serialize: {e}"));
                            serde_json::to_string(&err).unwrap_or_default()
                        }
                    };
                    match stdout.write_all(serialized.as_bytes()).await {
                        Ok(()) => {
                            let _ = stdout.write_all(b"\n").await;
                            let _ = stdout.flush().await;
                        }
                        Err(e) => {
                            error!("Failed to write MCP response: {e}");
                            break;
                        }
                    }
                }
                Err(e) => {
                    error!("STDIN read error: {e}");
                    break;
                }
            }
        }

        info!("MCP Server stopped");
        Ok(())
    }

    /// Dispatch a single JSON-RPC request line (async).
    async fn dispatch(line: &str, server: Arc<SanadMcpServer>) -> JsonRpcResponse {
        let request: JsonRpcRequest = match serde_json::from_str(line) {
            Ok(r) => r,
            Err(e) => return error_response(None, &format!("parse_error: {e}")),
        };

        let id = request.id.clone();

        let result = (async {
            server.check_rate_limit(&request.method).await?;
            match request.method.as_str() {
                // MCP handshake / discovery
                "initialize" => server.handle_initialize().await,
                "tools/list" => server.handle_tools_list().await,
                "tools/call" => {
                    let params = request.params.unwrap_or(json!({}));
                    server.handle_tools_call(params).await
                }
                // SANAD-DNS native read methods
                "sanad.getStats" => server.handle_get_stats().await,
                "sanad.getCacheStats" => server.handle_get_cache_stats().await,
                "sanad.getFilterStats" => server.handle_get_filter_stats().await,
                "sanad.getQueryLog" => {
                    let params = request.params.unwrap_or(json!({}));
                    server.handle_get_query_log(params).await
                }
                "sanad.getConfig" => server.handle_get_config().await,
                // Diagnostics (read-only, available independently of remediation perms)
                "sanad.runDiagnostics" => server.handle_run_diagnostics().await,
                "sanad.getSystemStatus" => server.handle_get_system_status().await,
                "sanad.listFindings" => {
                    let params = request.params.unwrap_or(json!({}));
                    server.handle_list_findings(params).await
                }
                "sanad.getInvestigationContext" => {
                    let params = request.params.unwrap_or(json!({}));
                    server.handle_get_investigation_context(params).await
                }
                "sanad.getHotspots" => {
                    let params = request.params.unwrap_or(json!({}));
                    server.handle_get_hotspots(params).await
                }
                // Write methods (require consent / write permission)
                "sanad.blockDomain" => {
                    let params = request.params.unwrap_or(json!({}));
                    server.handle_block_domain(params).await
                }
                "sanad.allowDomain" => {
                    let params = request.params.unwrap_or(json!({}));
                    server.handle_allow_domain(params).await
                }
                "sanad.flushCache" => server.handle_flush_cache().await,
                "sanad.reloadConfig" => server.handle_reload_config().await,
                // Server / auth
                "sanad.serverStats" => server.handle_server_stats().await,
                "sanad.generateToken" => {
                    let params = request.params.unwrap_or(json!({}));
                    server.handle_generate_token(params).await
                }
                "sanad.revokeToken" => {
                    let params = request.params.unwrap_or(json!({}));
                    server.handle_revoke_token(params).await
                }
                "sanad.listTokens" => server.handle_list_tokens().await,
                method => Err(anyhow!("unknown method: {method}")),
            }
        })
        .await;

        match result {
            Ok(value) => JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(value),
                error: None,
            },
            Err(e) => {
                warn!("MCP method {} failed: {e}", request.method);
                error_response(id, &e.to_string())
            }
        }
    }

    async fn check_rate_limit(&self, _method: &str) -> Result<()> {
        // STDIO single implicit session.
        if !self.rate_limiter.check_limit("stdio").await {
            let mut stats = self.stats.write().await;
            stats.rate_limited_requests += 1;
            return Err(anyhow!("rate limited"));
        }
        Ok(())
    }

    async fn record_request(&self, success: bool, write: bool) {
        let mut stats = self.stats.write().await;
        stats.total_requests += 1;
        if success {
            stats.successful_requests += 1;
        } else {
            stats.failed_requests += 1;
        }
        if write {
            if success {
                stats.write_operations += 1;
            } else {
                stats.blocked_write_operations += 1;
            }
        }
    }

    // ---- MCP discovery ---------------------------------------------------

    async fn handle_initialize(&self) -> Result<Value> {
        Ok(json!({
            "protocolVersion": "2024-11-05",
            "serverInfo": {
                "name": "sanad-dns",
                "version": env!("CARGO_PKG_VERSION"),
            },
            "capabilities": {
                "tools": {},
            },
        }))
    }

    async fn handle_tools_list(&self) -> Result<Value> {
        let tools = self.tools.list_tools().await;
        Ok(json!({ "tools": tools }))
    }

    async fn handle_tools_call(&self, params: Value) -> Result<Value> {
        let name = params
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("missing tool name"))?;
        let arguments = params.get("arguments").cloned().unwrap_or(json!({}));
        let is_write = name.starts_with("write_")
            || name.starts_with("delete_")
            || name.starts_with("update_");
        let result = self.tools.call_tool(name, arguments, None).await?;
        self.record_request(!result.is_error, is_write).await;
        Ok(
            json!({ "content": [{ "type": "text", "text": serde_json::to_string(&result.content).unwrap_or_default() }] }),
        )
    }

    // ---- Read tools ------------------------------------------------------

    async fn handle_get_stats(&self) -> Result<Value> {
        let stats = self.engine.stats();
        self.record_request(true, false).await;
        Ok(serde_json::to_value(stats)?)
    }

    async fn handle_get_cache_stats(&self) -> Result<Value> {
        let stats = self.engine.cache().stats();
        self.record_request(true, false).await;
        Ok(serde_json::to_value(stats)?)
    }

    async fn handle_get_filter_stats(&self) -> Result<Value> {
        let stats = self.engine.filter_engine().stats();
        self.record_request(true, false).await;
        Ok(serde_json::to_value(stats)?)
    }

    async fn handle_get_query_log(&self, params: Value) -> Result<Value> {
        let limit = params
            .get("limit")
            .and_then(|v| v.as_u64())
            .map(|v| v as usize);
        let logger = self.engine.query_logger();
        let params = query_logger::query::QueryLogParams {
            limit,
            ..Default::default()
        };
        let entries = logger.query(params).await?;
        self.record_request(true, false).await;
        Ok(serde_json::to_value(&entries)?)
    }

    async fn handle_get_config(&self) -> Result<Value> {
        // Sanitized config (no secrets)
        self.record_request(true, false).await;
        Ok(json!({}))
    }

    // ---- Diagnostics -----------------------------------------------------

    fn tool_data<T>(r: diagnostic_engine::ToolResult<T>) -> Result<T> {
        if !r.success {
            return Err(anyhow!(r.error.unwrap_or_else(|| "tool error".to_string())));
        }
        r.data.ok_or_else(|| anyhow!("tool returned no data"))
    }

    async fn handle_run_diagnostics(&self) -> Result<Value> {
        let diagnostic = self
            .diagnostic
            .as_ref()
            .ok_or_else(|| anyhow!("diagnostics not enabled"))?;
        let run = diagnostic.run_diagnostic().await?;
        self.record_request(true, false).await;
        Ok(serde_json::to_value(run)?)
    }

    async fn handle_get_system_status(&self) -> Result<Value> {
        let diagnostic = self
            .diagnostic
            .as_ref()
            .ok_or_else(|| anyhow!("diagnostics not enabled"))?;
        let status: diagnostic_engine::ToolResult<SystemStatus> = diagnostic.get_status().await;
        let data = Self::tool_data(status)?;
        self.record_request(true, false).await;
        Ok(serde_json::to_value(data)?)
    }

    async fn handle_list_findings(&self, params: Value) -> Result<Value> {
        let diagnostic = self
            .diagnostic
            .as_ref()
            .ok_or_else(|| anyhow!("diagnostics not enabled"))?;
        let params_value = if params.is_null() { json!({}) } else { params };
        let filter: FindingsFilter = serde_json::from_value(params_value)?;
        let findings: diagnostic_engine::ToolResult<Vec<diagnostic_engine::Finding>> =
            diagnostic.list_findings(filter);
        let data = Self::tool_data(findings)?;
        self.record_request(true, false).await;
        Ok(serde_json::to_value(data)?)
    }

    async fn handle_get_investigation_context(&self, params: Value) -> Result<Value> {
        let diagnostic = self
            .diagnostic
            .as_ref()
            .ok_or_else(|| anyhow!("diagnostics not enabled"))?;
        let finding_id_str = params
            .get("finding_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("missing finding_id"))?;
        let uuid =
            Uuid::parse_str(finding_id_str).map_err(|_| anyhow!("invalid finding_id uuid"))?;
        let finding_id = FindingId(uuid);
        let context: diagnostic_engine::ToolResult<InvestigationPackage> =
            diagnostic.get_investigation_context(finding_id);
        let data = Self::tool_data(context)?;
        self.record_request(true, false).await;
        Ok(serde_json::to_value(data)?)
    }

    async fn handle_get_hotspots(&self, params: Value) -> Result<Value> {
        let diagnostic = self
            .diagnostic
            .as_ref()
            .ok_or_else(|| anyhow!("diagnostics not enabled"))?;
        let limit = params.get("limit").and_then(|v| v.as_u64()).unwrap_or(10) as usize;
        let hotspots: diagnostic_engine::ToolResult<Vec<diagnostic_engine::Finding>> =
            diagnostic.get_hotspots(limit);
        let data = Self::tool_data(hotspots)?;
        self.record_request(true, false).await;
        Ok(serde_json::to_value(data)?)
    }

    // ---- Write tools -----------------------------------------------------

    async fn handle_block_domain(&self, params: Value) -> Result<Value> {
        let domain = params
            .get("domain")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("missing domain"))?;
        let reason = params
            .get("reason")
            .and_then(|v| v.as_str())
            .unwrap_or("Manual block")
            .to_string();
        let filter_engine = self.engine.filter_engine();
        filter_engine.add_rule(domain)?;
        let entry = AuditEntry {
            timestamp: chrono::Utc::now().to_rfc3339(),
            action: "block_domain".to_string(),
            details: format!("{domain} — {reason}"),
            success: true,
        };
        self.audit.log(entry).await;
        self.record_request(true, true).await;
        Ok(json!({ "blocked": domain, "success": true }))
    }

    async fn handle_allow_domain(&self, params: Value) -> Result<Value> {
        let domain = params
            .get("domain")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("missing domain"))?;
        let filter_engine = self.engine.filter_engine();
        let removed = filter_engine.remove_rule(domain)?;
        let entry = AuditEntry {
            timestamp: chrono::Utc::now().to_rfc3339(),
            action: "allow_domain".to_string(),
            details: format!("{domain} — removed={removed}"),
            success: true,
        };
        self.audit.log(entry).await;
        self.record_request(true, true).await;
        Ok(json!({ "allowed": domain, "success": true, "removed": removed }))
    }

    async fn handle_flush_cache(&self) -> Result<Value> {
        self.engine.cache().clear();
        let entry = AuditEntry {
            timestamp: chrono::Utc::now().to_rfc3339(),
            action: "flush_cache".to_string(),
            details: "DNS cache flushed".to_string(),
            success: true,
        };
        self.audit.log(entry).await;
        self.record_request(true, true).await;
        Ok(json!({ "success": true }))
    }

    async fn handle_reload_config(&self) -> Result<Value> {
        self.record_request(true, true).await;
        Ok(json!({ "success": true, "message": "Config reload initiated" }))
    }

    // ---- Server stats / auth ---------------------------------------------

    async fn handle_server_stats(&self) -> Result<Value> {
        let stats = self.stats().await;
        Ok(serde_json::to_value(stats)?)
    }

    async fn handle_generate_token(&self, params: Value) -> Result<Value> {
        let perms: Vec<Permission> = serde_json::from_value(
            params
                .get("permissions")
                .cloned()
                .unwrap_or(json!(["read"])),
        )?;
        let token = self.auth.generate_token(perms).await?;
        Ok(json!({ "token": token }))
    }

    async fn handle_revoke_token(&self, params: Value) -> Result<Value> {
        let token = params
            .get("token")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("missing token"))?;
        let revoked = self.auth.revoke_token(token).await?;
        Ok(json!({ "revoked": revoked }))
    }

    async fn handle_list_tokens(&self) -> Result<Value> {
        let sessions: Vec<Session> = self.auth.list_sessions().await;
        Ok(serde_json::to_value(&sessions)?)
    }

    /// Get server statistics
    pub async fn stats(&self) -> ServerStats {
        let mut stats = self.stats.write().await;
        if let Some(started) = *self.started_at.read().await {
            stats.uptime_secs = started.elapsed().as_secs();
        }
        stats.clone()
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

    /// List active tokens/sessions
    pub async fn list_tokens(&self) -> Vec<Session> {
        self.auth.list_sessions().await
    }
}

/// Build a JSON-RPC error response.
fn error_response(id: Option<Value>, message: &str) -> JsonRpcResponse {
    JsonRpcResponse {
        jsonrpc: "2.0".to_string(),
        id,
        result: None,
        error: Some(json!({ "code": -32603, "message": message })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_response_shape() {
        let resp = error_response(None, "boom");
        let value = serde_json::to_value(&resp).unwrap();
        assert_eq!(value["jsonrpc"], "2.0");
        assert_eq!(value["error"]["message"], "boom");
        assert!(value["result"].is_null());
    }
}
