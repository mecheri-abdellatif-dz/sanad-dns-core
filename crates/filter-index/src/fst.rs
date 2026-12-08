//! Compressed finite-state transducer for exact canonical DNS-name lookup.

use std::collections::BTreeMap;
use std::sync::Arc;

use anyhow::{Context, Result};
use filter_parser::{FilterRule, RuleType};
use fst::{Map, MapBuilder};
use serde::{Deserialize, Serialize};

const FORMAT_VERSION: u32 = 1;

#[derive(Clone)]
pub struct FstIndex {
    map: Arc<Map<Vec<u8>>>,
    /// Flat rule-index table. Each FST value packs `(offset << 32) | length`.
    rule_indices: Arc<Vec<u32>>,
}

impl FstIndex {
    pub fn new(rules: &[FilterRule]) -> Result<Self> {
        let mut grouped: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
        for (index, rule) in rules.iter().enumerate() {
            if matches!(rule.rule_type, RuleType::Domain | RuleType::Hosts) {
                let index = u32::try_from(index).context("filter has more than u32::MAX rules")?;
                grouped.entry(&rule.pattern).or_default().push(index);
            }
        }

        let mut builder = MapBuilder::memory();
        let mut rule_indices = Vec::new();
        for (domain, indices) in grouped {
            let offset = u32::try_from(rule_indices.len()).context("FST index table overflow")?;
            let len = u32::try_from(indices.len()).context("too many rules for one domain")?;
            rule_indices.extend(indices);
            builder.insert(domain, ((offset as u64) << 32) | len as u64)?;
        }

        let bytes = builder.into_inner()?;
        Ok(Self {
            map: Arc::new(Map::new(bytes)?),
            rule_indices: Arc::new(rule_indices),
        })
    }

    pub fn empty() -> Result<Self> {
        Self::new(&[])
    }

    /// Returns every original rule index associated with this exact name.
    pub fn matching(&self, canonical_domain: &str) -> Vec<usize> {
        let Some(packed) = self.map.get(canonical_domain) else {
            return Vec::new();
        };
        let offset = (packed >> 32) as usize;
        let len = (packed & 0xffff_ffff) as usize;
        self.rule_indices[offset..offset + len]
            .iter()
            .map(|&index| index as usize)
            .collect()
    }

    pub fn exact_match(&self, canonical_domain: &str) -> Option<usize> {
        self.matching(canonical_domain).first().copied()
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let data = FstData {
            version: FORMAT_VERSION,
            fst: self.map.as_fst().as_bytes().to_vec(),
            rule_indices: self.rule_indices.as_ref().clone(),
        };
        bincode::serialize(&data).context("failed to serialize FST index")
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let data: FstData = bincode::deserialize(bytes).context("failed to decode FST index")?;
        if data.version != FORMAT_VERSION {
            anyhow::bail!("unsupported FST index version {}", data.version);
        }
        Ok(Self {
            map: Arc::new(Map::new(data.fst)?),
            rule_indices: Arc::new(data.rule_indices),
        })
    }
}

#[derive(Serialize, Deserialize)]
struct FstData {
    version: u32,
    fst: Vec<u8>,
    rule_indices: Vec<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use filter_parser::{AdGuardParser, FilterParser};

    fn rules() -> Vec<FilterRule> {
        let parser = AdGuardParser;
        vec![
            parser.parse("||example.com^").unwrap(),
            parser.parse("@@||example.com^$important").unwrap(),
            parser.parse("0.0.0.0 exact.test").unwrap(),
            parser.parse("||other.test^").unwrap(),
        ]
    }

    #[test]
    fn exact_lookup_preserves_duplicate_rule_patterns() {
        let index = FstIndex::new(&rules()).unwrap();
        assert_eq!(index.matching("example.com"), [0, 1]);
        assert_eq!(index.matching("EXAMPLE.COM"), Vec::<usize>::new());
        assert_eq!(index.matching("exact.test"), [2]);
        assert!(index.matching("www.example.com").is_empty());
    }

    #[test]
    fn serialization_round_trip() {
        let bytes = FstIndex::new(&rules()).unwrap().to_bytes().unwrap();
        let index = FstIndex::from_bytes(&bytes).unwrap();
        assert_eq!(index.len(), 3);
        assert_eq!(index.matching("example.com"), [0, 1]);
    }
}
