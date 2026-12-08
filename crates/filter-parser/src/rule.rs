//! Filter Rule Types

pub enum RuleType {
    Domain,
    Url,
    Hosts,
    Cosmetic,
    Exception,
    Regex,
    Wildcard,
}

pub struct FilterRule {
    // TODO: Add fields
}

impl FilterRule {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for FilterRule {
    fn default() -> Self {
        Self::new()
    }
}
