//! CoAP Discovery Channel
//!
//! Discovers gateways by decoding information embedded in CoAP messages.

use crate::discovery::{GatewayInfo, DiscoveryChannel};
use crate::discovery::channels::iot::IoTDecoder;
use anyhow::Result;
use std::time::Duration;

/// CoAP discovery channel
pub struct CoapDiscoveryChannel {
    decoder: IoTDecoder,
    server_endpoints: Vec<String>,
    scan_timeout: Duration,
}

impl CoapDiscoveryChannel {
    /// Create new CoAP discovery channel
    pub fn new() -> Self {
        Self {
            decoder: IoTDecoder::new(),
            server_endpoints: vec![
                "coap://coap.me:5683".to_string(),
                "https://coap.me".to_string(),
            ],
            scan_timeout: Duration::from_secs(60),
        }
    }
}

impl Default for CoapDiscoveryChannel {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl DiscoveryChannel for CoapDiscoveryChannel {
    fn name(&self) -> &str {
        "CoAP"
    }
    
    async fn scan(&self) -> Result<Vec<GatewayInfo>> {
        tracing::debug!("Starting CoAP discovery scan");

        let client = reqwest::Client::builder()
            .timeout(self.scan_timeout)
            .build()?;

        for endpoint in &self.server_endpoints {
            if let Ok(gateways) = self.scan_endpoint(&client, endpoint).await {
                if !gateways.is_empty() {
                    return Ok(gateways);
                }
            }
        }

        Ok(Vec::new())
    }

    fn power_metadata(&self) -> crate::discovery::channels::PowerConsumptionMetadata {
        crate::discovery::channels::PowerConsumptionMetadata {
            power_mw: Some(60),
            battery_impact: Some("low".to_string()),
            continuous_scan: false,
        }
    }
    
    fn is_available(&self) -> bool {
        true
    }
}
