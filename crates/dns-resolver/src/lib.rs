//! SANAD-DNS Upstream Resolver and Router
//!
//! Manages upstream DNS servers, health checks, and intelligent routing.

pub mod resolver;
pub mod upstream;
pub mod health;
pub mod router;

pub use resolver::DnsResolver;
pub use upstream::Upstream;
pub use health::HealthChecker;
pub use router::UpstreamRouter;
