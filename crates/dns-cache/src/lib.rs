//! SANAD-DNS TTL-aware Concurrent Cache
//!
//! High-performance DNS cache with TTL management and serve-stale support.

pub mod cache;
pub mod ttl;

pub use cache::{DnsCache, DnsCacheKey, DnsCacheEntry, CachedRecord, TtlPolicy, CacheStatsSnapshot, CacheSizeInfo};
pub use ttl::{TtlEntry, TtlPolicy, TtlManager, TtlStatsSnapshot};
