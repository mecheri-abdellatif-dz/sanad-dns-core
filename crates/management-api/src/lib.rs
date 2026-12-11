//! SANAD-DNS Management API
//!
//! Provides REST API for:
//! - Configuration management
//! - Statistics and monitoring
//! - Filter list management
//! - Query log access
//! - Client policy management
//! - Diagnostics & Intelligence (BDEI)

pub mod api;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod routes;
pub mod server;

use anyhow::Result;
use axum::{routing::get, Router};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

pub use crate::models::ApiState;
use crate::server::ApiServer;

/// Create the management API router with OpenAPI documentation
pub fn create_router(state: ApiState) -> Router {
    let api_router = routes::create_routes(state.clone());

    // OpenAPI documentation
    let openapi_router = Router::new()
        .merge(utoipa_swagger_ui::SwaggerUi::new("/swagger-ui")
            .url("/api-docs/openapi.json", ApiDoc::openapi()));

    Router::new()
        .nest("/api/v1", api_router)
        .merge(openapi_router)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
}

/// OpenAPI documentation
#[derive(utoipa::OpenApi)]
#[openapi(
    info(
        title = "SANAD-DNS Management API",
        version = "1.0.0",
        description = "Sovereign High-Performance DNS Platform Management API",
        contact(
            name = "SANAD-DNS Team",
            email = "support@sanad-dns.io"
        ),
        license(
            name = "Apache-2.0",
            url = "https://www.apache.org/licenses/LICENSE-2.0.html"
        )
    ),
    servers(
        (url = "http://localhost:8080", description = "Development server"),
        (url = "https://api.sanad-dns.io", description = "Production server")
    ),
    paths(
        // Health
        crate::handlers::health,
        // Stats
        crate::handlers::get_stats,
        crate::handlers::get_cache_stats,
        crate::handlers::get_filter_stats,
        crate::handlers::get_resolver_stats,
        // Configuration
        crate::handlers::get_config,
        crate::handlers::update_config,
        crate::handlers::reload_config,
        crate::handlers::get_dns_config,
        crate::handlers::update_dns_config,
        crate::handlers::get_filtering_config,
        crate::handlers::update_filtering_config,
        // Filter Lists
        crate::handlers::list_filter_lists,
        crate::handlers::add_filter_list,
        crate::handlers::get_filter_list,
        crate::handlers::update_filter_list,
        crate::handlers::delete_filter_list,
        crate::handlers::update_filter_list_content,
        crate::handlers::enable_filter_list,
        crate::handlers::disable_filter_list,
        // Custom Rules
        crate::handlers::list_custom_rules,
        crate::handlers::add_custom_rule,
        crate::handlers::update_custom_rule,
        crate::handlers::delete_custom_rule,
        // Rewrites
        crate::handlers::list_rewrites,
        crate::handlers::add_rewrite,
        crate::handlers::update_rewrite,
        crate::handlers::delete_rewrite,
        // Client Policies
        crate::handlers::list_clients,
        crate::handlers::add_client,
        crate::handlers::get_client,
        crate::handlers::update_client,
        crate::handlers::delete_client,
        // Blocked Services
        crate::handlers::list_blocked_services,
        crate::handlers::add_blocked_service,
        crate::handlers::update_blocked_service,
        crate::handlers::delete_blocked_service,
        // Safe Search
        crate::handlers::get_safe_search,
        crate::handlers::update_safe_search,
        // Parental Control
        crate::handlers::get_parental_control,
        crate::handlers::update_parental_control,
        // Query Log
        crate::handlers::query_log,
        crate::handlers::query_log_stats,
        crate::handlers::export_query_log,
        // Cache Management
        crate::handlers::get_cache_stats,
        crate::handlers::clear_cache,
        crate::handlers::prefetch_cache,
        // TLS
        crate::handlers::list_certificates,
        crate::handlers::add_certificate,
        // System
        crate::handlers::restart_server,
        crate::handlers::shutdown_server,
        // Diagnostics
        crate::handlers::get_diagnostics_status,
        crate::handlers::get_diagnostics_findings,
        crate::handlers::post_diagnostics_run,
        crate::handlers::get_diagnostics_hotspots,
        crate::handlers::get_diagnostics_investigation,
    ),
    components(
        schemas(
            // Common
            crate::api::ApiResponseSchema<()>,
            crate::api::EmptyResponse,
            crate::api::ProblemDetails,
            // Health
            crate::api::HealthResponseSchema,
            crate::api::BuildInfo,
            // Stats
            crate::api::StatsResponseSchema,
            crate::api::EngineStatsSchema,
            crate::api::CacheStatsSnapshotSchema,
            crate::api::CacheSizeInfoSchema,
            crate::api::FilterStatsSchema,
            crate::api::ResolverStatsSchema,
            // Config - DNS
            crate::api::DnsConfigRequestSchema,
            crate::api::UpstreamConfigSchema,
            crate::api::UpstreamProtocolSchema,
            crate::api::UpstreamSelectionSchema,
            crate::api::DnssecValidationModeSchema,
            crate::api::TlsClientConfigSchema,
            crate::api::HttpUpstreamConfigSchema,
            // Config - Filtering
            crate::api::FilteringConfigRequestSchema,
            crate::api::ParentalControlFilterConfigSchema,
            crate::api::SafeSearchFilterConfigSchema,
            crate::api::FilterRuleConfigSchema,
            crate::api::FilterRuleTypeSchema,
            crate::api::FilterActionSchema,
            crate::api::FilterListConfigSchema,
            crate::api::FilterListFormatSchema,
            crate::api::RewriteRuleConfigSchema,
            crate::api::FilterListRequestSchema,
            crate::api::CustomRuleRequestSchema,
            // Config - Clients
            crate::api::ClientConfigRequestSchema,
            crate::api::ClientIdentifierSchema,
            crate::api::ClientIdentifierTypeSchema,
            crate::api::ClientPolicyConfigSchema,
            crate::api::ScheduleConfigSchema,
            crate::api::ClientPolicyRequestSchema,
            // Config - Blocked Services
            crate::api::BlockedServiceConfigSchema,
            // Config - Safe Search
            crate::api::SafeSearchConfigSchema,
            // Config - Parental Control
            crate::api::ParentalControlConfigSchema,
            // Config - Full
            crate::api::SanadConfigRequestSchema,
            crate::api::QueryLogConfigSchema,
            crate::api::StatisticsConfigSchema,
            crate::api::DhcpConfigSchema,
            crate::api::TlsConfigSchema,
            crate::api::HttpConfigSchema,
            crate::api::Http3ConfigSchema,
            crate::api::RateLimitConfigSchema,
            crate::api::ConfigUpdateRequestSchema,
            // Query Log
            crate::api::QueryLogParamsSchema,
            crate::api::QueryLogEntrySchema,
            crate::api::QueryLogStatsSchema,
            crate::api::TopDomainSchema,
            crate::api::TopClientSchema,
            // Cache
            crate::api::PrefetchCacheRequestSchema,
            // TLS
            crate::api::CertificateInfoSchema,
            // System
            crate::api::SystemRestartResponseSchema,
            // Diagnostics
            crate::api::SystemStatusSchema,
            crate::api::HealthStatusSchema,
            crate::api::ComponentHealthSchema,
            crate::api::FindingSchema,
            crate::api::SeveritySchema,
            crate::api::CategorySchema,
            crate::api::EvidenceSchema,
            crate::api::EvidenceTypeSchema,
            crate::api::RecommendationSchema,
            crate::api::ReproductionInfoSchema,
            crate::api::ReproductionStatusSchema,
            crate::api::SourceLocationSchema,
            crate::api::FindingsFilterSchema,
            crate::api::InvestigationPackageSchema,
            crate::api::TimelineEventSchema,
            crate::api::MetricPointSchema,
            crate::api::DiagnosticContextSchema,
            crate::api::DnsEngineSnapshotSchema,
            crate::api::CacheSnapshotSchema,
            crate::api::FilterSnapshotSchema,
            crate::api::UpstreamSnapshotSchema,
            crate::api::RuntimeSnapshotSchema,
        )
    ),
    tags(
        (name = "Health", description = "Health check endpoints"),
        (name = "Statistics", description = "System statistics and metrics"),
        (name = "Configuration", description = "DNS and filtering configuration"),
        (name = "Filter Lists", description = "Blocklist/allowlist management"),
        (name = "Custom Rules", description = "Custom filtering rules"),
        (name = "Rewrites", description = "DNS rewrite rules"),
        (name = "Client Policies", description = "Per-client policy management"),
        (name = "Blocked Services", description = "Service blocking configuration"),
        (name = "Safe Search", description = "Safe search enforcement"),
        (name = "Parental Control", description = "Parental control settings"),
        (name = "Query Log", description = "DNS query logging and analysis"),
        (name = "Cache", description = "Cache management operations"),
        (name = "TLS", description = "Certificate management"),
        (name = "System", description = "System control operations"),
        (name = "Diagnostics", description = "Bounded Diagnostic & Engineering Intelligence (BDEI)")
    )
)]
struct ApiDoc;

/// Start the management API server
pub async fn start_server(config: config_engine::HttpConfig, state: ApiState) -> Result<()> {
    let server = ApiServer::new(config, state);
    server.run().await
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_create_router() {
        // Just verify the function exists
    }
}
