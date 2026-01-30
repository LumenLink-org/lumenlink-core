//! Iridium Discovery Channel
//!
//! Discovers gateways by decoding information embedded in Iridium satellite API responses.

use crate::discovery::{GatewayInfo, DiscoveryChannel};
use crate::discovery::channels::satellite::SatelliteDecoder;
use anyhow::Result;
use std::time::Duration;

/// Iridium discovery channel
pub struct IridiumDiscoveryChannel {
    decoder: SatelliteDecoder,
    scan_timeout: Duration,
}

impl IridiumDiscoveryChannel {
    /// Create new Iridium discovery channel
    pub fn new() -> Self {
        Self {
            decoder: SatelliteDecoder::new(),
            scan_timeout: Duration::from_secs(120), // Iridium can be slower
        }
    }
}

impl Default for IridiumDiscoveryChannel {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl DiscoveryChannel for IridiumDiscoveryChannel {
    fn name(&self) -> &str {
        "Iridium Satellite"
    }
    
    async fn scan(&self) -> Result<Vec<GatewayInfo>> {
        tracing::debug!("Starting Iridium satellite discovery scan");

        let client = reqwest::Client::builder()
            .timeout(self.scan_timeout)
            .build()?;

        let urls = ["https://www.iridium.com", "https://api.iridium.com"];
        for url in &urls {
            if let Ok(resp) = client.get(*url).send().await {
                if resp.status().is_success() {
                    if let Ok(body) = resp.text().await {
                        let mut dec = self.decoder.clone();
                        if dec.process_response(body.as_bytes()).is_ok() {
                            if let Ok(gw) = dec.decode_gateway_info() {
                                return Ok(vec![gw]);
                            }
                        }
                    }
                }
            }
        }

        Ok(Vec::new())
    }

    fn power_metadata(&self) -> crate::discovery::channels::PowerConsumptionMetadata {
        crate::discovery::channels::PowerConsumptionMetadata {
            power_mw: Some(100),
            battery_impact: Some("medium".to_string()),
            continuous_scan: false,
        }
    }

    fn is_available(&self) -> bool {
        false // Requires Iridium device/API access
    }
}
