//! Blockchain Discovery Channels
//!
//! Discovers gateways by decoding information embedded in blockchain transactions.

mod blockchain;
pub use blockchain::*;

use crate::discovery::{GatewayInfo, DiscoveryChannel};

/// Ethereum discovery channel (re-exported)
pub use blockchain::EthereumDiscoveryChannel;

/// Bitcoin discovery channel (re-exported)
pub use blockchain::BitcoinDiscoveryChannel;

/// Monero discovery channel (re-exported)
pub use blockchain::MoneroDiscoveryChannel;

/// Solana discovery channel (re-exported)
pub use blockchain::SolanaDiscoveryChannel;
