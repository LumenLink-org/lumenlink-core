//! LumenLink Core Library
//!
//! This is the shared Rust library used by mobile applications and server components.
//! It provides:
//! - Transport protocols (MASQUE, XTLS, Parasite, SSH)
//! - Discovery channels (GPS, FM RDS, TV, PLC, etc.)
//! - Cryptography (Hybrid Post-Quantum)
//! - Security features (Burner identities, compromise detection)
//! - Traffic shaping (DeepCorr defense)

#![warn(missing_docs)]
#![warn(clippy::all)]
#![warn(unsafe_code)] // Warn on unsafe code, but allow for dependencies

pub mod transports;
pub mod discovery;
pub mod crypto;
pub mod security;
pub mod shaping;
pub mod mixnet;

/// Re-export commonly used types
pub use transports::{TransportSelector, TransportPriority};
pub use discovery::{MultiChannelScanner, DiscoveryChannel};
pub use crypto::{KeyManager, HybridKeyExchange};

/// LumenLink Core Version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }
}
