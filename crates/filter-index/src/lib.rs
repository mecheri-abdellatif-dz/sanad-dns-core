//! High-performance immutable DNS filter indexes.
//!
//! Exact names use an FST, ancestor matching uses a reversed-label trie,
//! wildcard/regex rules use compiled automata, and a Binary Fuse16 filter
//! accelerates negative lookups without introducing false-negative policy.

pub mod fst;
pub mod fuse;
pub mod index;
pub mod matcher;
pub mod snapshot;
pub mod trie;

pub use fst::FstIndex;
pub use fuse::FuseIndex;
pub use index::{
    FilterAction, FilterDecision, FilterEngine, FilterIndex, FilterIndexBuilder, FilterStats,
};
pub use matcher::MatcherIndex;
pub use snapshot::{FilterSnapshot, FilterSnapshotBuilder, ReloadReport, SnapshotManager};
pub use trie::TrieIndex;
