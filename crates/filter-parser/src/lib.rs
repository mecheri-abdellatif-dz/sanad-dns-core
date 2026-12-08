//! SANAD-DNS Filter Rule Parser
//!
//! Parses AdGuard-compatible filter rules including:
//! - Domain rules (||example.com^)
//! - URL rules (|http://example.com|)
//! - Hosts file format
//! - Cosmetic rules (##.ad-banner)
//! - Exception rules (@@||example.com^)

pub mod parser;
pub mod rule;
pub mod error;

pub use parser::FilterParser;
pub use rule::{FilterRule, RuleType};
pub use error::ParserError;
