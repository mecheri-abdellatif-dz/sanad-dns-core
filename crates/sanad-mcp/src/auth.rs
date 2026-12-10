//! Authentication and session management

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, warn};

use super::security::SecurityManager;

/// Permission level for a session
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Permission {
    Read,
    Write,
}

/// MCP session
#[derive(Debug, Clone, Serialize)]
pub struct Session {
    pub id: String,
    pub token: String,
    pub permissions: Vec<Permission>,
    pub terminated: bool,
}

impl Session {
    pub fn terminate(&mut self) {
        self.terminated = true;
    }

    pub fn is_terminated(&self) -> bool {
        self.terminated
    }
}

/// Auth manager
pub struct AuthManager {
    #[allow(dead_code)]
    security: Arc<SecurityManager>,
    sessions: RwLock<HashMap<String, Session>>,
    tokens: RwLock<HashMap<String, Vec<Permission>>>,
}

impl AuthManager {
    pub async fn new(security: Arc<SecurityManager>) -> anyhow::Result<Self> {
        Ok(Self {
            security,
            sessions: RwLock::new(HashMap::new()),
            tokens: RwLock::new(HashMap::new()),
        })
    }

    pub async fn validate_token(&self, token: &str) -> anyhow::Result<Session> {
        let tokens = self.tokens.read().await;
        if let Some(perms) = tokens.get(token) {
            Ok(Session {
                id: token.to_string(),
                token: token.to_string(),
                permissions: perms.clone(),
                terminated: false,
            })
        } else {
            warn!("Invalid token: {}", token);
            anyhow::bail!("Invalid authentication token");
        }
    }

    pub async fn cleanup_expired_sessions(&self) {
        let mut sessions = self.sessions.write().await;
        sessions.retain(|_, s| !s.is_terminated());
    }

    pub async fn generate_token(&self, permissions: Vec<Permission>) -> anyhow::Result<String> {
        let token = uuid::Uuid::new_v4().to_string();
        let perm_count = permissions.len();
        self.tokens.write().await.insert(token.clone(), permissions);
        debug!("Generated token with {} permissions", perm_count);
        Ok(token)
    }

    pub async fn revoke_token(&self, token: &str) -> anyhow::Result<bool> {
        let mut tokens = self.tokens.write().await;
        Ok(tokens.remove(token).is_some())
    }

    pub async fn list_sessions(&self) -> Vec<Session> {
        self.sessions.read().await.values().cloned().collect()
    }

    pub async fn create_session(&self, token: String, permissions: Vec<Permission>) {
        let session = Session {
            id: token.clone(),
            token,
            permissions,
            terminated: false,
        };
        self.sessions
            .write()
            .await
            .insert(session.id.clone(), session);
    }
}
