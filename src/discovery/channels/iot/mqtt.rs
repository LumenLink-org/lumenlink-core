//! MQTT Discovery Channel
//!
//! Discovers gateways by decoding information embedded in MQTT messages.
//! Uses HTTP REST APIs of IoT platforms when MQTT broker exposes gateway data.

use crate::discovery::{GatewayInfo, DiscoveryChannel};
use crate::discovery::channels::iot::IoTDecoder;
use anyhow::Result;
use std::time::Duration;

/// MQTT discovery channel
pub struct MqttDiscoveryChannel {
    decoder: IoTDecoder,
    http_endpoints: Vec<String>,
    scan_timeout: Duration,
}

impl MqttDiscoveryChannel {
    /// Create new MQTT discovery channel
    pub fn new() -> Self {
        Self {
            decoder: IoTDecoder::new(),
            http_endpoints: vec![
                "https://broker.hivemq.com/mqtt".to_string(),
                "https://api.thingspeak.com/channels/1/feeds.json".to_string(),
            ],
            scan_timeout: Duration::from_secs(60),
        }
    }
}

impl Default for MqttDiscoveryChannel {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl DiscoveryChannel for MqttDiscoveryChannel {
    fn name(&self) -> &str {
        "MQTT"
    }

    async fn scan(&self) -> Result<Vec<GatewayInfo>> {
        tracing::debug!("Starting MQTT discovery scan");

        let client = reqwest::Client::builder()
            .timeout(self.scan_timeout)
            .build()?;

        for endpoint in &self.http_endpoints {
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
            power_mw: Some(80),
            battery_impact: Some("low".to_string()),
            continuous_scan: false,
        }
    }

    fn is_available(&self) -> bool {
        true
    }
}

impl MqttDiscoveryChannel {
    async fn scan_endpoint(
        &self,
        client: &reqwest::Client,
        endpoint: &str,
    ) -> Result<Vec<GatewayInfo>> {
        let resp = client.get(endpoint).send().await?;
        if !resp.status().is_success() {
            return Ok(Vec::new());
        }
        let body = resp.bytes().await?;
        let mut dec = self.decoder.clone();
        dec.process_message(&body)?;
        if let Ok(gw) = dec.decode_gateway_info() {
            return Ok(vec![gw]);
        }
        Ok(Vec::new())
    }
}
