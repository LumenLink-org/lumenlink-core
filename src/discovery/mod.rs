//! Discovery System
//!
//! Multi-channel unblockable discovery system using:
//! - GPS/GNSS
//! - FM RDS
//! - Digital TV
//! - Power Line Communication
//! - GSM Cell Broadcast
//! - And more...

pub mod channels;
pub mod scanner;
#[cfg(feature = "sdr")]
pub mod sdr;

pub use scanner::MultiChannelScanner;
pub use channels::{GatewayInfo, DiscoveryChannel};

use serde::{Deserialize, Serialize};
use chrono::Utc;

/// Gateway information discovered through any channel
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayInfo {
    /// Gateway unique identifier
    pub id: uuid::Uuid,
    /// Gateway public key
    pub public_key: Vec<u8>,
    /// Gateway IP address
    pub ip_address: String,
    /// Gateway port
    pub port: u16,
    /// Supported transport types
    pub transport_types: Vec<String>,
    /// Discovery channels that found this gateway
    pub discovery_channels: Vec<String>,
    /// Digital signature proving legitimacy
    pub signature: Vec<u8>,
    /// Timestamp when discovered
    pub discovered_at: chrono::DateTime<chrono::Utc>,
    /// Optional raw FEC-encoded payload (when channel returns FEC-encoded data)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_fec_payload: Option<Vec<u8>>,
}

impl GatewayInfo {
    /// Create a new gateway info (for testing)
    #[cfg(test)]
    pub fn new_test(
        ip_address: String,
        port: u16,
        transport_types: Vec<String>,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4(),
            public_key: vec![0u8; 32],
            ip_address,
            port,
            transport_types,
            discovery_channels: Vec::new(),
            signature: Vec::new(),
            discovered_at: Utc::now(),
            raw_fec_payload: None,
        }
    }
}
