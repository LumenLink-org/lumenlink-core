//! Blockchain Discovery Channel Module
//!
//! Discovers gateways by decoding information embedded in blockchain transactions.

pub mod ethereum;
pub mod bitcoin;
pub mod monero;
pub mod solana;
pub mod decoder;

pub use decoder::BlockchainDecoder;
pub use ethereum::EthereumDiscoveryChannel;
pub use bitcoin::BitcoinDiscoveryChannel;
pub use monero::MoneroDiscoveryChannel;
pub use solana::SolanaDiscoveryChannel;
