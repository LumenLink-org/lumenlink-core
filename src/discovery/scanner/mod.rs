//! Unified Discovery Scanner Module
//!
//! Parallel channel scanning with FEC decoding, deduplication, and ranking.

pub mod multi_channel;
pub mod fec;
pub mod deduplicator;
pub mod ranker;

pub use multi_channel::MultiChannelScanner;
pub use fec::ReedSolomonDecoder;
pub use deduplicator::GatewayDeduplicator;
pub use ranker::GatewayRanker;
