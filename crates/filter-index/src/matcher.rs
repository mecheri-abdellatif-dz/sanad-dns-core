//! Compiled automata for wildcard and regular-expression rules.

use anyhow::{Context, Result};
use filter_parser::{FilterRule, RuleType};
use regex::{RegexSet, RegexSetBuilder};
use serde::{Deserialize, Serialize};

const FORMAT_VERSION: u32 = 1;

#[derive(Clone)]
pub struct MatcherIndex {
    set: Option<RegexSet>,
    rule_indices: std::sync::Arc<Vec<u32>>,
}

impl MatcherIndex {
    pub fn new(rules: &[FilterRule]) -> Result<Self> {
        let mut patterns = Vec::new();
        let mut rule_indices = Vec::new();
        for (index, rule) in rules.iter().enumerate() {
            let pattern = match rule.rule_type {
                RuleType::Regex => rule.pattern.clone(),
                RuleType::Wildcard => wildcard_regex(&rule.pattern),
                _ => continue,
            };
            let pattern = if rule.options.match_case {
                pattern
            } else {
                format!("(?i){pattern}")
            };
            patterns.push(pattern);
            rule_indices.push(u32::try_from(index).context("too many matcher rules")?);
        }

        let set = if patterns.is_empty() {
            None
        } else {
            Some(
                RegexSetBuilder::new(patterns)
                    .build()
                    .context("failed to compile wildcard/regex automata")?,
            )
        };
        Ok(Self {
            set,
            rule_indices: std::sync::Arc::new(rule_indices),
        })
    }

    pub fn empty() -> Result<Self> {
        Self::new(&[])
    }

    pub fn matching(&self, canonical_domain: &str) -> Vec<usize> {
        self.set.as_ref().map_or_else(Vec::new, |set| {
            set.matches(canonical_domain)
                .iter()
                .map(|index| self.rule_indices[index] as usize)
                .collect()
        })
    }

    pub fn len(&self) -> usize {
        self.rule_indices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rule_indices.is_empty()
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let data = MatcherData {
            version: FORMAT_VERSION,
            patterns: self
                .set
                .as_ref()
                .map(|set| set.patterns().to_vec())
                .unwrap_or_default(),
            rule_indices: self.rule_indices.as_ref().clone(),
        };
        bincode::serialize(&data).context("failed to serialize matcher index")
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let data: MatcherData = bincode::deserialize(bytes).context("failed to decode matcher")?;
        if data.version != FORMAT_VERSION {
            anyhow::bail!("unsupported matcher version {}", data.version);
        }
        let set = if data.patterns.is_empty() {
            None
        } else {
            Some(RegexSet::new(data.patterns)?)
        };
        Ok(Self {
            set,
            rule_indices: std::sync::Arc::new(data.rule_indices),
        })
    }
}

fn wildcard_regex(pattern: &str) -> String {
    let mut output = String::with_capacity(pattern.len() * 2 + 2);
    output.push('^');
    for ch in pattern.chars() {
        match ch {
            '*' => output.push_str(".*"),
            '?' => output.push('.'),
            '^' => output.push('$'),
            _ => output.push_str(&regex::escape(&ch.to_string())),
        }
    }
    if !pattern.ends_with('^') {
        output.push('$');
    }
    output
}

#[derive(Serialize, Deserialize)]
struct MatcherData {
    version: u32,
    patterns: Vec<String>,
    rule_indices: Vec<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use filter_parser::{AdGuardParser, FilterParser};

    #[test]
    fn evaluates_wildcards_and_regex_together() {
        let parser = AdGuardParser;
        let rules = vec![
            parser.parse("||*.example.com^").unwrap(),
            parser.parse("/^ads[0-9]+\\.test$/").unwrap(),
            parser.parse("||example.com^").unwrap(),
        ];
        let matcher = MatcherIndex::new(&rules).unwrap();
        assert_eq!(matcher.matching("WWW.EXAMPLE.COM"), [0]);
        assert!(matcher.matching("example.com").is_empty());
        assert_eq!(matcher.matching("ads42.test"), [1]);
        assert!(matcher.matching("other.test").is_empty());
    }

    #[test]
    fn serialization_round_trip() {
        let parser = AdGuardParser;
        let rules = vec![parser.parse("||*.example.com^").unwrap()];
        let bytes = MatcherIndex::new(&rules).unwrap().to_bytes().unwrap();
        assert_eq!(
            MatcherIndex::from_bytes(&bytes)
                .unwrap()
                .matching("a.example.com"),
            [0]
        );
    }
}
