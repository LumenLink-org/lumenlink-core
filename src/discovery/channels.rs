//! Discovery Channels
//!
//! Individual channel implementations for unblockable gateway discovery.

pub mod gps;
pub mod fm_rds;
pub mod dtv;
pub mod plc;
pub mod blockchain;
pub mod iot;
pub mod satellite;
pub mod gsm;
pub mod lte_nr;
pub mod social_media;
pub mod national_intranet;

use crate::discovery::GatewayInfo;
use anyhow::Result;

/// Power consumption metadata for scanner resilience
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PowerConsumptionMetadata {
    /// Estimated power draw in milliwatts when scanning
    pub power_mw: Option<u32>,
    /// Battery impact: low, medium, high
    pub battery_impact: Option<String>,
    /// Whether channel requires continuous scanning
    pub continuous_scan: bool,
}

/// Base trait for all discovery channels
#[async_trait::async_trait]
pub trait DiscoveryChannel: Send + Sync {
    /// Channel name
    fn name(&self) -> &str;

    /// Scan for gateways on this channel
    async fn scan(&self) -> Result<Vec<GatewayInfo>>;

    /// Check if channel is available
    fn is_available(&self) -> bool {
        true
    }

    /// Power consumption metadata for scanner resilience
    fn power_metadata(&self) -> PowerConsumptionMetadata {
        PowerConsumptionMetadata::default()
    }
}

/// Gateway information (re-exported from mod.rs)
pub use crate::discovery::GatewayInfo;

/// GPS discovery channel (re-exported)
pub use gps::GpsDiscoveryChannel;

/// FM RDS discovery channel (re-exported)
pub use fm_rds::FmRdsDiscoveryChannel;

/// Digital TV discovery channel (re-exported)
pub use dtv::DtvDiscoveryChannel;

/// Power Line Communication discovery channel (re-exported)
pub use plc::PlcDiscoveryChannel;

/// Blockchain discovery channels (re-exported)
pub use blockchain::{
    EthereumDiscoveryChannel,
    BitcoinDiscoveryChannel,
    MoneroDiscoveryChannel,
    SolanaDiscoveryChannel,
};

/// IoT protocols discovery channels (re-exported)
pub use iot::{
    MqttDiscoveryChannel,
    CoapDiscoveryChannel,
};

/// Satellite API discovery channels (re-exported)
pub use satellite::{
    StarlinkDiscoveryChannel,
    IridiumDiscoveryChannel,
    InmarsatDiscoveryChannel,
};

/// Social media discovery channel (re-exported)
pub use social_media::SocialMediaDiscoveryChannel;

/// National intranet discovery channel (re-exported)
pub use national_intranet::NationalIntranetDiscoveryChannel;

/// GSM Cell Broadcast discovery channel (re-exported)
pub use gsm::GsmCellBroadcastChannel;

/// LTE/NR SIB discovery channel (re-exported)
pub use lte_nr::LteNrSibChannel;

/// Satellite API discovery channels (re-exported)
pub use satellite::{
    StarlinkDiscoveryChannel,
    IridiumDiscoveryChannel,
    InmarsatDiscoveryChannel,
};

/// Social media discovery channel (re-exported)
pub use social_media::SocialMediaDiscoveryChannel;

/// National intranet discovery channel (re-exported)
pub use national_intranet::NationalIntranetDiscoveryChannel;

/// GSM Cell Broadcast discovery channel (re-exported)
pub use gsm::GsmCellBroadcastChannel;

/// LTE/NR SIB discovery channel (re-exported)
pub use lte_nr::LteNrSibChannel;

/// Mock discovery channel for testing
#[cfg(test)]
pub struct MockDiscoveryChannel {
    name: String,
    gateways: Vec<GatewayInfo>,
}

#[cfg(test)]
impl MockDiscoveryChannel {
    pub fn new(name: String, gateways: Vec<GatewayInfo>) -> Self {
        Self { name, gateways }
    }
}

#[cfg(test)]
#[async_trait::async_trait]
impl DiscoveryChannel for MockDiscoveryChannel {
    fn name(&self) -> &str {
        &self.name
    }
    
    async fn scan(&self) -> Result<Vec<GatewayInfo>> {
        Ok(self.gateways.clone())
    }
}
