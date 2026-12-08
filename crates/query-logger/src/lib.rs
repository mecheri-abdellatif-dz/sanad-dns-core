//! SANAD-DNS Query Logger
//!
//! Bounded, privacy-aware query logging with configurable retention.
//! No mandatory telemetry or external analytics.

pub mod logger;
pub mod entry;
pub mod retention;

pub use logger::QueryLogger;
pub use entry::QueryLogEntry;
pub use retention::RetentionPolicy;
