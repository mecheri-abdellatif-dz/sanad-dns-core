//! DNS and AdGuard filter-rule types.

use serde::{Deserialize, Serialize};

use crate::RuleOptions;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleType {
    /// `||example.com^`: matches the domain and its subdomains.
    Domain,
    /// A URL rule retained for AdGuard compatibility; not evaluated by DNS lookup.
    Url,
    /// A hosts-file rule: exact-name matching only.
    Hosts,
    /// A browser cosmetic rule retained for round-trip compatibility.
    Cosmetic,
    Regex,
    Wildcard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterAction {
    Block,
    Allow,
    Redirect,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilterRule {
    pub rule_type: RuleType,
    /// Canonical, lower-case pattern without AdGuard's `||` and final `^` markers.
    pub pattern: String,
    pub action: FilterAction,
    pub is_exception: bool,
    #[serde(default)]
    pub options: RuleOptions,
}

impl FilterRule {
    pub fn allows(&self) -> bool {
        self.is_exception || self.action == FilterAction::Allow
    }
}
