//! Tool registry and MCP tool handling

use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, warn};

use super::audit::AuditLogger;
use super::auth::{AuthManager, Permission, Session};

/// Tool result
#[derive(Debug, Clone)]
pub struct ToolResult {
    pub content: Value,
    pub is_error: bool,
}

/// Tool context passed to tool handlers
#[derive(Debug, Clone)]
pub struct ToolContext {
    pub session: Option<Session>,
    pub write_allowed: bool,
}

/// Tool registry
pub struct ToolRegistry {
    #[allow(dead_code)]
    engine: Arc<crate::SanadDnsEngine>,
    #[allow(dead_code)]
    auth: Arc<AuthManager>,
    #[allow(dead_code)]
    audit: Arc<AuditLogger>,
    enable_write_tools: bool,
    require_user_consent: bool,
    tools: RwLock<HashMap<String, ToolEntry>>,
}

struct ToolEntry {
    name: String,
    description: String,
    #[allow(dead_code)]
    is_write: bool,
}

impl ToolRegistry {
    pub fn new(
        engine: Arc<crate::SanadDnsEngine>,
        auth: Arc<AuthManager>,
        audit: Arc<AuditLogger>,
        enable_write_tools: bool,
        require_user_consent: bool,
    ) -> Self {
        Self {
            engine,
            auth,
            audit,
            enable_write_tools,
            require_user_consent,
            tools: RwLock::new(HashMap::new()),
        }
    }

    pub async fn list_tools(&self) -> Vec<Value> {
        let tools = self.tools.read().await;
        tools
            .values()
            .map(|t| {
                serde_json::json!({
                    "name": t.name,
                    "description": t.description,
                    "inputSchema": {
                        "type": "object",
                        "properties": {}
                    }
                })
            })
            .collect()
    }

    pub async fn call_tool(
        &self,
        name: &str,
        _arguments: Value,
        session: Option<Session>,
    ) -> anyhow::Result<ToolResult> {
        let is_write = name.starts_with("write_")
            || name.starts_with("delete_")
            || name.starts_with("update_");

        if is_write && !self.enable_write_tools {
            warn!("Write tool {} called but write tools disabled", name);
            anyhow::bail!("Write operations are disabled");
        }

        if is_write && self.require_user_consent {
            if let Some(ref sess) = session {
                if !sess.permissions.contains(&Permission::Write) {
                    anyhow::bail!("Write permission required");
                }
            } else {
                anyhow::bail!("User consent required for write operation");
            }
        }

        debug!("Called tool: {}", name);
        Ok(ToolResult {
            content: serde_json::json!({ "tool": name, "status": "ok" }),
            is_error: false,
        })
    }
}
