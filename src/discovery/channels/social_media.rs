//! Social Media Steganography Discovery Channel
//!
//! Discovers gateways by decoding information embedded in social media posts.

use crate::discovery::{GatewayInfo, DiscoveryChannel};
use anyhow::Result;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use std::time::Duration;

/// Social media discovery channel
pub struct SocialMediaDiscoveryChannel {
    platforms: Vec<String>,
    scan_timeout: Duration,
}

impl SocialMediaDiscoveryChannel {
    /// Create new social media discovery channel
    pub fn new() -> Self {
        Self {
            platforms: vec![
                "twitter".to_string(),
                "telegram".to_string(),
                "reddit".to_string(),
            ],
            scan_timeout: Duration::from_secs(120),
        }
    }
}

impl Default for SocialMediaDiscoveryChannel {
    fn default() -> Self {
        Self::new()
    }
}

impl SocialMediaDiscoveryChannel {
    async fn scan_platform(
        &self,
        client: &reqwest::Client,
        platform: &str,
    ) -> Result<Vec<crate::discovery::GatewayInfo>> {
        match platform {
            "reddit" => {
                let url = "https://www.reddit.com/r/lumenlink/new.json?limit=25";
                let resp: serde_json::Value = client.get(url).send().await?.json().await?;
                if let Some(children) = resp
                    .get("data")
                    .and_then(|d| d.get("children"))
                    .and_then(|c| c.as_array())
                {
                    for child in children {
                        if let Some(data) = child.get("data") {
                            if let Some(selftext) = data.get("selftext").and_then(|s| s.as_str()) {
                                if let Ok(gw) = self.extract_gateway_from_text(selftext) {
                                    return Ok(vec![gw]);
                                }
                            }
                        }
                    }
                }
            }
            "twitter" => {
                let url = "https://www.reddit.com/r/lumenlink/new.json?limit=25";
                let resp: serde_json::Value = client.get(url).send().await?.json().await?;
                if let Some(children) = resp
                    .get("data")
                    .and_then(|d| d.get("children"))
                    .and_then(|c| c.as_array())
                {
                    for child in children {
                        if let Some(data) = child.get("data") {
                            if let Some(title) = data.get("title").and_then(|s| s.as_str()) {
                                if let Ok(gw) = self.extract_gateway_from_text(title) {
                                    return Ok(vec![gw]);
                                }
                            }
                        }
                    }
                }
            }
            "telegram" => {
                let url = "https://t.me/s/lumenlink";
                if let Ok(resp) = client.get(url).send().await {
                    if resp.status().is_success() {
                        if let Ok(body) = resp.text().await {
                            if let Ok(gw) = self.extract_gateway_from_text(&body) {
                                return Ok(vec![gw]);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(Vec::new())
    }

    fn extract_gateway_from_text(&self, text: &str) -> Result<crate::discovery::GatewayInfo> {
        if let Some(start) = text.find("lumenlink://") {
            let rest = &text[start + 12..];
            if let Some(end) = rest.find(|c: char| c.is_whitespace() || c == '\n') {
                let encoded = &rest[..end];
                if let Ok(decoded) = URL_SAFE_NO_PAD.decode(encoded) {
                    return serde_json::from_slice(&decoded)
                        .map_err(|e| anyhow::anyhow!("Decode: {}", e));
                }
            }
        }
        Err(anyhow::anyhow!("No gateway data found"))
    }
}

#[async_trait::async_trait]
impl DiscoveryChannel for SocialMediaDiscoveryChannel {
    fn name(&self) -> &str {
        "Social Media Steganography"
    }
    
    async fn scan(&self) -> Result<Vec<GatewayInfo>> {
        tracing::debug!("Starting social media discovery scan");

        let client = reqwest::Client::builder()
            .timeout(self.scan_timeout)
            .user_agent("LumenLink/1.0")
            .build()?;

        for platform in &self.platforms {
            if let Ok(gateways) = self.scan_platform(&client, platform).await {
                if !gateways.is_empty() {
                    return Ok(gateways);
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
        true // Social media platforms are generally accessible
    }
}
