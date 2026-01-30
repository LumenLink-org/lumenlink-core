//! Starlink Discovery Channel
//!
//! Discovers gateways by decoding information embedded in Starlink API responses.

use crate::discovery::{GatewayInfo, DiscoveryChannel};
use crate::discovery::channels::satellite::SatelliteDecoder;
use anyhow::Result;
use std::time::Duration;

/// Starlink discovery channel
pub struct StarlinkDiscoveryChannel {
    decoder: SatelliteDecoder,
    scan_timeout: Duration,
}

impl StarlinkDiscoveryChannel {
    /// Create new Starlink discovery channel
    pub fn new() -> Self {
        Self {
            decoder: SatelliteDecoder::new(),
            scan_timeout: Duration::from_secs(60),
        }
    }
}

impl Default for StarlinkDiscoveryChannel {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl DiscoveryChannel for StarlinkDiscoveryChannel {
    fn name(&self) -> &str {
        "Starlink API"
    }
    
    async fn scan(&self) -> Result<Vec<GatewayInfo>> {
        tracing::debug!("Starting Starlink API discovery scan");

        let client = reqwest::Client::builder()
            .timeout(self.scan_timeout)
            .build()?;

        let urls = [
            "https://api.starlink.com/public/state",
            "https://starlink.com",
        ];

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
        // Check if Starlink API is accessible
        // Would check for API credentials or device availability
        false // Requires Starlink device/API access
    }
}
