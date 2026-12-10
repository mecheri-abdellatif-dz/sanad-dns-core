//! SANAD-DNS TTL-aware Concurrent Cache
//!
//! High-performance DNS cache with TTL management, serve-stale support (RFC 8767),
//! and efficient concurrent access using sharded design.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use dashmap::DashMap;
use hickory_proto::rr::rdata::{A, AAAA, CNAME, MX, NS, NULL, PTR, SOA, TXT};
use hickory_proto::rr::{Name, RData, Record, RecordType};
use hickory_proto::serialize::binary::{BinDecodable, BinDecoder, BinEncodable, BinEncoder};
use quick_cache::sync::Cache as QuickCache;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::ttl::TtlPolicy;

/// DNS Cache Key - includes all factors that make a DNS response unique
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct DnsCacheKey {
    /// Query name (canonicalized)
    pub qname: String,
    /// Query type (A, AAAA, CNAME, etc.)
    pub qtype: u16,
    /// Query class (usually IN = 1)
    pub qclass: u16,
    /// Upstream view identifier (for split-horizon DNS)
    pub upstream_view: String,
    /// DNSSEC flags (DO bit, etc.)
    pub dnssec_flags: u16,
    /// EDNS Client Subnet context
    pub ecs_context: Option<String>,
    /// Policy context (client policy hash)
    pub policy_context: Option<String>,
}

impl DnsCacheKey {
    /// Create a new cache key from query parameters
    pub fn new(
        qname: Name,
        qtype: RecordType,
        qclass: u16,
        upstream_view: String,
        dnssec_flags: u16,
        ecs_context: Option<String>,
        policy_context: Option<String>,
    ) -> Self {
        Self {
            qname: qname.to_string().to_lowercase(),
            qtype: qtype.into(),
            qclass,
            upstream_view,
            dnssec_flags,
            ecs_context,
            policy_context,
        }
    }

    /// Create a simplified key for basic lookups
    pub fn simple(qname: &str, qtype: RecordType) -> Self {
        Self {
            qname: qname.to_lowercase(),
            qtype: qtype.into(),
            qclass: 1, // IN
            upstream_view: "default".to_string(),
            dnssec_flags: 0,
            ecs_context: None,
            policy_context: None,
        }
    }
}

/// Cached DNS response entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsCacheEntry {
    /// The DNS records in this response
    pub records: Vec<CachedRecord>,
    /// Original TTL from authoritative response
    pub original_ttl: u32,
    /// When this entry was cached
    pub cached_at: SystemTime,
    /// Whether this entry has DNSSEC validation
    pub dnssec_validated: bool,
    /// Whether this entry is a negative cache entry (NXDOMAIN, NODATA)
    pub is_negative: bool,
    /// RCODE for negative responses
    pub rcode: Option<u16>,
}

impl DnsCacheEntry {
    /// Create a new cache entry from response records
    pub fn new(
        records: Vec<Record>,
        ttl: u32,
        dnssec_validated: bool,
        is_negative: bool,
        rcode: Option<u16>,
    ) -> Self {
        let cached_records = records.into_iter().map(CachedRecord::from).collect();

        Self {
            records: cached_records,
            original_ttl: ttl,
            cached_at: SystemTime::now(),
            dnssec_validated,
            is_negative,
            rcode,
        }
    }

    /// Check if entry is expired
    pub fn is_expired(&self, ttl_policy: &TtlPolicy) -> bool {
        let elapsed = SystemTime::now()
            .duration_since(self.cached_at)
            .unwrap_or(Duration::MAX);

        let effective_ttl = ttl_policy.effective_ttl(self.original_ttl, self.is_negative);
        elapsed >= Duration::from_secs(effective_ttl as u64)
    }

    /// Get remaining TTL in seconds
    pub fn remaining_ttl(&self, ttl_policy: &TtlPolicy) -> u32 {
        let elapsed = SystemTime::now()
            .duration_since(self.cached_at)
            .unwrap_or(Duration::MAX);

        let effective_ttl = ttl_policy.effective_ttl(self.original_ttl, self.is_negative);
        let elapsed_secs = elapsed.as_secs() as u32;

        effective_ttl.saturating_sub(elapsed_secs)
    }

    /// Check if entry can be served stale (RFC 8767)
    pub fn can_serve_stale(&self, ttl_policy: &TtlPolicy) -> bool {
        if !ttl_policy.serve_stale_enabled {
            return false;
        }

        let elapsed = SystemTime::now()
            .duration_since(self.cached_at)
            .unwrap_or(Duration::MAX);

        let stale_ttl = ttl_policy.stale_ttl.unwrap_or(ttl_policy.max_ttl);
        elapsed < Duration::from_secs(stale_ttl as u64)
    }

    /// Get records with adjusted TTL for response
    pub fn records_with_ttl(&self, ttl_policy: &TtlPolicy) -> Vec<Record> {
        let remaining_ttl = self.remaining_ttl(ttl_policy);

        self.records
            .iter()
            .map(|cr| {
                let mut record = cr.to_record();
                record.ttl = remaining_ttl;
                record
            })
            .collect()
    }
}

/// Serialized DNS record for storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedRecord {
    pub name: String,
    pub record_type: u16,
    pub record_class: u16,
    pub ttl: u32,
    pub rdata: Vec<u8>,
}

impl From<Record> for CachedRecord {
    fn from(record: Record) -> Self {
        let mut rdata_buf = Vec::new();
        let mut encoder = BinEncoder::new(&mut rdata_buf);
        record.data.emit(&mut encoder).unwrap_or_default();

        let record_type = record.data.record_type();

        Self {
            name: record.name.to_string(),
            record_type: record_type.into(),
            record_class: record.dns_class.into(),
            ttl: record.ttl,
            rdata: rdata_buf,
        }
    }
}

impl CachedRecord {
    fn to_record(&self) -> Record {
        // Decode RData from wire format
        let name: Name = self.name.parse().unwrap_or_else(|_| Name::root());
        let mut decoder = BinDecoder::new(&self.rdata);
        let record_type = RecordType::from(self.record_type);
        let rdata = match record_type {
            RecordType::A => {
                let addr_bytes: [u8; 4] = decoder
                    .read_vec(4)
                    .ok()
                    .map(|r| r.unverified())
                    .unwrap_or_default()
                    .try_into()
                    .unwrap_or([0, 0, 0, 0]);
                RData::A(A(Ipv4Addr::from(addr_bytes)))
            }
            RecordType::AAAA => {
                let addr_bytes: [u8; 16] = decoder
                    .read_vec(16)
                    .ok()
                    .map(|r| r.unverified())
                    .unwrap_or_default()
                    .try_into()
                    .unwrap_or([0; 16]);
                RData::AAAA(AAAA(Ipv6Addr::from(addr_bytes)))
            }
            RecordType::CNAME => {
                let cname_name = Name::read(&mut decoder).unwrap_or_else(|_| Name::root());
                RData::CNAME(CNAME(cname_name))
            }
            RecordType::TXT => {
                let mut txt_chunks: Vec<String> = Vec::new();
                while decoder.index() < decoder.len() {
                    let len = decoder
                        .read_u8()
                        .ok()
                        .map(|r| r.unverified() as usize)
                        .unwrap_or(0);
                    if len == 0 {
                        break;
                    }
                    let chunk_bytes: Vec<u8> = decoder
                        .read_vec(len)
                        .ok()
                        .map(|r| r.unverified())
                        .unwrap_or_default();
                    if let Ok(chunk_str) = std::str::from_utf8(&chunk_bytes) {
                        txt_chunks.push(chunk_str.to_string());
                    }
                }
                match TXT::try_new(
                    txt_chunks
                        .into_iter()
                        .map(|s| s.into_bytes().into_boxed_slice()),
                ) {
                    Ok(txt) => RData::TXT(txt),
                    Err(_) => RData::NULL(NULL::with(vec![])),
                }
            }
            RecordType::NS => {
                let ns_name = Name::read(&mut decoder).unwrap_or_else(|_| Name::root());
                RData::NS(NS(ns_name))
            }
            RecordType::MX => {
                let pref = decoder.read_u16().ok().map(|r| r.unverified()).unwrap_or(0);
                let exch = Name::read(&mut decoder).unwrap_or_else(|_| Name::root());
                RData::MX(MX::new(pref, exch))
            }
            RecordType::SOA => {
                let mname = Name::read(&mut decoder).unwrap_or_else(|_| Name::root());
                let rname = Name::read(&mut decoder).unwrap_or_else(|_| Name::root());
                let serial = decoder.read_u32().ok().map(|r| r.unverified()).unwrap_or(0);
                let refresh = decoder
                    .read_u32()
                    .ok()
                    .map(|r| r.unverified() as i32)
                    .unwrap_or(0);
                let retry = decoder
                    .read_u32()
                    .ok()
                    .map(|r| r.unverified() as i32)
                    .unwrap_or(0);
                let expire = decoder
                    .read_u32()
                    .ok()
                    .map(|r| r.unverified() as i32)
                    .unwrap_or(0);
                let minimum = decoder.read_u32().ok().map(|r| r.unverified()).unwrap_or(0);
                RData::SOA(SOA::new(
                    mname, rname, serial, refresh, retry, expire, minimum,
                ))
            }
            RecordType::PTR => {
                let ptr_name = Name::read(&mut decoder).unwrap_or_else(|_| Name::root());
                RData::PTR(PTR(ptr_name))
            }
            _ => {
                let remaining = decoder.len() - decoder.index();
                let null_data: Vec<u8> = decoder
                    .read_vec(remaining)
                    .ok()
                    .map(|r| r.unverified())
                    .unwrap_or_default();
                RData::NULL(NULL::with(null_data))
            }
        };

        Record::from_rdata(name, self.ttl, rdata)
    }
}

/// Weighter for QuickCache - estimates size of cache entry
#[derive(Clone)]
struct CacheEntryWeighter;

impl quick_cache::Weighter<DnsCacheKey, DnsCacheEntry> for CacheEntryWeighter {
    fn weight(&self, _key: &DnsCacheKey, entry: &DnsCacheEntry) -> u64 {
        // Estimate memory size of entry
        let records_size: usize = entry
            .records
            .iter()
            .map(|r| r.rdata.len() + 100) // approximate
            .sum();
        (records_size + 512) as u64 // base overhead
    }
}

/// Sharded concurrent DNS cache
/// Uses multiple shards to reduce lock contention
pub struct DnsCache {
    /// Sharded cache for high concurrency
    shards: Vec<CacheShard>,
    /// Number of shards (power of 2)
    num_shards: usize,
    /// TTL policy
    ttl_policy: TtlPolicy,
    /// Cache statistics
    stats: Arc<CacheStats>,
    /// Negative cache (separate for faster NXDOMAIN lookups)
    negative_cache: DashMap<DnsCacheKey, DnsCacheEntry>,
    /// Maximum cache size per shard
    #[allow(dead_code)]
    max_size_per_shard: usize,
}

struct CacheShard {
    cache: QuickCache<DnsCacheKey, DnsCacheEntry, CacheEntryWeighter>,
    max_size: usize,
}

impl CacheShard {
    fn new(max_size: usize) -> Self {
        // Weight capacity: estimate ~1KB per entry average
        let weight_capacity = (max_size as u64) * 1024;
        Self {
            cache: QuickCache::with_weighter(max_size, weight_capacity, CacheEntryWeighter),
            max_size,
        }
    }
}

/// Cache statistics
#[derive(Debug, Default)]
pub struct CacheStats {
    pub hits: std::sync::atomic::AtomicU64,
    pub misses: std::sync::atomic::AtomicU64,
    pub insertions: std::sync::atomic::AtomicU64,
    pub evictions: std::sync::atomic::AtomicU64,
    pub negative_hits: std::sync::atomic::AtomicU64,
    pub stale_served: std::sync::atomic::AtomicU64,
}

impl CacheStats {
    pub fn hit_rate(&self) -> f64 {
        let hits = self.hits.load(std::sync::atomic::Ordering::Relaxed);
        let misses = self.misses.load(std::sync::atomic::Ordering::Relaxed);
        let total = hits + misses;

        if total == 0 {
            0.0
        } else {
            hits as f64 / total as f64
        }
    }
}

impl DnsCache {
    /// Create a new DNS cache
    pub fn new(max_size: usize, num_shards: usize, ttl_policy: TtlPolicy) -> Self {
        // Ensure num_shards is power of 2
        let num_shards = num_shards.next_power_of_two();
        let shard_size = (max_size / num_shards).max(1000);

        let shards = (0..num_shards)
            .map(|_| CacheShard::new(shard_size))
            .collect();

        Self {
            shards,
            num_shards,
            ttl_policy,
            stats: Arc::new(CacheStats::default()),
            negative_cache: DashMap::new(),
            max_size_per_shard: shard_size,
        }
    }

    /// Create a new DNS cache with default settings
    pub fn default_cache() -> Self {
        Self::new(1_000_000, 16, TtlPolicy::default())
    }
}

impl Default for DnsCache {
    fn default() -> Self {
        Self::default_cache()
    }
}

impl DnsCache {
    /// Get shard index for a key
    fn shard_index(&self, key: &DnsCacheKey) -> usize {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        (hasher.finish() as usize) & (self.num_shards - 1)
    }

    /// Lookup a key in the cache
    pub fn get(&self, key: &DnsCacheKey) -> Option<DnsCacheEntry> {
        // Check negative cache first
        if let Some(entry) = self.negative_cache.get(key) {
            if !entry.is_expired(&self.ttl_policy) {
                self.stats
                    .negative_hits
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                self.stats
                    .hits
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                return Some(entry.clone());
            } else {
                self.negative_cache.remove(key);
            }
        }

        // Check positive cache
        let shard_idx = self.shard_index(key);
        let shard = &self.shards[shard_idx];

        if let Some(entry) = shard.cache.get(key) {
            if !entry.is_expired(&self.ttl_policy) {
                self.stats
                    .hits
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                return Some(entry.clone());
            } else if entry.can_serve_stale(&self.ttl_policy) {
                // Serve stale
                self.stats
                    .stale_served
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                self.stats
                    .hits
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                return Some(entry.clone());
            }
        }

        self.stats
            .misses
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        None
    }

    /// Insert an entry into the cache
    pub fn insert(&self, key: DnsCacheKey, entry: DnsCacheEntry) {
        self.stats
            .insertions
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        let shard_idx = self.shard_index(&key);
        let shard = &self.shards[shard_idx];

        // Check if we need to evict
        if shard.cache.len() >= shard.max_size {
            self.stats
                .evictions
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }

        if entry.is_negative {
            self.negative_cache.insert(key, entry);
        } else {
            shard.cache.insert(key, entry);
        }
    }

    /// Remove an entry from the cache
    pub fn remove(&self, key: &DnsCacheKey) -> bool {
        let shard_idx = self.shard_index(key);
        let shard = &self.shards[shard_idx];

        shard.cache.remove(key).is_some() || self.negative_cache.remove(key).is_some()
    }

    /// Clear all caches
    pub fn clear(&self) {
        for shard in &self.shards {
            shard.cache.clear();
        }
        self.negative_cache.clear();
    }

    /// Get cache statistics
    pub fn stats(&self) -> CacheStatsSnapshot {
        CacheStatsSnapshot {
            hits: self.stats.hits.load(std::sync::atomic::Ordering::Relaxed),
            misses: self.stats.misses.load(std::sync::atomic::Ordering::Relaxed),
            insertions: self
                .stats
                .insertions
                .load(std::sync::atomic::Ordering::Relaxed),
            evictions: self
                .stats
                .evictions
                .load(std::sync::atomic::Ordering::Relaxed),
            negative_hits: self
                .stats
                .negative_hits
                .load(std::sync::atomic::Ordering::Relaxed),
            stale_served: self
                .stats
                .stale_served
                .load(std::sync::atomic::Ordering::Relaxed),
            total_entries: self.total_entries(),
            hit_rate: self.stats.hit_rate(),
        }
    }

    /// Get total number of entries across all shards
    fn total_entries(&self) -> usize {
        let positive: usize = self.shards.iter().map(|s| s.cache.len()).sum();
        let negative = self.negative_cache.len();
        positive + negative
    }

    /// Get TTL policy
    pub fn ttl_policy(&self) -> &TtlPolicy {
        &self.ttl_policy
    }

    /// Set TTL policy
    pub fn set_ttl_policy(&mut self, policy: TtlPolicy) {
        self.ttl_policy = policy;
    }

    /// Prefetch entries (warm cache)
    pub fn prefetch(&self, keys: Vec<DnsCacheKey>) {
        // In a real implementation, this would trigger upstream lookups
        // For now, just log
        debug!("Prefetch requested for {} keys", keys.len());
    }

    /// Get cache size info
    pub fn size_info(&self) -> CacheSizeInfo {
        let positive: usize = self.shards.iter().map(|s| s.cache.len()).sum();
        let negative = self.negative_cache.len();
        let max_positive: usize = self.shards.iter().map(|s| s.max_size).sum();

        CacheSizeInfo {
            positive_entries: positive,
            negative_entries: negative,
            max_positive_entries: max_positive,
            num_shards: self.num_shards,
        }
    }
}

/// Cache statistics snapshot
#[derive(Debug, Clone, Serialize)]
pub struct CacheStatsSnapshot {
    pub hits: u64,
    pub misses: u64,
    pub insertions: u64,
    pub evictions: u64,
    pub negative_hits: u64,
    pub stale_served: u64,
    pub total_entries: usize,
    pub hit_rate: f64,
}

/// Cache size information
#[derive(Debug, Clone, Serialize)]
pub struct CacheSizeInfo {
    pub positive_entries: usize,
    pub negative_entries: usize,
    pub max_positive_entries: usize,
    pub num_shards: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::rr::RecordType;
    use std::net::Ipv4Addr;

    #[test]
    fn test_cache_key_creation() {
        let key = DnsCacheKey::simple("example.com", RecordType::A);
        assert_eq!(key.qname, "example.com");
        assert_eq!(key.qtype, 1); // A
        assert_eq!(key.qclass, 1); // IN
    }

    #[test]
    fn test_cache_key_hash() {
        let key1 = DnsCacheKey::simple("example.com", RecordType::A);
        let key2 = DnsCacheKey::simple("example.com", RecordType::A);
        let key3 = DnsCacheKey::simple("test.com", RecordType::A);

        assert_eq!(key1, key2);
        assert_ne!(key1, key3);
    }

    #[test]
    fn test_ttl_policy() {
        let policy = TtlPolicy::default();

        // Positive response - respect_authoritative is true in default
        assert_eq!(policy.effective_ttl(3600, false), 3600); // within range
        assert_eq!(policy.effective_ttl(0, false), policy.min_ttl); // below min -> clamped to min
        assert_eq!(policy.effective_ttl(100000, false), policy.max_ttl); // above max -> clamped to max

        // Negative response
        assert_eq!(policy.effective_ttl(0, true), policy.negative_ttl);
    }

    #[test]
    fn test_cache_basic() {
        let cache = DnsCache::new(1000, 4, TtlPolicy::default());

        let key = DnsCacheKey::simple("example.com", RecordType::A);
        let entry = DnsCacheEntry::new(Vec::new(), 3600, false, false, None);

        // Insert
        cache.insert(key.clone(), entry);

        // Get
        let result = cache.get(&key);
        assert!(result.is_some());

        // Stats
        let stats = cache.stats();
        assert_eq!(stats.hits, 1);
        assert_eq!(stats.misses, 0);
    }

    #[test]
    fn test_cache_miss() {
        let cache = DnsCache::default();

        let key = DnsCacheKey::simple("nonexistent.com", RecordType::A);
        let result = cache.get(&key);

        assert!(result.is_none());

        let stats = cache.stats();
        assert_eq!(stats.hits, 0);
        assert_eq!(stats.misses, 1);
    }

    #[test]
    fn test_negative_cache() {
        let cache = DnsCache::default();

        let key = DnsCacheKey::simple("nxdomain.com", RecordType::A);
        let entry = DnsCacheEntry::new(Vec::new(), 300, false, true, Some(3)); // NXDOMAIN

        cache.insert(key.clone(), entry);

        let result = cache.get(&key);
        assert!(result.is_some());

        let stats = cache.stats();
        assert_eq!(stats.negative_hits, 1);
    }

    #[test]
    fn test_ttl_policy_defaults() {
        let policy = TtlPolicy::default();

        assert_eq!(policy.min_ttl, 1);
        assert_eq!(policy.max_ttl, 86400);
        assert_eq!(policy.negative_ttl, 300);
        assert!(policy.serve_stale_enabled);
        assert_eq!(policy.stale_ttl, Some(86400));
    }

    #[test]
    fn test_cache_sharding() {
        let cache = DnsCache::new(10000, 16, TtlPolicy::default());

        // Insert many entries
        for i in 0..1000 {
            let key = DnsCacheKey::simple(&format!("test{}.com", i), RecordType::A);
            let entry = DnsCacheEntry::new(Vec::new(), 3600, false, false, None);
            cache.insert(key, entry);
        }

        let stats = cache.stats();
        assert_eq!(stats.insertions, 1000);
        assert!(stats.total_entries > 0);
    }

    #[test]
    fn test_cache_clear() {
        let cache = DnsCache::default();

        let key = DnsCacheKey::simple("example.com", RecordType::A);
        let entry = DnsCacheEntry::new(Vec::new(), 3600, false, false, None);

        cache.insert(key.clone(), entry);
        cache.clear();

        let result = cache.get(&key);
        assert!(result.is_none());
    }

    #[test]
    fn test_cache_remove() {
        let cache = DnsCache::default();

        let key = DnsCacheKey::simple("example.com", RecordType::A);
        let entry = DnsCacheEntry::new(Vec::new(), 3600, false, false, None);

        cache.insert(key.clone(), entry);
        assert!(cache.get(&key).is_some());

        cache.remove(&key);
        assert!(cache.get(&key).is_none());
    }

    #[test]
    fn test_cache_stats() {
        let cache = DnsCache::default();

        // Insert some entries
        for i in 0..10 {
            let key = DnsCacheKey::simple(&format!("test{}.com", i), RecordType::A);
            let entry = DnsCacheEntry::new(Vec::new(), 3600, false, false, None);
            cache.insert(key, entry);
        }

        // Hit some
        for i in 0..5 {
            let key = DnsCacheKey::simple(&format!("test{}.com", i), RecordType::A);
            cache.get(&key);
        }

        // Miss some
        for i in 10..15 {
            let key = DnsCacheKey::simple(&format!("miss{}.com", i), RecordType::A);
            cache.get(&key);
        }

        let stats = cache.stats();
        assert_eq!(stats.hits, 5);
        assert_eq!(stats.misses, 5);
        assert!((stats.hit_rate - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_negative_cache_entry() {
        let cache = DnsCache::default();

        let key = DnsCacheKey::simple("nxdomain.test", RecordType::A);
        let entry = DnsCacheEntry::new(Vec::new(), 300, false, true, Some(3));

        cache.insert(key.clone(), entry);

        let result = cache.get(&key);
        assert!(result.is_some());
        assert!(result.unwrap().is_negative);
    }

    #[test]
    fn test_cache_size_info() {
        let cache = DnsCache::new(10000, 8, TtlPolicy::default());

        for i in 0..100 {
            let key = DnsCacheKey::simple(&format!("test{}.com", i), RecordType::A);
            let entry = DnsCacheEntry::new(Vec::new(), 3600, false, false, None);
            cache.insert(key, entry);
        }

        let info = cache.size_info();
        assert_eq!(info.positive_entries, 100);
        assert_eq!(info.num_shards, 8);
    }

    #[test]
    fn test_cached_record_roundtrip() {
        use hickory_proto::rr::{RData, Record};

        // Create a test record with absolute name (trailing dot)
        let record = Record::from_rdata(
            "example.com.".parse().unwrap(),
            3600,
            RData::A(A(Ipv4Addr::new(192, 0, 2, 1))),
        );

        // Convert to cached record
        let cached = CachedRecord::from(record.clone());

        // Convert back
        let decoded = cached.to_record();

        // Name should preserve trailing dot for absolute names
        assert_eq!(decoded.name.to_string(), "example.com.");
        assert_eq!(decoded.record_type(), RecordType::A);
        assert_eq!(decoded.ttl, 3600);

        if let RData::A(ip) = &decoded.data {
            assert_eq!(ip.to_string(), "192.0.2.1");
        } else {
            panic!("Expected A record");
        }
    }
}
