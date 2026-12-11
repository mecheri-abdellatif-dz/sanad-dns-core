//! API Models
//!
//! Internal models used by handlers. Public API contracts are in the `api` module.

use crate::api::*;
use config_engine::SanadConfig;
use diagnostic_engine::DiagnosticEngine;
use dns_cache::DnsCache;
use dns_engine::SanadDnsEngine;
use filter_index::FilterEngine;
use policy_engine::PolicyEngine;
use query_logger::QueryLogger;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// API State shared across handlers
#[derive(Clone)]
pub struct ApiState {
    pub config: Arc<tokio::sync::RwLock<SanadConfig>>,
    pub engine: Arc<SanadDnsEngine>,
    pub cache: Arc<DnsCache>,
    pub filter_engine: Arc<FilterEngine>,
    pub policy_engine: Arc<PolicyEngine>,
    pub query_logger: Arc<QueryLogger>,
    pub diagnostic: Option<Arc<DiagnosticEngine>>,
}

/// Re-export API response types
pub use crate::api::{ApiResponseSchema as ApiResponse, EmptyResponse, ProblemDetails};
pub use crate::api::{HealthResponseSchema as HealthResponse, PaginatedResponse, StatsResponseSchema as StatsResponse};

/// Config update request
#[derive(Debug, Deserialize, ToSchema)]
#[schema(as = ConfigUpdateRequest)]
pub struct ConfigUpdateRequest {
    pub config: SanadConfigRequestSchema,
}

/// Filter list request
#[derive(Debug, Deserialize, ToSchema)]
#[schema(as = FilterListRequest)]
pub struct FilterListRequest {
    pub name: String,
    pub url: Option<String>,
    pub path: Option<String>,
    pub format: Option<FilterListFormatSchema>,
    pub enabled: bool,
}

/// Custom rule request
#[derive(Debug, Deserialize, ToSchema)]
#[schema(as = CustomRuleRequest)]
pub struct CustomRuleRequest {
    pub rule_type: String,
    pub pattern: String,
    pub action: String,
    pub comment: Option<String>,
}

/// Client policy request
#[derive(Debug, Deserialize, ToSchema)]
#[schema(as = ClientPolicyRequest)]
pub struct ClientPolicyRequest {
    pub name: String,
    pub ids: Vec<ClientIdentifierSchema>,
    pub tags: Vec<String>,
    pub policy: ClientPolicyConfigSchema,
}

/// Query log query params
#[derive(Debug, Deserialize, ToSchema, IntoParams)]
#[schema(as = QueryLogParams)]
pub struct QueryLogParams {
    pub limit: Option<usize>,
    pub offset: Option<usize>,
    pub client_ip: Option<String>,
    pub domain: Option<String>,
    pub rcode: Option<u16>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}

/// Prefetch cache request
#[derive(Debug, Deserialize, ToSchema)]
#[schema(as = PrefetchCacheRequest)]
pub struct PrefetchCacheRequest {
    pub domains: Vec<String>,
    pub record_type: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_response() {
        let resp = ApiResponse::ok("test");
        assert!(resp.success);
        assert_eq!(resp.data, Some("test"));

        let resp = ApiResponse::<String>::err("error".to_string());
        assert!(!resp.success);
        assert_eq!(resp.error, Some("error".to_string()));
    }
}
