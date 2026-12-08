//! Immutable filter snapshots and lock-free atomic replacement.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use arc_swap::ArcSwap;
use filter_parser::{normalize_domain, AdGuardParser, FilterParser, FilterRule};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::{FstIndex, FuseIndex, MatcherIndex, TrieIndex};

const FORMAT_VERSION: u32 = 1;

#[derive(Clone)]
pub struct FilterSnapshot {
    pub fst: Arc<FstIndex>,
    pub trie: Arc<TrieIndex>,
    pub fuse: Arc<FuseIndex>,
    pub matcher: Arc<MatcherIndex>,
    pub rules: Arc<Vec<FilterRule>>,
    version: u64,
    created_at: SystemTime,
}

impl FilterSnapshot {
    pub fn new(rules: Vec<FilterRule>, version: u64) -> Result<Self> {
        Ok(Self {
            fst: Arc::new(FstIndex::new(&rules).context("failed to build FST index")?),
            trie: Arc::new(TrieIndex::new(&rules).context("failed to build trie index")?),
            fuse: Arc::new(FuseIndex::new(&rules).context("failed to build Fuse index")?),
            matcher: Arc::new(MatcherIndex::new(&rules).context("failed to compile matchers")?),
            rules: Arc::new(rules),
            version,
            created_at: SystemTime::now(),
        })
    }

    pub fn empty(version: u64) -> Result<Self> {
        Self::new(Vec::new(), version)
    }

    /// Exception rules take precedence over blocking rules. Probabilistic
    /// positives only add exact verification work and never change the result.
    pub fn is_blocked(&self, domain: &str) -> bool {
        let matches = self.matching_rules(domain);
        !matches.is_empty()
            && !matches
                .iter()
                .any(|&index| self.rules[index].allows())
    }

    pub fn matching_rules(&self, domain: &str) -> Vec<usize> {
        let Ok(domain) = normalize_domain(domain) else {
            return Vec::new();
        };
        let mut results = Vec::new();

        if self.fuse.contains_domain_or_ancestor(&domain) {
            results.extend(self.fst.matching(&domain));
            results.extend(self.trie.find_matching_rules(&domain));
        }
        results.extend(self.matcher.matching(&domain));
        results.sort_unstable();
        results.dedup();
        results
    }

    pub fn get_rule(&self, index: usize) -> Option<&FilterRule> {
        self.rules.get(index)
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn created_at(&self) -> SystemTime {
        self.created_at
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let data = SnapshotData {
            version: FORMAT_VERSION,
            generation: self.version,
            created_at: self
                .created_at
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            fst: self.fst.to_bytes()?,
            trie: self.trie.to_bytes()?,
            fuse: self.fuse.to_bytes()?,
            matcher: self.matcher.to_bytes()?,
        };
        bincode::serialize(&data).context("failed to serialize filter snapshot")
    }

    pub fn from_bytes(bytes: &[u8], rules: Arc<Vec<FilterRule>>) -> Result<Self> {
        let data: SnapshotData = bincode::deserialize(bytes).context("failed to decode snapshot")?;
        if data.version != FORMAT_VERSION {
            anyhow::bail!("unsupported snapshot version {}", data.version);
        }
        Ok(Self {
            fst: Arc::new(FstIndex::from_bytes(&data.fst)?),
            trie: Arc::new(TrieIndex::from_bytes(&data.trie)?),
            fuse: Arc::new(FuseIndex::from_bytes(&data.fuse)?),
            matcher: Arc::new(MatcherIndex::from_bytes(&data.matcher)?),
            rules,
            version: data.generation,
            created_at: UNIX_EPOCH + Duration::from_secs(data.created_at),
        })
    }
}

#[derive(Serialize, Deserialize)]
struct SnapshotData {
    version: u32,
    generation: u64,
    created_at: u64,
    fst: Vec<u8>,
    trie: Vec<u8>,
    fuse: Vec<u8>,
    matcher: Vec<u8>,
}

#[derive(Default)]
pub struct FilterSnapshotBuilder {
    rules: Vec<FilterRule>,
    version: u64,
}

impl FilterSnapshotBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn version(mut self, version: u64) -> Self {
        self.version = version;
        self
    }

    pub fn add_rules(mut self, rules: Vec<FilterRule>) -> Self {
        self.rules.extend(rules);
        self
    }

    pub fn build(self) -> Result<FilterSnapshot> {
        FilterSnapshot::new(self.rules, self.version)
    }
}

pub struct SnapshotManager {
    current: ArcSwap<FilterSnapshot>,
    version_counter: AtomicU64,
    reload_lock: Mutex<()>,
    parser: AdGuardParser,
}

impl SnapshotManager {
    pub fn new() -> Result<Self> {
        Ok(Self {
            current: ArcSwap::from_pointee(FilterSnapshot::empty(0)?),
            version_counter: AtomicU64::new(0),
            reload_lock: Mutex::new(()),
            parser: AdGuardParser,
        })
    }

    #[inline]
    pub fn current(&self) -> Arc<FilterSnapshot> {
        self.current.load_full()
    }

    pub fn reload_from_lines<I, S>(&self, lines: I) -> Result<ReloadReport>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut rules = Vec::new();
        let mut rejected = 0;
        for line in lines {
            match self.parser.parse_line(line.as_ref()) {
                Ok(Some(rule)) => rules.push(rule),
                Ok(None) => {}
                Err(error) => {
                    rejected += 1;
                    tracing::warn!(%error, "ignoring invalid filter rule");
                }
            }
        }
        let parsed = rules.len();
        self.reload_from_rules(rules)?;
        Ok(ReloadReport { parsed, rejected })
    }

    pub fn reload_from_rules(&self, rules: Vec<FilterRule>) -> Result<()> {
        let _guard = self.reload_lock.lock();
        let version = self.version_counter.fetch_add(1, Ordering::AcqRel) + 1;
        let snapshot = FilterSnapshot::new(rules, version)?;
        self.current.store(Arc::new(snapshot));
        Ok(())
    }

    pub fn version(&self) -> u64 {
        self.version_counter.load(Ordering::Acquire)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReloadReport {
    pub parsed: usize,
    pub rejected: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subdomain_prefilter_has_no_false_negatives() {
        let parser = AdGuardParser;
        let snapshot = FilterSnapshot::new(
            vec![parser.parse("||example.com^").unwrap()],
            1,
        )
        .unwrap();
        assert!(snapshot.is_blocked("EXAMPLE.COM."));
        assert!(snapshot.is_blocked("a.b.example.com"));
        assert!(!snapshot.is_blocked("badexample.com"));
    }

    #[test]
    fn exceptions_override_blocking_rules() {
        let parser = AdGuardParser;
        let snapshot = FilterSnapshot::new(
            vec![
                parser.parse("||example.com^").unwrap(),
                parser.parse("@@||good.example.com^").unwrap(),
            ],
            1,
        )
        .unwrap();
        assert!(snapshot.is_blocked("ads.example.com"));
        assert!(!snapshot.is_blocked("good.example.com"));
        assert!(!snapshot.is_blocked("sub.good.example.com"));
    }

    #[test]
    fn reload_is_atomic_and_skips_comments() {
        let manager = SnapshotManager::new().unwrap();
        let report = manager
            .reload_from_lines(["! comment", "||example.com^", ""])
            .unwrap();
        assert_eq!(report.parsed, 1);
        assert_eq!(report.rejected, 0);
        assert_eq!(manager.current().version(), 1);
        assert!(manager.current().is_blocked("www.example.com"));
    }

    #[test]
    fn serialization_round_trip() {
        let parser = AdGuardParser;
        let rules = Arc::new(vec![
            parser.parse("||example.com^").unwrap(),
            parser.parse("||*.ads.test^").unwrap(),
        ]);
        let snapshot = FilterSnapshot::new(rules.as_ref().clone(), 9).unwrap();
        let loaded = FilterSnapshot::from_bytes(&snapshot.to_bytes().unwrap(), rules).unwrap();
        assert_eq!(loaded.version(), 9);
        assert!(loaded.is_blocked("www.example.com"));
        assert!(loaded.is_blocked("x.ads.test"));
    }
}
