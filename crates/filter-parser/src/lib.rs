//! AdGuard-compatible filter parsing with canonical DNS-name handling.

pub mod error;
pub mod parser;
pub mod rule;

pub use error::ParserError;
pub use parser::{normalize_domain, AdGuardParser, RuleOptions};
pub use rule::{FilterAction, FilterRule, RuleType};

pub trait FilterParser {
    fn parse(&self, line: &str) -> Result<FilterRule, ParserError>;

    /// Parses list input, returning `None` for blank lines and comments.
    fn parse_line(&self, line: &str) -> Result<Option<FilterRule>, ParserError> {
        let line = line.trim();
        if line.is_empty()
            || line.starts_with('!')
            || (line.starts_with('#') && !line.contains("##") && !line.contains("#@#"))
        {
            return Ok(None);
        }
        self.parse(line).map(Some)
    }
}

pub type DefaultFilterParser = AdGuardParser;
