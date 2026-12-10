//! Immutable Binary Fuse16 prefilter using XXH3-64 keys.
//!
//! A negative answer is authoritative; a positive answer is always verified by
//! the FST/trie. Thus probabilistic false positives cannot change DNS policy.

use anyhow::{Context, Result};
use filter_parser::{FilterRule, RuleType};
use serde::{Deserialize, Serialize};
use xorf::{BinaryFuse16, Descriptor, Filter};
use xxhash_rust::xxh3::xxh3_64;

const FORMAT_VERSION: u32 = 1;

#[derive(Clone)]
pub struct FuseIndex {
    filter: Option<BinaryFuse16>,
    item_count: usize,
}

impl FuseIndex {
    pub fn new(rules: &[FilterRule]) -> Result<Self> {
        let mut hashes: Vec<u64> = rules
            .iter()
            .filter(|rule| matches!(rule.rule_type, RuleType::Domain | RuleType::Hosts))
            .map(|rule| xxh3_64(rule.pattern.as_bytes()))
            .collect();
        hashes.sort_unstable();
        hashes.dedup();
        let item_count = hashes.len();
        let filter =
            if hashes.is_empty() {
                None
            } else {
                Some(BinaryFuse16::try_from(&hashes).map_err(|error| {
                    anyhow::anyhow!("Binary Fuse16 construction failed: {error}")
                })?)
            };
        Ok(Self { filter, item_count })
    }

    pub fn empty() -> Result<Self> {
        Self::new(&[])
    }

    #[inline]
    pub fn contains(&self, canonical_domain: &str) -> bool {
        self.filter
            .as_ref()
            .is_some_and(|filter| filter.contains(&xxh3_64(canonical_domain.as_bytes())))
    }

    /// Tests the full name and each ancestor. This is the only safe way to use
    /// an exact-key probabilistic filter as a suffix-index prefilter.
    pub fn contains_domain_or_ancestor(&self, canonical_domain: &str) -> bool {
        if self.contains(canonical_domain) {
            return true;
        }
        canonical_domain
            .match_indices('.')
            .any(|(index, _)| self.contains(&canonical_domain[index + 1..]))
    }

    pub fn len(&self) -> usize {
        self.item_count
    }

    pub fn is_empty(&self) -> bool {
        self.item_count == 0
    }

    pub fn false_positive_rate(&self) -> f64 {
        1.0 / 65_536.0
    }

    pub fn memory_usage(&self) -> usize {
        self.filter.as_ref().map_or(0, |filter| filter.len() * 2)
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let data = FuseData {
            version: FORMAT_VERSION,
            item_count: self.item_count,
            descriptor: self.filter.as_ref().map(|filter| filter.descriptor.clone()),
            fingerprints: self
                .filter
                .as_ref()
                .map(|filter| filter.fingerprints.to_vec())
                .unwrap_or_default(),
        };
        bincode::serialize(&data).context("failed to serialize Binary Fuse index")
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let data: FuseData = bincode::deserialize(bytes).context("failed to decode Fuse index")?;
        if data.version != FORMAT_VERSION {
            anyhow::bail!("unsupported Fuse index version {}", data.version);
        }
        let filter = match data.descriptor {
            Some(descriptor) => Some(BinaryFuse16 {
                descriptor,
                fingerprints: data.fingerprints.into_boxed_slice(),
            }),
            None => None,
        };
        Ok(Self {
            filter,
            item_count: data.item_count,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct FuseData {
    version: u32,
    item_count: usize,
    descriptor: Option<Descriptor>,
    fingerprints: Vec<u16>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use filter_parser::{AdGuardParser, FilterParser};

    #[test]
    fn no_false_negatives_for_names_or_ancestors() {
        let parser = AdGuardParser;
        let rules: Vec<_> = (0..1_000)
            .map(|index| parser.parse(&format!("||domain{index}.example^")).unwrap())
            .collect();
        let filter = FuseIndex::new(&rules).unwrap();
        for index in 0..1_000 {
            let domain = format!("domain{index}.example");
            assert!(filter.contains(&domain));
            assert!(filter.contains_domain_or_ancestor(&format!("a.b.{domain}")));
        }
    }

    #[test]
    fn serialization_preserves_membership_and_metadata() {
        let parser = AdGuardParser;
        let rules = vec![parser.parse("||example.com^").unwrap()];
        let filter = FuseIndex::new(&rules).unwrap();
        let loaded = FuseIndex::from_bytes(&filter.to_bytes().unwrap()).unwrap();
        assert_eq!(loaded.len(), 1);
        assert!(loaded.contains_domain_or_ancestor("www.example.com"));
        assert_eq!(loaded.false_positive_rate(), 1.0 / 65_536.0);
    }
}
