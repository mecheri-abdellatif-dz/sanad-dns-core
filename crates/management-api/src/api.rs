//! API Contract Layer
//!
//! Defines typed request/response models, OpenAPI schemas,
//! and API versioning for the SANAD-DNS Management API.

use crate::models::{ApiResponse, HealthResponse, PaginatedResponse, StatsResponse};
use config_engine::{
    BlockedServiceConfig, ClientConfig, ClientIdentifier, ClientIdentifierType, ClientPolicyConfig,
    DnsConfig, DhcpConfig, FilteringConfig, FilterListConfig, FilterListFormat, FilterRuleConfig,
    FilterRuleType, Http3Config, HttpConfig, ParentalControlConfig, QueryLogConfig, RateLimitConfig,
    RewriteRuleConfig, SafeSearchConfig, SanadConfig, ScheduleConfig, StatisticsConfig, TlsConfig,
    UpstreamConfig, UpstreamProtocol, UpstreamSelection,
};
use diagnostic_engine::{
    Category, ComponentHealth, Cursor, CursorDirection, Evidence, EvidenceType, Finding,
    FindingId, FindingsFilter, HealthStatus, InvestigationPackage, Recommendation, ReproductionInfo,
    ReproductionStatus, Severity, SourceLocation, SystemStatus, ToolResult, TruncationInfo,
};
use dns_cache::{CacheSizeInfo, CacheStatsSnapshot};
use dns_engine::EngineStats;
use dns_resolver::ResolverStats;
use filter_index::FilterStats;
use query_logger::{QueryLogEntry, QueryLogParams, QueryLogStats};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

// ============================================================================
// API Version & Metadata
// ============================================================================

/// API version constant
pub const API_VERSION: &str = "v1";

/// API metadata for OpenAPI
pub const API_TITLE: &str = "SANAD-DNS Management API";
pub const API_DESCRIPTION: &str = r#"
# SANAD-DNS Management API

A sovereign, high-performance DNS platform with built-in filtering, parental controls, and real-time diagnostics.

## Features
- **DNS Engine**: High-performance recursive/authoritative DNS resolution
- **Filtering**: AdGuard-compatible blocklists, custom rules, rewrites
- **Parental Control**: Category-based blocking, schedules, safe search enforcement
- **Client Policies**: Per-client filtering, upstream selection, scheduling
- **Query Logging**: Full query history with filtering and CSV export
- **Diagnostics**: Bounded Diagnostic & Engineering Intelligence (BDEI)
- **Cache Management**: TTL-aware cache with serve-stale and prefetch

## Authentication
Currently uses API key authentication via `X-API-Key` header.
Future versions will support OAuth2/OIDC and mTLS.

## Rate Limiting
- 1000 requests/minute per IP (configurable)
- Burst allowance: 2000 requests
- Returns `429 Too Many Requests` with `Retry-After` header

## Versioning
API version in URL path: `/api/v1/`
Breaking changes will increment major version.

## Error Format
All errors follow RFC 7807 Problem Details:
```json
{
  "type": "https://sanad-dns.io/errors/validation-error",
  "title": "Validation Error",
  "status": 400,
  "detail": "Invalid filter list format",
  "instance": "/api/v1/filter-lists"
}
```
"#;

// ============================================================================
// Common Response Types
// ============================================================================

/// Standard success response wrapper
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = ApiResponse)]
pub struct ApiResponseSchema<T> {
    /// Indicates success
    pub success: bool,
    /// Response data (null on error)
    pub data: Option<T>,
    /// Error message (null on success)
    pub error: Option<String>,
}

/// Empty response for operations without return data
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = EmptyResponse)]
pub struct EmptyResponse {
    pub success: bool,
    #[schema(value_type = Option<String>)]
    pub data: Option<()>,
    #[schema(value_type = Option<String>)]
    pub error: Option<String>,
}

/// Problem Details error response (RFC 7807)
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = ProblemDetails)]
pub struct ProblemDetails {
    /// URI reference identifying the problem type
    pub r#type: String,
    /// Short, human-readable summary
    pub title: String,
    /// HTTP status code
    pub status: u16,
    /// Human-readable explanation
    pub detail: String,
    /// URI reference identifying the specific occurrence
    pub instance: String,
    /// Additional error context
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extensions: Option<HashMap<String, serde_json::Value>>,
}

// ============================================================================
// Health & System
// ============================================================================

/// Health check response
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = HealthResponse)]
pub struct HealthResponseSchema {
    /// Service health status
    pub status: String,
    /// API version
    pub version: String,
    /// Server uptime in seconds
    pub uptime_seconds: u64,
    /// Build information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build_info: Option<BuildInfo>,
}

/// Build information
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = BuildInfo)]
pub struct BuildInfo {
    /// Git commit hash
    pub commit: String,
    /// Build timestamp
    pub built_at: String,
    /// Rust version
    pub rust_version: String,
    /// Target architecture
    pub target: String,
}

// ============================================================================
// Statistics
// ============================================================================

/// Comprehensive statistics response
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = StatsResponse)]
pub struct StatsResponseSchema {
    /// DNS engine statistics
    pub engine: EngineStatsSchema,
    /// Cache statistics
    pub cache: CacheStatsSnapshotSchema,
    /// Filter statistics
    pub filter: FilterStatsSchema,
    /// Resolver statistics
    pub resolver: ResolverStatsSchema,
    /// Server uptime in seconds
    pub uptime_seconds: u64,
}

/// DNS Engine statistics
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = EngineStats)]
pub struct EngineStatsSchema {
    /// Total queries processed
    pub total_queries: u64,
    /// Queries blocked by filtering
    pub blocked: u64,
    /// Queries allowed
    pub allowed: u64,
    /// Cache hits
    pub cache_hits: u64,
    /// Cache misses
    pub cache_misses: u64,
    /// Upstream queries sent
    pub upstream_queries: u64,
    /// Upstream query failures
    pub upstream_failures: u64,
    /// DNSSEC validations performed
    pub dnssec_validations: u64,
    /// DNSSEC validation failures
    pub dnssec_failures: u64,
    /// Average latency in milliseconds
    pub avg_latency_ms: f64,
}

/// Cache statistics
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = CacheStatsSnapshot)]
pub struct CacheStatsSnapshotSchema {
    /// Cache hits
    pub hits: u64,
    /// Cache misses
    pub misses: u64,
    /// Insertions into cache
    pub insertions: u64,
    /// Evictions from cache
    pub evictions: u64,
    /// Negative cache hits (NXDOMAIN cached)
    pub negative_hits: u64,
    /// Stale entries served
    pub stale_served: u64,
    /// Total cache entries
    pub total_entries: usize,
    /// Hit rate (0.0 - 1.0)
    pub hit_rate: f64,
}

/// Cache size information
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = CacheSizeInfo)]
pub struct CacheSizeInfoSchema {
    /// Positive cache entries
    pub positive_entries: usize,
    /// Negative cache entries
    pub negative_entries: usize,
    /// Maximum positive entries
    pub max_positive_entries: usize,
    /// Number of cache shards
    pub num_shards: usize,
}

/// Filter statistics
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = FilterStats)]
pub struct FilterStatsSchema {
    /// Total filter rules
    pub total_rules: usize,
    /// Filter index version
    pub version: u64,
    /// Creation timestamp (Unix millis)
    pub created_at: u64,
    /// Exact domain rules
    pub exact_domains: usize,
    /// Suffix/partial rules
    pub suffix_rules: usize,
    /// Compiled regex matchers
    pub compiled_matchers: usize,
    /// FUSE keys
    pub fuse_keys: usize,
    /// FUSE bytes
    pub fuse_bytes: usize,
    /// FUSE false positive rate
    pub fuse_false_positive_rate: f64,
}

/// Resolver statistics
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = ResolverStats)]
pub struct ResolverStatsSchema {
    /// Total queries
    pub total_queries: u64,
    /// Cache hits
    pub cache_hits: u64,
    /// Cache misses
    pub cache_misses: u64,
    /// Upstream failures
    pub upstream_failures: u64,
    /// DNSSEC failures
    pub dnssec_failures: u64,
    /// Average latency in milliseconds
    pub avg_latency_ms: f64,
}

// ============================================================================
// Configuration - DNS
// ============================================================================

/// DNS configuration request/response
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = DnsConfigRequest)]
pub struct DnsConfigRequestSchema {
    /// Listen address (IP)
    #[schema(example = "0.0.0.0")]
    pub listen_address: String,
    /// Listen port
    #[schema(example = 53, minimum = 1, maximum = 65535)]
    pub port: u16,
    /// Upstream DNS servers
    pub upstream_servers: Vec<UpstreamConfigSchema>,
    /// Upstream selection strategy
    #[schema(default = "parallel")]
    pub upstream_selection: UpstreamSelectionSchema,
    /// Cache size in MB
    #[schema(default = 64, minimum = 1, maximum = 10240)]
    pub cache_size_mb: u64,
    /// Enable cache
    #[schema(default = true)]
    pub cache_enabled: bool,
    /// Enable DNSSEC
    #[schema(default = false)]
    pub enable_dnssec: bool,
    /// DNSSEC validation mode
    #[schema(default = "none")]
    pub dnssec_validation_mode: DnssecValidationModeSchema,
    /// Enable DoH
    #[schema(default = true)]
    pub enable_doh: bool,
    /// Enable DoT
    #[schema(default = true)]
    pub enable_dot: bool,
    /// Enable DoQ
    #[schema(default = true)]
    pub enable_doq: bool,
    /// Enable DNSCrypt
    #[schema(default = false)]
    pub enable_dnscrypt: bool,
    /// Rate limit configuration
    pub ratelimit: Option<RateLimitConfigSchema>,
    /// Enable rebinding protection
    #[schema(default = true)]
    pub rebinding_protection: bool,
    /// Allowed client IPs/CIDRs
    pub allowed_clients: Vec<String>,
    /// Disallowed client IPs/CIDRs
    pub disallowed_clients: Vec<String>,
}

/// Upstream DNS server configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = UpstreamConfig)]
pub struct UpstreamConfigSchema {
    /// Upstream address (IP:port or hostname:port)
    #[schema(example = "8.8.8.8:53")]
    pub address: String,
    /// Protocol
    #[schema(default = "udp")]
    pub protocol: UpstreamProtocolSchema,
    /// Weight for load balancing
    #[schema(default = 1, minimum = 1)]
    pub weight: u32,
    /// TLS configuration (for DoT/DoH/DoQ)
    pub tls_config: Option<TlsClientConfigSchema>,
    /// HTTP configuration (for DoH)
    pub http_config: Option<HttpUpstreamConfigSchema>,
    /// Bootstrap IPs
    pub bootstrap: Vec<String>,
}

/// Upstream protocol
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum UpstreamProtocolSchema {
    Udp,
    Tcp,
    Tls,
    Https,
    Quic,
    Dnscrypt,
}

/// Upstream selection strategy
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum UpstreamSelectionSchema {
    #[default]
    Parallel,
    Fastest,
    Random,
    Ordered,
}

/// DNSSEC validation mode
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum DnssecValidationModeSchema {
    #[default]
    None,
    Validate,
    ValidateStrict,
}

/// TLS client configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = TlsClientConfig)]
pub struct TlsClientConfigSchema {
    /// Verify hostname
    #[schema(default = true)]
    pub verify_hostname: bool,
    /// CA certificate file
    pub ca_file: Option<String>,
    /// Client certificate file
    pub cert_file: Option<String>,
    /// Client private key file
    pub key_file: Option<String>,
    /// Minimum TLS version
    #[schema(default = "1.3")]
    pub min_version: String,
}

/// HTTP upstream configuration (DoH)
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = HttpUpstreamConfig)]
pub struct HttpUpstreamConfigSchema {
    /// DoH URL
    #[schema(example = "https://dns.google/dns-query")]
    pub url: String,
    /// Custom headers
    pub headers: HashMap<String, String>,
    /// Timeout in seconds
    #[schema(default = 10, minimum = 1, maximum = 60)]
    pub timeout_secs: u64,
}

// ============================================================================
// Configuration - Filtering
// ============================================================================

/// Filtering configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = FilteringConfigRequest)]
pub struct FilteringConfigRequestSchema {
    /// Enable filtering engine
    #[schema(default = true)]
    pub enabled: bool,
    /// Enable protection
    #[schema(default = true)]
    pub protection: bool,
    /// Parental control filter config
    pub parental_control: ParentalControlFilterConfigSchema,
    /// Safe search filter config
    pub safe_search: SafeSearchFilterConfigSchema,
    /// Blocked response TTL
    #[schema(default = 10, minimum = 1, maximum = 3600)]
    pub blocked_response_ttl: u32,
    /// Custom rules
    pub custom_rules: Vec<FilterRuleConfigSchema>,
    /// Filter lists
    pub filter_lists: Vec<FilterListConfigSchema>,
    /// Allow lists
    pub allow_lists: Vec<FilterListConfigSchema>,
    /// Rewrite rules
    pub rewrite_rules: Vec<RewriteRuleConfigSchema>,
}

/// Parental control filter config
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = ParentalControlFilterConfig)]
pub struct ParentalControlFilterConfigSchema {
    /// Enable parental control filtering
    #[schema(default = false)]
    pub enabled: bool,
    /// Enable safe search
    #[schema(default = false)]
    pub safe_search: bool,
    /// Blocked categories
    pub blocked_categories: Vec<String>,
}

/// Safe search filter config
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = SafeSearchFilterConfig)]
pub struct SafeSearchFilterConfigSchema {
    /// Enable safe search
    #[schema(default = false)]
    pub enabled: bool,
    /// Enforce Google safe search
    #[schema(default = false)]
    pub enforce_google: bool,
    /// Enforce Bing safe search
    #[schema(default = false)]
    pub enforce_bing: bool,
    /// Enforce YouTube safe search
    #[schema(default = false)]
    pub enforce_youtube: bool,
    /// Enforce DuckDuckGo safe search
    #[schema(default = false)]
    pub enforce_duckduckgo: bool,
}

/// Filter rule configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = FilterRuleConfig)]
pub struct FilterRuleConfigSchema {
    /// Rule type
    pub rule_type: FilterRuleTypeSchema,
    /// Pattern (domain, regex, etc.)
    #[schema(example = "example.com")]
    pub pattern: String,
    /// Action
    pub action: FilterActionSchema,
    /// Optional comment
    pub comment: Option<String>,
}

/// Filter rule type
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FilterRuleTypeSchema {
    Domain,
    Url,
    Hosts,
    Cosmetic,
    Regex,
    Wildcard,
}

/// Filter action
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FilterActionSchema {
    Block,
    Allow,
    Redirect,
}

/// Filter list configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = FilterListConfig)]
pub struct FilterListConfigSchema {
    /// Unique list name
    #[schema(example = "oisd")]
    pub name: String,
    /// Download URL
    pub url: Option<String>,
    /// Local file path
    pub path: Option<String>,
    /// Enable list
    #[schema(default = true)]
    pub enabled: bool,
    /// Update interval in hours
    #[schema(default = 24, minimum = 1, maximum = 168)]
    pub update_interval_hours: u32,
    /// List format
    #[schema(default = "adguard")]
    pub format: FilterListFormatSchema,
}

/// Filter list format
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum FilterListFormatSchema {
    #[default]
    AdGuard,
    Hosts,
    Domain,
    Regex,
}

/// Rewrite rule configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = RewriteRuleConfig)]
pub struct RewriteRuleConfigSchema {
    /// Domain to rewrite
    #[schema(example = "example.com")]
    pub domain: String,
    /// Answer (IP or CNAME)
    #[schema(example = "192.168.1.100")]
    pub answer: String,
    /// Optional comment
    pub comment: Option<String>,
}

/// Filter list request (for create/update)
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = FilterListRequest)]
pub struct FilterListRequestSchema {
    /// Unique list name
    #[schema(example = "oisd")]
    pub name: String,
    /// Download URL
    pub url: Option<String>,
    /// Local file path
    pub path: Option<String>,
    /// List format
    pub format: Option<FilterListFormatSchema>,
    /// Enable list
    #[schema(default = true)]
    pub enabled: bool,
}

/// Custom rule request
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = CustomRuleRequest)]
pub struct CustomRuleRequestSchema {
    /// Rule type (domain, url, hosts, cosmetic, regex, wildcard)
    pub rule_type: String,
    /// Pattern
    #[schema(example = "example.com")]
    pub pattern: String,
    /// Action (block, allow, redirect)
    pub action: String,
    /// Optional comment
    pub comment: Option<String>,
}

// ============================================================================
// Configuration - Client Policies
// ============================================================================

/// Client configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = ClientConfigRequest)]
pub struct ClientConfigRequestSchema {
    /// Client name
    #[schema(example = "family-devices")]
    pub name: String,
    /// Client identifiers
    pub ids: Vec<ClientIdentifierSchema>,
    /// Tags for grouping
    pub tags: Vec<String>,
    /// Policy configuration
    pub policy: ClientPolicyConfigSchema,
    /// Optional schedule
    pub schedule: Option<ScheduleConfigSchema>,
}

/// Client identifier
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = ClientIdentifier)]
pub struct ClientIdentifierSchema {
    /// Identifier type
    pub identifier_type: ClientIdentifierTypeSchema,
    /// Identifier value (IP, MAC, etc.)
    #[schema(example = "192.168.1.0/24")]
    pub value: String,
}

/// Client identifier type
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ClientIdentifierTypeSchema {
    Ip,
    Ipv6,
    Mac,
    Dhcp,
    ClientId,
}

/// Client policy configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = ClientPolicyConfig)]
pub struct ClientPolicyConfigSchema {
    /// Use global settings
    #[schema(default = true)]
    pub use_global: bool,
    /// Enable filtering for this client
    #[schema(default = true)]
    pub filtering: bool,
    /// Enable parental control
    #[schema(default = false)]
    pub parental_control: bool,
    /// Enable safe search
    #[schema(default = false)]
    pub safe_search: bool,
    /// Blocked service names
    pub blocked_services: Vec<String>,
    /// Allowed domains (override)
    pub allowed_domains: Vec<String>,
    /// Blocked domains (override)
    pub blocked_domains: Vec<String>,
    /// Custom upstream servers
    pub upstream_servers: Vec<String>,
}

/// Schedule configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = ScheduleConfig)]
pub struct ScheduleConfigSchema {
    /// Schedule name
    #[schema(example = "bedtime")]
    pub name: String,
    /// Days (monday, tuesday, etc.)
    pub days: Vec<String>,
    /// Start time (HH:MM)
    #[schema(example = "22:00")]
    pub start_time: String,
    /// End time (HH:MM)
    #[schema(example = "07:00")]
    pub end_time: String,
    /// Timezone
    #[schema(default = "UTC", example = "UTC")]
    pub timezone: String,
}

/// Client policy request (for create/update)
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = ClientPolicyRequest)]
pub struct ClientPolicyRequestSchema {
    /// Client name
    #[schema(example = "family-devices")]
    pub name: String,
    /// Client identifiers
    pub ids: Vec<ClientIdentifierSchema>,
    /// Tags
    pub tags: Vec<String>,
    /// Policy
    pub policy: ClientPolicyConfigSchema,
}

// ============================================================================
// Configuration - Blocked Services
// ============================================================================

/// Blocked service configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = BlockedServiceConfig)]
pub struct BlockedServiceConfigSchema {
    /// Service name
    #[schema(example = "social-media")]
    pub name: String,
    /// Domains to block
    pub domains: Vec<String>,
    /// Enable service block
    #[schema(default = true)]
    pub enabled: bool,
}

// ============================================================================
// Configuration - Safe Search
// ============================================================================

/// Safe search configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = SafeSearchConfig)]
pub struct SafeSearchConfigSchema {
    /// Enable safe search
    #[schema(default = false)]
    pub enabled: bool,
    /// Enforce Google safe search
    #[schema(default = false)]
    pub enforce_google: bool,
    /// Enforce Bing safe search
    #[schema(default = false)]
    pub enforce_bing: bool,
    /// Enforce YouTube safe search
    #[schema(default = false)]
    pub enforce_youtube: bool,
    /// Enforce DuckDuckGo safe search
    #[schema(default = false)]
    pub enforce_duckduckgo: bool,
    /// Enforce Yandex safe search
    #[schema(default = false)]
    pub enforce_yandex: bool,
    /// Custom domain mappings
    pub custom_domains: HashMap<String, String>,
}

// ============================================================================
// Configuration - Parental Control
// ============================================================================

/// Parental control configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = ParentalControlConfig)]
pub struct ParentalControlConfigSchema {
    /// Enable parental control
    #[schema(default = false)]
    pub enabled: bool,
    /// Enable safe search
    #[schema(default = false)]
    pub safe_search: bool,
    /// Blocked categories
    pub blocked_categories: Vec<String>,
    /// Allowed categories
    pub allowed_categories: Vec<String>,
    /// Schedules
    pub schedules: Vec<ScheduleConfigSchema>,
}

// ============================================================================
// Query Log
// ============================================================================

/// Query log query parameters
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = QueryLogParams)]
pub struct QueryLogParamsSchema {
    /// Maximum entries to return
    #[schema(default = 100, minimum = 1, maximum = 1000)]
    pub limit: Option<usize>,
    /// Offset for pagination
    #[schema(default = 0, minimum = 0)]
    pub offset: Option<usize>,
    /// Filter by client IP
    pub client_ip: Option<String>,
    /// Filter by domain
    pub domain: Option<String>,
    /// Filter by response code
    pub rcode: Option<u16>,
    /// Start time (RFC3339)
    pub start_time: Option<String>,
    /// End time (RFC3339)
    pub end_time: Option<String>,
}

/// Query log entry
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = QueryLogEntry)]
pub struct QueryLogEntrySchema {
    /// Entry ID
    pub id: Uuid,
    /// Timestamp
    pub timestamp: String,
    /// Client IP
    pub client_ip: String,
    /// Protocol
    pub protocol: String,
    /// Domain queried
    pub domain: String,
    /// Query type
    pub qtype: u16,
    /// Response code
    pub rcode: u16,
    /// Response code name
    pub rcode_name: String,
    /// Was blocked
    pub blocked: bool,
    /// Was cached
    pub cached: bool,
    /// Latency in milliseconds
    pub latency_ms: f64,
    /// Upstream server used
    pub upstream: Option<String>,
    /// DNSSEC validated
    pub dnssec_validated: bool,
    /// Client tags
    pub client_tags: Vec<String>,
}

/// Query log statistics
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = QueryLogStats)]
pub struct QueryLogStatsSchema {
    /// Total queries logged
    pub total_queries: u64,
    /// Unique domains
    pub unique_domains: u64,
    /// Unique clients
    pub unique_clients: u64,
    /// Blocked queries
    pub blocked: u64,
    /// Cached queries
    pub cached: u64,
    /// Average latency ms
    pub avg_latency_ms: f64,
    /// Top domains
    pub top_domains: Vec<TopDomain>,
    /// Top clients
    pub top_clients: Vec<TopClient>,
    /// RCODE distribution
    pub rcode_distribution: HashMap<String, u64>,
}

/// Top domain entry
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = TopDomain)]
pub struct TopDomainSchema {
    /// Domain name
    pub domain: String,
    /// Query count
    pub count: u64,
    /// Blocked count
    pub blocked: u64,
}

/// Top client entry
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = TopClient)]
pub struct TopClientSchema {
    /// Client IP
    pub client_ip: String,
    /// Query count
    pub count: u64,
    /// Blocked count
    pub blocked: u64,
}

// ============================================================================
// Cache Management
// ============================================================================

/// Cache prefetch request
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = PrefetchCacheRequest)]
pub struct PrefetchCacheRequestSchema {
    /// Domains to prefetch
    pub domains: Vec<String>,
    /// Record type (default: A)
    #[schema(default = "A")]
    pub record_type: Option<String>,
}

// ============================================================================
// TLS Management
// ============================================================================

/// Certificate info
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = CertificateInfo)]
pub struct CertificateInfoSchema {
    /// Certificate name/identifier
    pub name: String,
    /// Certificate PEM
    pub certificate: String,
    /// Private key PEM
    pub private_key: String,
    /// Expiry date (RFC3339)
    pub expires_at: Option<String>,
    /// Domains covered
    pub domains: Vec<String>,
}

// ============================================================================
// System Operations
// ============================================================================

/// System restart response
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = SystemRestartResponse)]
pub struct SystemRestartResponseSchema {
    pub success: bool,
    pub message: String,
    pub scheduled_at: Option<String>,
}

// ============================================================================
// Diagnostics
// ============================================================================

/// Diagnostic system status
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = SystemStatus)]
pub struct SystemStatusSchema {
    /// Overall health
    pub overall: HealthStatusSchema,
    /// Component health
    pub components: Vec<ComponentHealthSchema>,
    /// Active findings count
    pub active_findings: usize,
    /// Critical findings count
    pub critical_findings: usize,
    /// Last diagnostic run
    pub last_run: Option<String>,
    /// Next scheduled run
    pub next_scheduled_run: Option<String>,
    /// Diagnostics enabled
    pub diagnostic_enabled: bool,
}

/// Health status
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatusSchema {
    Healthy,
    Degraded,
    Critical,
    Unknown,
}

/// Component health
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = ComponentHealth)]
pub struct ComponentHealthSchema {
    /// Component ID
    pub id: String,
    /// Component name
    pub name: String,
    /// Health status
    pub status: HealthStatusSchema,
    /// Metrics
    pub metrics: HashMap<String, serde_json::Value>,
    /// Last check
    pub last_check: String,
    /// Issues
    pub issues: Vec<String>,
}

/// Diagnostic finding
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = Finding)]
pub struct FindingSchema {
    /// Finding ID
    pub id: Uuid,
    /// Severity
    pub severity: SeveritySchema,
    /// Category
    pub category: CategorySchema,
    /// Component
    pub component: String,
    /// Title
    pub title: String,
    /// Description
    pub description: String,
    /// Confidence (0.0 - 1.0)
    pub confidence: f64,
    /// Timestamp
    pub timestamp: String,
    /// Evidence
    pub evidence: Vec<EvidenceSchema>,
    /// Recommendations
    pub recommendations: Vec<RecommendationSchema>,
    /// Reproduction info
    pub reproduction: Option<ReproductionInfoSchema>,
    /// Resolved
    pub resolved: bool,
    /// Resolved at
    pub resolved_at: Option<String>,
}

/// Finding severity
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SeveritySchema {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

/// Finding category
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CategorySchema {
    Performance,
    Memory,
    Cpu,
    Network,
    DnsPipeline,
    Cache,
    Security,
    Reliability,
    Configuration,
    Dependency,
    AsyncRuntime,
    LockContention,
    Storage,
}

/// Evidence
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = Evidence)]
pub struct EvidenceSchema {
    /// Evidence type
    pub evidence_type: EvidenceTypeSchema,
    /// Description
    pub description: String,
    /// Data
    pub data: serde_json::Value,
    /// Source location
    pub source: Option<SourceLocationSchema>,
}

/// Evidence type
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceTypeSchema {
    Metric,
    Log,
    Trace,
    Config,
    Code,
    External,
}

/// Recommendation
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = Recommendation)]
pub struct RecommendationSchema {
    /// Title
    pub title: String,
    /// Description
    pub description: String,
    /// Priority (1-10)
    pub priority: u8,
    /// Estimated effort
    pub effort: String,
    /// Automation available
    pub automated: bool,
}

/// Reproduction info
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = ReproductionInfo)]
pub struct ReproductionInfoSchema {
    /// Status
    pub status: ReproductionStatusSchema,
    /// Steps
    pub steps: Vec<String>,
    /// Environment
    pub environment: HashMap<String, String>,
}

/// Reproduction status
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReproductionStatusSchema {
    NotAttempted,
    InProgress,
    Reproduced,
    NotReproduced,
    Flaky,
}

/// Source location
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = SourceLocation)]
pub struct SourceLocationSchema {
    /// File
    pub file: String,
    /// Line
    pub line: u32,
    /// Function
    pub function: Option<String>,
}

/// Findings filter
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = FindingsFilter)]
pub struct FindingsFilterSchema {
    /// Filter by severity
    pub severity: Option<Vec<SeveritySchema>>,
    /// Filter by category
    pub category: Option<Vec<CategorySchema>>,
    /// Filter by component
    pub component: Option<String>,
    /// Minimum confidence
    pub confidence_min: Option<f64>,
    /// Since timestamp (RFC3339)
    pub since: Option<String>,
    /// Until timestamp (RFC3339)
    pub until: Option<String>,
    /// Filter by resolved status
    pub resolved: Option<bool>,
    /// Limit
    #[schema(minimum = 1, maximum = 1000)]
    pub limit: Option<usize>,
    /// Pagination cursor
    pub cursor: Option<String>,
}

/// Investigation package
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = InvestigationPackage)]
pub struct InvestigationPackageSchema {
    /// Finding
    pub finding: FindingSchema,
    /// Related findings
    pub related_findings: Vec<FindingSchema>,
    /// Timeline
    pub timeline: Vec<TimelineEventSchema>,
    /// Correlated metrics
    pub correlated_metrics: HashMap<String, Vec<MetricPointSchema>>,
    /// Context snapshot
    pub context: DiagnosticContextSchema,
}

/// Timeline event
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = TimelineEvent)]
pub struct TimelineEventSchema {
    /// Timestamp
    pub timestamp: String,
    /// Event type
    pub event_type: String,
    /// Description
    pub description: String,
    /// Data
    pub data: serde_json::Value,
}

/// Metric point
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = MetricPoint)]
pub struct MetricPointSchema {
    /// Timestamp
    pub timestamp: String,
    /// Value
    pub value: f64,
    /// Labels
    pub labels: HashMap<String, String>,
}

/// Diagnostic context
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = DiagnosticContext)]
pub struct DiagnosticContextSchema {
    /// Engine snapshot
    pub engine: DnsEngineSnapshotSchema,
    /// Runtime snapshot
    pub runtime: RuntimeSnapshotSchema,
}

/// DNS engine snapshot
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = DnsEngineSnapshot)]
pub struct DnsEngineSnapshotSchema {
    pub total_queries: u64,
    pub blocked: u64,
    pub allowed: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub upstream_queries: u64,
    pub upstream_failures: u64,
    pub dnssec_validations: u64,
    pub dnssec_failures: u64,
    pub avg_latency_ms: f64,
    pub cache: CacheSnapshotSchema,
    pub filter: FilterSnapshotSchema,
    pub upstream: Vec<UpstreamSnapshotSchema>,
}

/// Cache snapshot
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = CacheSnapshot)]
pub struct CacheSnapshotSchema {
    pub hits: u64,
    pub misses: u64,
    pub insertions: u64,
    pub evictions: u64,
    pub negative_hits: u64,
    pub stale_served: u64,
    pub total_entries: usize,
    pub hit_rate: f64,
    pub memory_usage_bytes: u64,
}

/// Filter snapshot
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = FilterSnapshot)]
pub struct FilterSnapshotSchema {
    pub total_rules: usize,
    pub exact_domains: usize,
    pub suffix_rules: usize,
    pub regex_rules: usize,
    pub memory_usage_bytes: u64,
}

/// Upstream snapshot
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = UpstreamSnapshot)]
pub struct UpstreamSnapshotSchema {
    pub address: String,
    pub protocol: String,
    pub queries: u64,
    pub failures: u64,
    pub avg_latency_ms: f64,
    pub last_used: Option<String>,
}

/// Runtime snapshot
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = RuntimeSnapshot)]
pub struct RuntimeSnapshotSchema {
    pub memory_usage_bytes: u64,
    pub cpu_usage_percent: f64,
    pub goroutines: u64,
    pub threads: u64,
    pub open_fds: u64,
    pub uptime_seconds: u64,
}

// ============================================================================
// Configuration - Complete
// ============================================================================

/// Full configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = SanadConfigRequest)]
pub struct SanadConfigRequestSchema {
    pub dns: DnsConfigRequestSchema,
    pub filtering: FilteringConfigRequestSchema,
    pub query_log: QueryLogConfigSchema,
    pub statistics: StatisticsConfigSchema,
    pub clients: Vec<ClientConfigRequestSchema>,
    pub blocked_services: Vec<BlockedServiceConfigSchema>,
    pub safe_search: SafeSearchConfigSchema,
    pub parental_control: ParentalControlConfigSchema,
    pub dhcp: DhcpConfigSchema,
    pub tls: TlsConfigSchema,
    pub http: HttpConfigSchema,
    pub http3: Http3ConfigSchema,
}

/// Query log configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = QueryLogConfig)]
pub struct QueryLogConfigSchema {
    #[schema(default = true)]
    pub enabled: bool,
    pub path: String,
    #[schema(default = 30)]
    pub retention_days: u32,
    #[schema(default = 100)]
    pub max_size_mb: u64,
    #[schema(default = false)]
    pub anonymize_clients: bool,
    #[schema(default = true)]
    pub log_blocked: bool,
    #[schema(default = true)]
    pub log_allowed: bool,
    #[schema(default = true)]
    pub log_cached: bool,
}

/// Statistics configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = StatisticsConfig)]
pub struct StatisticsConfigSchema {
    #[schema(default = true)]
    pub enabled: bool,
    pub path: String,
    #[schema(default = 365)]
    pub retention_days: u32,
    #[schema(default = 60)]
    pub interval_secs: u64,
}

/// DHCP configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = DhcpConfig)]
pub struct DhcpConfigSchema {
    #[schema(default = false)]
    pub enabled: bool,
    pub interface: String,
    pub start_ip: Option<String>,
    pub end_ip: Option<String>,
    #[schema(default = 86400)]
    pub lease_time_secs: u32,
    pub dns_servers: Vec<String>,
    pub gateway: Option<String>,
    pub domain: Option<String>,
}

/// TLS configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = TlsConfig)]
pub struct TlsConfigSchema {
    #[schema(default = false)]
    pub enabled: bool,
    pub certificate_path: Option<String>,
    pub private_key_path: Option<String>,
    #[schema(default = "1.3")]
    pub min_version: String,
    pub cipher_suites: Vec<String>,
    #[schema(default = false)]
    pub client_auth: bool,
    pub client_ca_path: Option<String>,
}

/// HTTP configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = HttpConfig)]
pub struct HttpConfigSchema {
    #[schema(default = true)]
    pub enabled: bool,
    #[schema(default = "0.0.0.0")]
    pub listen_address: String,
    #[schema(default = 8080)]
    pub port: u16,
    pub tls_config: Option<TlsConfigSchema>,
    #[schema(default = true)]
    pub cors_enabled: bool,
    pub cors_origins: Vec<String>,
}

/// HTTP/3 configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = Http3Config)]
pub struct Http3ConfigSchema {
    #[schema(default = false)]
    pub enabled: bool,
    #[schema(default = 443)]
    pub port: u16,
}

/// Rate limit configuration
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams, Default)]
#[schema(as = RateLimitConfig)]
pub struct RateLimitConfigSchema {
    #[schema(default = 1000)]
    pub queries_per_sec: u32,
    #[schema(default = 2000)]
    pub burst: u32,
    #[schema(default = true)]
    pub per_client: bool,
}

/// Configuration update request
#[derive(Debug, Serialize, Deserialize, ToSchema, IntoParams)]
#[schema(as = ConfigUpdateRequest)]
pub struct ConfigUpdateRequestSchema {
    pub config: SanadConfigRequestSchema,
}

// ============================================================================
// Conversion Helpers
// ============================================================================

impl From<config_engine::DnsConfig> for DnsConfigRequestSchema {
    fn from(c: config_engine::DnsConfig) -> Self {
        Self {
            listen_address: c.listen_address,
            port: c.port,
            upstream_servers: c.upstream_servers.into_iter().map(Into::into).collect(),
            upstream_selection: match c.upstream_selection {
                config_engine::UpstreamSelection::Parallel => UpstreamSelectionSchema::Parallel,
                config_engine::UpstreamSelection::Fastest => UpstreamSelectionSchema::Fastest,
                config_engine::UpstreamSelection::Random => UpstreamSelectionSchema::Random,
                config_engine::UpstreamSelection::Ordered => UpstreamSelectionSchema::Ordered,
            },
            cache_size_mb: c.cache_size_mb,
            cache_enabled: c.cache_enabled,
            enable_dnssec: c.enable_dnssec,
            dnssec_validation_mode: match c.dnssec_validation_mode {
                config_engine::DnssecValidationMode::None => DnssecValidationModeSchema::None,
                config_engine::DnssecValidationMode::Validate => DnssecValidationModeSchema::Validate,
                config_engine::DnssecValidationMode::ValidateStrict => DnssecValidationModeSchema::ValidateStrict,
            },
            enable_doh: c.enable_doh,
            enable_dot: c.enable_dot,
            enable_doq: c.enable_doq,
            enable_dnscrypt: c.enable_dnscrypt,
            ratelimit: c.ratelimit.map(Into::into),
            rebinding_protection: c.rebinding_protection,
            allowed_clients: c.allowed_clients,
            disallowed_clients: c.disallowed_clients,
        }
    }
}

impl From<config_engine::UpstreamConfig> for UpstreamConfigSchema {
    fn from(u: config_engine::UpstreamConfig) -> Self {
        Self {
            address: u.address,
            protocol: match u.protocol {
                config_engine::UpstreamProtocol::Udp => UpstreamProtocolSchema::Udp,
                config_engine::UpstreamProtocol::Tcp => UpstreamProtocolSchema::Tcp,
                config_engine::UpstreamProtocol::Tls => UpstreamProtocolSchema::Tls,
                config_engine::UpstreamProtocol::Https => UpstreamProtocolSchema::Https,
                config_engine::UpstreamProtocol::Quic => UpstreamProtocolSchema::Quic,
                config_engine::UpstreamProtocol::Dnscrypt => UpstreamProtocolSchema::Dnscrypt,
            },
            weight: u.weight,
            tls_config: u.tls_config.map(Into::into),
            http_config: u.http_config.map(Into::into),
            bootstrap: u.bootstrap.into_iter().map(|ip| ip.to_string()).collect(),
        }
    }
}

impl From<config_engine::TlsClientConfig> for TlsClientConfigSchema {
    fn from(t: config_engine::TlsClientConfig) -> Self {
        Self {
            verify_hostname: t.verify_hostname,
            ca_file: t.ca_file,
            cert_file: t.cert_file,
            key_file: t.key_file,
            min_version: t.min_version,
        }
    }
}

impl From<config_engine::HttpUpstreamConfig> for HttpUpstreamConfigSchema {
    fn from(h: config_engine::HttpUpstreamConfig) -> Self {
        Self {
            url: h.url,
            headers: h.headers,
            timeout_secs: h.timeout_secs,
        }
    }
}

impl From<config_engine::RateLimitConfig> for RateLimitConfigSchema {
    fn from(r: config_engine::RateLimitConfig) -> Self {
        Self {
            queries_per_sec: r.queries_per_sec,
            burst: r.burst,
            per_client: r.per_client,
        }
    }
}

impl From<config_engine::FilteringConfig> for FilteringConfigRequestSchema {
    fn from(f: config_engine::FilteringConfig) -> Self {
        Self {
            enabled: f.enabled,
            protection: f.protection,
            parental_control: f.parental_control.into(),
            safe_search: f.safe_search.into(),
            blocked_response_ttl: f.blocked_response_ttl,
            custom_rules: f.custom_rules.into_iter().map(Into::into).collect(),
            filter_lists: f.filter_lists.into_iter().map(Into::into).collect(),
            allow_lists: f.allow_lists.into_iter().map(Into::into).collect(),
            rewrite_rules: f.rewrite_rules.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<config_engine::ParentalControlFilterConfig> for ParentalControlFilterConfigSchema {
    fn from(p: config_engine::ParentalControlFilterConfig) -> Self {
        Self {
            enabled: p.enabled,
            safe_search: p.safe_search,
            blocked_categories: p.blocked_categories,
        }
    }
}

impl From<config_engine::SafeSearchFilterConfig> for SafeSearchFilterConfigSchema {
    fn from(s: config_engine::SafeSearchFilterConfig) -> Self {
        Self {
            enabled: s.enabled,
            enforce_google: s.enforce_google,
            enforce_bing: s.enforce_bing,
            enforce_youtube: s.enforce_youtube,
            enforce_duckduckgo: s.enforce_duckduckgo,
        }
    }
}

impl From<config_engine::FilterRuleConfig> for FilterRuleConfigSchema {
    fn from(f: config_engine::FilterRuleConfig) -> Self {
        Self {
            rule_type: match f.rule_type {
                config_engine::FilterRuleType::Domain => FilterRuleTypeSchema::Domain,
                config_engine::FilterRuleType::Url => FilterRuleTypeSchema::Url,
                config_engine::FilterRuleType::Hosts => FilterRuleTypeSchema::Hosts,
                config_engine::FilterRuleType::Cosmetic => FilterRuleTypeSchema::Cosmetic,
                config_engine::FilterRuleType::Regex => FilterRuleTypeSchema::Regex,
                config_engine::FilterRuleType::Wildcard => FilterRuleTypeSchema::Wildcard,
            },
            pattern: f.pattern,
            action: match f.action {
                config_engine::FilterAction::Block => FilterActionSchema::Block,
                config_engine::FilterAction::Allow => FilterActionSchema::Allow,
                config_engine::FilterAction::Redirect => FilterActionSchema::Redirect,
            },
            comment: f.comment,
        }
    }
}

impl From<config_engine::FilterListConfig> for FilterListConfigSchema {
    fn from(f: config_engine::FilterListConfig) -> Self {
        Self {
            name: f.name,
            url: f.url,
            path: f.path,
            enabled: f.enabled,
            update_interval_hours: f.update_interval_hours,
            format: match f.format {
                config_engine::FilterListFormat::AdGuard => FilterListFormatSchema::AdGuard,
                config_engine::FilterListFormat::Hosts => FilterListFormatSchema::Hosts,
                config_engine::FilterListFormat::Domain => FilterListFormatSchema::Domain,
                config_engine::FilterListFormat::Regex => FilterListFormatSchema::Regex,
            },
        }
    }
}

impl From<config_engine::RewriteRuleConfig> for RewriteRuleConfigSchema {
    fn from(r: config_engine::RewriteRuleConfig) -> Self {
        Self {
            domain: r.domain,
            answer: r.answer,
            comment: r.comment,
        }
    }
}

impl From<config_engine::ClientConfig> for ClientConfigRequestSchema {
    fn from(c: config_engine::ClientConfig) -> Self {
        Self {
            name: c.name,
            ids: c.ids.into_iter().map(Into::into).collect(),
            tags: c.tags,
            policy: c.policy.into(),
            schedule: c.schedule.map(Into::into),
        }
    }
}

impl From<config_engine::ClientIdentifier> for ClientIdentifierSchema {
    fn from(c: config_engine::ClientIdentifier) -> Self {
        Self {
            identifier_type: match c.identifier_type {
                config_engine::ClientIdentifierType::Ip => ClientIdentifierTypeSchema::Ip,
                config_engine::ClientIdentifierType::Ipv6 => ClientIdentifierTypeSchema::Ipv6,
                config_engine::ClientIdentifierType::Mac => ClientIdentifierTypeSchema::Mac,
                config_engine::ClientIdentifierType::Dhcp => ClientIdentifierTypeSchema::Dhcp,
                config_engine::ClientIdentifierType::ClientId => ClientIdentifierTypeSchema::ClientId,
            },
            value: c.value,
        }
    }
}

impl From<config_engine::ClientPolicyConfig> for ClientPolicyConfigSchema {
    fn from(p: config_engine::ClientPolicyConfig) -> Self {
        Self {
            use_global: p.use_global,
            filtering: p.filtering,
            parental_control: p.parental_control,
            safe_search: p.safe_search,
            blocked_services: p.blocked_services,
            allowed_domains: p.allowed_domains,
            blocked_domains: p.blocked_domains,
            upstream_servers: p.upstream_servers,
        }
    }
}

impl From<config_engine::ScheduleConfig> for ScheduleConfigSchema {
    fn from(s: config_engine::ScheduleConfig) -> Self {
        Self {
            name: s.name,
            days: s.days,
            start_time: s.start_time,
            end_time: s.end_time,
            timezone: s.timezone,
        }
    }
}

impl From<config_engine::BlockedServiceConfig> for BlockedServiceConfigSchema {
    fn from(b: config_engine::BlockedServiceConfig) -> Self {
        Self {
            name: b.name,
            domains: b.domains,
            enabled: b.enabled,
        }
    }
}

impl From<config_engine::SafeSearchConfig> for SafeSearchConfigSchema {
    fn from(s: config_engine::SafeSearchConfig) -> Self {
        Self {
            enabled: s.enabled,
            enforce_google: s.enforce_google,
            enforce_bing: s.enforce_bing,
            enforce_youtube: s.enforce_youtube,
            enforce_duckduckgo: s.enforce_duckduckgo,
            enforce_yandex: s.enforce_yandex,
            custom_domains: s.custom_domains,
        }
    }
}

impl From<config_engine::ParentalControlConfig> for ParentalControlConfigSchema {
    fn from(p: config_engine::ParentalControlConfig) -> Self {
        Self {
            enabled: p.enabled,
            safe_search: p.safe_search,
            blocked_categories: p.blocked_categories,
            allowed_categories: p.allowed_categories,
            schedules: p.schedules.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<config_engine::QueryLogConfig> for QueryLogConfigSchema {
    fn from(q: config_engine::QueryLogConfig) -> Self {
        Self {
            enabled: q.enabled,
            path: q.path,
            retention_days: q.retention_days,
            max_size_mb: q.max_size_mb,
            anonymize_clients: q.anonymize_clients,
            log_blocked: q.log_blocked,
            log_allowed: q.log_allowed,
            log_cached: q.log_cached,
        }
    }
}

impl From<config_engine::StatisticsConfig> for StatisticsConfigSchema {
    fn from(s: config_engine::StatisticsConfig) -> Self {
        Self {
            enabled: s.enabled,
            path: s.path,
            retention_days: s.retention_days,
            interval_secs: s.interval_secs,
        }
    }
}

impl From<config_engine::DhcpConfig> for DhcpConfigSchema {
    fn from(d: config_engine::DhcpConfig) -> Self {
        Self {
            enabled: d.enabled,
            interface: d.interface,
            start_ip: d.start_ip.map(|ip| ip.to_string()),
            end_ip: d.end_ip.map(|ip| ip.to_string()),
            lease_time_secs: d.lease_time_secs,
            dns_servers: d.dns_servers.into_iter().map(|ip| ip.to_string()).collect(),
            gateway: d.gateway.map(|ip| ip.to_string()),
            domain: d.domain,
        }
    }
}

impl From<config_engine::TlsConfig> for TlsConfigSchema {
    fn from(t: config_engine::TlsConfig) -> Self {
        Self {
            enabled: t.enabled,
            certificate_path: t.certificate_path,
            private_key_path: t.private_key_path,
            min_version: t.min_version,
            cipher_suites: t.cipher_suites,
            client_auth: t.client_auth,
            client_ca_path: t.client_ca_path,
        }
    }
}

impl From<config_engine::HttpConfig> for HttpConfigSchema {
    fn from(h: config_engine::HttpConfig) -> Self {
        Self {
            enabled: h.enabled,
            listen_address: h.listen_address,
            port: h.port,
            tls_config: h.tls_config.map(Into::into),
            cors_enabled: h.cors_enabled,
            cors_origins: h.cors_origins,
        }
    }
}

impl From<config_engine::Http3Config> for Http3ConfigSchema {
    fn from(h: config_engine::Http3Config) -> Self {
        Self {
            enabled: h.enabled,
            port: h.port,
        }
    }
}

impl From<config_engine::SanadConfig> for SanadConfigRequestSchema {
    fn from(c: config_engine::SanadConfig) -> Self {
        Self {
            dns: c.dns.into(),
            filtering: c.filtering.into(),
            query_log: c.query_log.into(),
            statistics: c.statistics.into(),
            clients: c.clients.into_iter().map(Into::into).collect(),
            blocked_services: c.blocked_services.into_iter().map(Into::into).collect(),
            safe_search: c.safe_search.into(),
            parental_control: c.parental_control.into(),
            dhcp: c.dhcp.into(),
            tls: c.tls.into(),
            http: c.http.into(),
            http3: c.http3.into(),
        }
    }
}

// Diagnostic engine conversions
impl From<diagnostic_engine::HealthStatus> for HealthStatusSchema {
    fn from(h: diagnostic_engine::HealthStatus) -> Self {
        match h {
            diagnostic_engine::HealthStatus::Healthy => HealthStatusSchema::Healthy,
            diagnostic_engine::HealthStatus::Degraded => HealthStatusSchema::Degraded,
            diagnostic_engine::HealthStatus::Critical => HealthStatusSchema::Critical,
            diagnostic_engine::HealthStatus::Unknown => HealthStatusSchema::Unknown,
        }
    }
}

impl From<diagnostic_engine::ComponentHealth> for ComponentHealthSchema {
    fn from(c: diagnostic_engine::ComponentHealth) -> Self {
        Self {
            id: c.id.0,
            name: c.name,
            status: c.status.into(),
            metrics: c.metrics,
            last_check: c.last_check.to_rfc3339(),
            issues: c.issues,
        }
    }
}

impl From<diagnostic_engine::Severity> for SeveritySchema {
    fn from(s: diagnostic_engine::Severity) -> Self {
        match s {
            diagnostic_engine::Severity::Info => SeveritySchema::Info,
            diagnostic_engine::Severity::Low => SeveritySchema::Low,
            diagnostic_engine::Severity::Medium => SeveritySchema::Medium,
            diagnostic_engine::Severity::High => SeveritySchema::High,
            diagnostic_engine::Severity::Critical => SeveritySchema::Critical,
        }
    }
}

impl From<diagnostic_engine::Category> for CategorySchema {
    fn from(c: diagnostic_engine::Category) -> Self {
        match c {
            diagnostic_engine::Category::Performance => CategorySchema::Performance,
            diagnostic_engine::Category::Memory => CategorySchema::Memory,
            diagnostic_engine::Category::Cpu => CategorySchema::Cpu,
            diagnostic_engine::Category::Network => CategorySchema::Network,
            diagnostic_engine::Category::DnsPipeline => CategorySchema::DnsPipeline,
            diagnostic_engine::Category::Cache => CategorySchema::Cache,
            diagnostic_engine::Category::Security => CategorySchema::Security,
            diagnostic_engine::Category::Reliability => CategorySchema::Reliability,
            diagnostic_engine::Category::Configuration => CategorySchema::Configuration,
            diagnostic_engine::Category::Dependency => CategorySchema::Dependency,
            diagnostic_engine::Category::AsyncRuntime => CategorySchema::AsyncRuntime,
            diagnostic_engine::Category::LockContention => CategorySchema::LockContention,
            diagnostic_engine::Category::Storage => CategorySchema::Storage,
        }
    }
}

impl From<diagnostic_engine::Evidence> for EvidenceSchema {
    fn from(e: diagnostic_engine::Evidence) -> Self {
        Self {
            evidence_type: match e.evidence_type {
                diagnostic_engine::EvidenceType::Metric => EvidenceTypeSchema::Metric,
                diagnostic_engine::EvidenceType::Log => EvidenceTypeSchema::Log,
                diagnostic_engine::EvidenceType::Trace => EvidenceTypeSchema::Trace,
                diagnostic_engine::EvidenceType::Config => EvidenceTypeSchema::Config,
                diagnostic_engine::EvidenceType::Code => EvidenceTypeSchema::Code,
                diagnostic_engine::EvidenceType::External => EvidenceTypeSchema::External,
            },
            description: e.description,
            data: e.data,
            source: e.source.map(Into::into),
        }
    }
}

impl From<diagnostic_engine::SourceLocation> for SourceLocationSchema {
    fn from(s: diagnostic_engine::SourceLocation) -> Self {
        Self {
            file: s.file,
            line: s.line,
            function: s.function,
        }
    }
}

impl From<diagnostic_engine::Recommendation> for RecommendationSchema {
    fn from(r: diagnostic_engine::Recommendation) -> Self {
        Self {
            title: r.title,
            description: r.description,
            priority: r.priority,
            effort: r.effort,
            automated: r.automated,
        }
    }
}

impl From<diagnostic_engine::ReproductionInfo> for ReproductionInfoSchema {
    fn from(r: diagnostic_engine::ReproductionInfo) -> Self {
        Self {
            status: match r.status {
                diagnostic_engine::ReproductionStatus::NotAttempted => ReproductionStatusSchema::NotAttempted,
                diagnostic_engine::ReproductionStatus::InProgress => ReproductionStatusSchema::InProgress,
                diagnostic_engine::ReproductionStatus::Reproduced => ReproductionStatusSchema::Reproduced,
                diagnostic_engine::ReproductionStatus::NotReproduced => ReproductionStatusSchema::NotReproduced,
                diagnostic_engine::ReproductionStatus::Flaky => ReproductionStatusSchema::Flaky,
            },
            steps: r.steps,
            environment: r.environment,
        }
    }
}

impl From<diagnostic_engine::Finding> for FindingSchema {
    fn from(f: diagnostic_engine::Finding) -> Self {
        Self {
            id: f.id.0,
            severity: f.severity.into(),
            category: f.category.into(),
            component: f.component,
            title: f.title,
            description: f.description,
            confidence: f.confidence,
            timestamp: f.timestamp.to_rfc3339(),
            evidence: f.evidence.into_iter().map(Into::into).collect(),
            recommendations: f.recommendations.into_iter().map(Into::into).collect(),
            reproduction: f.reproduction.map(Into::into),
            resolved: f.resolved,
            resolved_at: f.resolved_at.map(|dt| dt.to_rfc3339()),
        }
    }
}

impl From<diagnostic_engine::TimelineEvent> for TimelineEventSchema {
    fn from(t: diagnostic_engine::TimelineEvent) -> Self {
        Self {
            timestamp: t.timestamp.to_rfc3339(),
            event_type: t.event_type,
            description: t.description,
            data: t.data,
        }
    }
}

impl From<diagnostic_engine::MetricPoint> for MetricPointSchema {
    fn from(m: diagnostic_engine::MetricPoint) -> Self {
        Self {
            timestamp: m.timestamp.to_rfc3339(),
            value: m.value,
            labels: m.labels,
        }
    }
}

impl From<diagnostic_engine::snapshot::CacheSnapshot> for CacheSnapshotSchema {
    fn from(c: diagnostic_engine::snapshot::CacheSnapshot) -> Self {
        Self {
            hits: c.hits,
            misses: c.misses,
            insertions: c.insertions,
            evictions: c.evictions,
            negative_hits: c.negative_hits,
            stale_served: c.stale_served,
            total_entries: c.total_entries,
            hit_rate: c.hit_rate,
            memory_usage_bytes: c.memory_usage_bytes,
        }
    }
}

impl From<diagnostic_engine::snapshot::FilterSnapshot> for FilterSnapshotSchema {
    fn from(f: diagnostic_engine::snapshot::FilterSnapshot) -> Self {
        Self {
            total_rules: f.total_rules,
            exact_domains: f.exact_domains,
            suffix_rules: f.suffix_rules,
            regex_rules: f.regex_rules,
            memory_usage_bytes: f.memory_usage_bytes,
        }
    }
}

impl From<diagnostic_engine::snapshot::UpstreamSnapshot> for UpstreamSnapshotSchema {
    fn from(u: diagnostic_engine::snapshot::UpstreamSnapshot) -> Self {
        Self {
            address: u.address,
            protocol: u.protocol,
            queries: u.queries,
            failures: u.failures,
            avg_latency_ms: u.avg_latency_ms,
            last_used: u.last_used.map(|dt| dt.to_rfc3339()),
        }
    }
}

impl From<diagnostic_engine::snapshot::DnsEngineSnapshot> for DnsEngineSnapshotSchema {
    fn from(d: diagnostic_engine::snapshot::DnsEngineSnapshot) -> Self {
        Self {
            total_queries: d.total_queries,
            blocked: d.blocked,
            allowed: d.allowed,
            cache_hits: d.cache_hits,
            cache_misses: d.cache_misses,
            upstream_queries: d.upstream_queries,
            upstream_failures: d.upstream_failures,
            dnssec_validations: d.dnssec_validations,
            dnssec_failures: d.dnssec_failures,
            avg_latency_ms: d.avg_latency_ms,
            cache: d.cache.into(),
            filter: d.filter.into(),
            upstream: d.upstream.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<diagnostic_engine::snapshot::RuntimeSnapshot> for RuntimeSnapshotSchema {
    fn from(r: diagnostic_engine::snapshot::RuntimeSnapshot) -> Self {
        Self {
            memory_usage_bytes: r.memory_usage_bytes,
            cpu_usage_percent: r.cpu_usage_percent,
            goroutines: r.goroutines,
            threads: r.threads,
            open_fds: r.open_fds,
            uptime_seconds: r.uptime_seconds,
        }
    }
}

impl From<diagnostic_engine::InvestigationPackage> for InvestigationPackageSchema {
    fn from(i: diagnostic_engine::InvestigationPackage) -> Self {
        Self {
            finding: i.finding.into(),
            related_findings: i.related_findings.into_iter().map(Into::into).collect(),
            timeline: i.timeline.into_iter().map(Into::into).collect(),
            correlated_metrics: i.correlated_metrics.into_iter()
                .map(|(k, v)| (k, v.into_iter().map(Into::into).collect()))
                .collect(),
            context: i.context.into(),
        }
    }
}

impl From<diagnostic_engine::SystemStatus> for SystemStatusSchema {
    fn from(s: diagnostic_engine::SystemStatus) -> Self {
        Self {
            overall: s.overall.into(),
            components: s.components.into_iter().map(Into::into).collect(),
            active_findings: s.active_findings,
            critical_findings: s.critical_findings,
            last_run: s.last_run.map(|dt| dt.to_rfc3339()),
            next_scheduled_run: s.next_scheduled_run.map(|dt| dt.to_rfc3339()),
            diagnostic_enabled: s.diagnostic_enabled,
        }
    }
}