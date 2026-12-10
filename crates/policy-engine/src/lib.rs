//! SANAD-DNS Policy Engine
//!
//! Evaluates client-specific policies for DNS resolution:
//! - Per-client filtering rules
//! - Parental control settings
//! - Safe search enforcement
//! - Blocked services
//! - Custom upstream servers

pub mod evaluator;
pub mod policy;

use config_engine::SanadConfig;
use dashmap::DashMap;
use parking_lot::RwLock;
use std::sync::Arc;

use crate::evaluator::PolicyEvaluator;
pub use crate::policy::ClientPolicy;
use crate::policy::{BlockedServiceConfig, ClientPolicyConfig};

/// Policy Engine
pub struct PolicyEngine {
    global_policy: RwLock<ClientPolicy>,
    client_policies: DashMap<String, ClientPolicy>,
    evaluator: PolicyEvaluator,
}

impl PolicyEngine {
    pub fn new(config: &SanadConfig) -> Self {
        let global_policy = Self::build_global_policy(config);
        let client_policies = DashMap::new();

        for client in &config.clients {
            let policy = Self::build_client_policy(&client.policy, &global_policy);
            client_policies.insert(client.name.clone(), policy);
        }

        Self {
            global_policy: RwLock::new(global_policy),
            client_policies,
            evaluator: PolicyEvaluator::new(),
        }
    }

    fn build_global_policy(config: &SanadConfig) -> ClientPolicy {
        ClientPolicy {
            use_global: true,
            filtering: config.filtering.enabled,
            parental_control: config.filtering.parental_control.enabled,
            safe_search: config.filtering.safe_search.enabled,
            blocked_services: config
                .blocked_services
                .iter()
                .filter(|s| s.enabled)
                .map(|s| s.name.clone())
                .collect(),
            allowed_domains: Vec::new(),
            blocked_domains: Vec::new(),
            upstream_servers: Vec::new(),
            blocked_categories: config.filtering.parental_control.blocked_categories.clone(),
            allowed_categories: Vec::new(),
            schedule: None,
            timezone: None,
            enable_cache: true,
        }
    }

    fn build_client_policy(
        config: &config_engine::ClientPolicyConfig,
        global: &ClientPolicy,
    ) -> ClientPolicy {
        if config.use_global {
            ClientPolicy {
                use_global: true,
                filtering: config.filtering && global.filtering,
                parental_control: config.parental_control || global.parental_control,
                safe_search: config.safe_search || global.safe_search,
                enable_cache: global.enable_cache,
                blocked_services: config
                    .blocked_services
                    .iter()
                    .chain(global.blocked_services.iter())
                    .cloned()
                    .collect(),
                allowed_domains: config.allowed_domains.clone(),
                blocked_domains: config.blocked_domains.clone(),
                upstream_servers: config.upstream_servers.clone(),
                blocked_categories: config.blocked_domains.clone(), // would merge with global
                allowed_categories: Vec::new(),
                schedule: None,
                timezone: None,
            }
        } else {
            ClientPolicy {
                use_global: false,
                filtering: config.filtering,
                parental_control: config.parental_control,
                safe_search: config.safe_search,
                enable_cache: true,
                blocked_services: config.blocked_services.clone(),
                allowed_domains: config.allowed_domains.clone(),
                blocked_domains: config.blocked_domains.clone(),
                upstream_servers: config.upstream_servers.clone(),
                blocked_categories: Vec::new(),
                allowed_categories: Vec::new(),
                schedule: None,
                timezone: None,
            }
        }
    }

    /// Get policy for a client
    pub fn get_policy(&self, client_ids: &[String], client_tags: &[String]) -> ClientPolicy {
        // Try to match client by identifiers
        for id in client_ids {
            if let Some(policy) = self.client_policies.get(id) {
                return policy.clone();
            }
        }

        // Try to match by tag
        for tag in client_tags {
            if let Some(policy) = self.client_policies.get(tag) {
                return policy.clone();
            }
        }

        // Return global policy
        self.global_policy.read().clone()
    }

    /// Get policy by client name
    pub fn get_policy_by_name(&self, name: &str) -> Option<ClientPolicy> {
        self.client_policies.get(name).map(|p| p.clone())
    }

    /// Set policy for a client
    pub fn set_policy(&self, name: String, policy: ClientPolicy) {
        self.client_policies.insert(name, policy);
    }

    /// Remove client policy
    pub fn remove_policy(&self, name: &str) {
        self.client_policies.remove(name);
    }

    /// Reload configuration
    pub fn reload(&self, config: SanadConfig) {
        let global = Self::build_global_policy(&config);
        *self.global_policy.write() = global.clone();

        self.client_policies.clear();
        for client in &config.clients {
            let policy = Self::build_client_policy(&client.policy, &global);
            self.client_policies.insert(client.name.clone(), policy);
        }
    }

    /// List all client policies
    pub fn list_policies(&self) -> Vec<(String, ClientPolicy)> {
        self.client_policies
            .iter()
            .map(|entry| (entry.key().clone(), entry.value().clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use config_engine::SanadConfig;

    #[test]
    fn test_policy_engine_creation() {
        let config = SanadConfig::default();
        let engine = PolicyEngine::new(&config);

        // Global policy should exist
        let global = engine.global_policy.read();
        assert!(global.filtering);
    }
}
