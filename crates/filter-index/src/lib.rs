//! SANAD-DNS Filter Index
//!
//! High-performance filter indexing using:
//! - FST (Finite State Transducer) for exact domain matching
//! - Reversed-label Trie for suffix matching
//! - Binary Fuse Filters for probabilistic prefiltering
//! - Compiled matchers for wildcard and regex rules

pub mod index;
pub mod fst;
pub mod trie;
pub mod fuse;
pub mod snapshot;

pub use index::FilterIndex;
pub use snapshot::FilterSnapshot;
