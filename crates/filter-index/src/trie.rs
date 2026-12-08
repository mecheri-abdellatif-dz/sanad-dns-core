//! Reversed-label radix-style trie for domain and ancestor matching.
//!
//! Lookup visits at most one node per DNS label and stores each rule only at
//! its terminal node, avoiding the O(rules × labels) duplication of a naive
//! suffix trie.

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::{Context, Result};
use filter_parser::{FilterRule, RuleType};
use serde::{Deserialize, Serialize};

const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Default, Serialize, Deserialize)]
struct TrieNode {
    children: HashMap<String, TrieNode>,
    terminal_rules: Vec<u32>,
}

impl TrieNode {
    fn insert<'a, I>(&mut self, mut labels: I, rule_index: u32)
    where
        I: Iterator<Item = &'a str>,
    {
        if let Some(label) = labels.next() {
            self.children
                .entry(label.to_string())
                .or_default()
                .insert(labels, rule_index);
        } else {
            self.terminal_rules.push(rule_index);
        }
    }

    fn find<'a, I>(&self, mut labels: I, output: &mut Vec<usize>)
    where
        I: Iterator<Item = &'a str>,
    {
        output.extend(self.terminal_rules.iter().map(|&index| index as usize));
        if let Some(label) = labels.next() {
            if let Some(child) = self.children.get(label) {
                child.find(labels, output);
            }
        }
    }
}

#[derive(Clone)]
pub struct TrieIndex {
    root: Arc<TrieNode>,
    rule_count: usize,
}

impl TrieIndex {
    pub fn new(rules: &[FilterRule]) -> Result<Self> {
        let mut root = TrieNode::default();
        let mut rule_count = 0;
        for (index, rule) in rules.iter().enumerate() {
            if rule.rule_type != RuleType::Domain {
                continue;
            }
            root.insert(
                rule.pattern.split('.').rev(),
                u32::try_from(index).context("filter has more than u32::MAX rules")?,
            );
            rule_count += 1;
        }
        Ok(Self {
            root: Arc::new(root),
            rule_count,
        })
    }

    pub fn empty() -> Result<Self> {
        Self::new(&[])
    }

    /// Matches the exact domain and every ancestor at a label boundary.
    pub fn find_matching_rules(&self, canonical_domain: &str) -> Vec<usize> {
        let mut matches = Vec::new();
        self.root
            .find(canonical_domain.split('.').rev(), &mut matches);
        matches.sort_unstable();
        matches.dedup();
        matches
    }

    pub fn exact_match(&self, canonical_domain: &str) -> Option<usize> {
        let mut node = self.root.as_ref();
        for label in canonical_domain.split('.').rev() {
            node = node.children.get(label)?;
        }
        node.terminal_rules.first().map(|&index| index as usize)
    }

    pub fn len(&self) -> usize {
        self.rule_count
    }

    pub fn is_empty(&self) -> bool {
        self.rule_count == 0
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        bincode::serialize(&(FORMAT_VERSION, self.root.as_ref(), self.rule_count))
            .context("failed to serialize trie index")
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let (version, root, rule_count): (u32, TrieNode, usize) =
            bincode::deserialize(bytes).context("failed to decode trie index")?;
        if version != FORMAT_VERSION {
            anyhow::bail!("unsupported trie index version {version}");
        }
        Ok(Self {
            root: Arc::new(root),
            rule_count,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use filter_parser::{AdGuardParser, FilterParser};

    #[test]
    fn matches_only_on_label_boundaries() {
        let parser = AdGuardParser;
        let rules = vec![
            parser.parse("||example.com^").unwrap(),
            parser.parse("||www.example.com^").unwrap(),
            parser.parse("0.0.0.0 hosts-only.test").unwrap(),
        ];
        let trie = TrieIndex::new(&rules).unwrap();
        assert_eq!(trie.find_matching_rules("example.com"), [0]);
        assert_eq!(trie.find_matching_rules("www.example.com"), [0, 1]);
        assert_eq!(trie.find_matching_rules("a.b.example.com"), [0]);
        assert!(trie.find_matching_rules("badexample.com").is_empty());
        assert!(trie.find_matching_rules("hosts-only.test").is_empty());
    }

    #[test]
    fn serialization_round_trip() {
        let parser = AdGuardParser;
        let rules = vec![parser.parse("||example.com^").unwrap()];
        let bytes = TrieIndex::new(&rules).unwrap().to_bytes().unwrap();
        let trie = TrieIndex::from_bytes(&bytes).unwrap();
        assert_eq!(trie.find_matching_rules("www.example.com"), [0]);
    }
}
