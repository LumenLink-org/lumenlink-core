//! Bitcoin Discovery Channel
//!
//! Discovers gateways by decoding information embedded in Bitcoin transactions.

use crate::discovery::{GatewayInfo, DiscoveryChannel};
use crate::discovery::channels::blockchain::BlockchainDecoder;
use anyhow::Result;
use std::time::Duration;

/// Bitcoin discovery channel
pub struct BitcoinDiscoveryChannel {
    decoder: BlockchainDecoder,
    rpc_endpoints: Vec<String>,
    scan_timeout: Duration,
}

impl BitcoinDiscoveryChannel {
    /// Create new Bitcoin discovery channel
    pub fn new() -> Self {
        Self {
            decoder: BlockchainDecoder::new(),
            rpc_endpoints: vec![
                "https://blockstream.info/api".to_string(),
                "https://mempool.space/api".to_string(),
            ],
            scan_timeout: Duration::from_secs(120),
        }
    }
}

impl Default for BitcoinDiscoveryChannel {
    fn default() -> Self {
        Self::new()
    }
}

impl BitcoinDiscoveryChannel {
    async fn scan_endpoint(
        &self,
        client: &reqwest::Client,
        base_url: &str,
    ) -> Result<Vec<GatewayInfo>> {
        let base = base_url.trim_end_matches('/');
        let height: u64 = client
            .get(format!("{}/blocks/tip/height", base))
            .send()
            .await?
            .json()
            .await?;

        for block_offset in 0..3 {
            let block_height = height.saturating_sub(block_offset);
            let block_hash: String = match client
                .get(format!("{}/block-height/{}", base, block_height))
                .send()
                .await?
                .text()
                .await
            {
                Ok(h) => h.trim().to_string(),
                Err(_) => continue,
            };

            let block: serde_json::Value = match client
                .get(format!("{}/block/{}", base, block_hash))
                .send()
                .await?
                .json()
                .await
            {
                Ok(b) => b,
                Err(_) => continue,
            };

            let tx_ids: Vec<String> = block
                .get("tx")
                .and_then(|t| t.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();

            for tx_id in tx_ids.into_iter().take(30) {
                let tx: serde_json::Value = match client
                    .get(format!("{}/tx/{}", base, tx_id))
                    .send()
                    .await?
                    .json()
                    .await
                {
                    Ok(t) => t,
                    Err(_) => continue,
                };
                if let Some(vout) = tx.get("vout").and_then(|v| v.as_array()) {
                    for out in vout {
                        if let Some(asm) = out
                            .get("scriptpubkey")
                            .and_then(|s| s.get("asm"))
                            .and_then(|a| a.as_str())
                        {
                            if asm.starts_with("OP_RETURN ") {
                                let parts: Vec<&str> = asm.split_whitespace().skip(1).collect();
                                let hex_data = parts.last().unwrap_or(&"");
                                if let Ok(data) = hex::decode(hex_data) {
                                    let mut dec = self.decoder.clone();
                                    if dec.process_transaction(&data).is_ok() {
                                        if let Ok(gw) = dec.decode_gateway_info() {
                                            return Ok(vec![gw]);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(Vec::new())
    }
}

#[async_trait::async_trait]
impl DiscoveryChannel for BitcoinDiscoveryChannel {
    fn name(&self) -> &str {
        "Bitcoin Blockchain"
    }
    
    async fn scan(&self) -> Result<Vec<GatewayInfo>> {
        tracing::debug!("Starting Bitcoin blockchain discovery scan");

        let client = reqwest::Client::builder()
            .timeout(self.scan_timeout)
            .build()?;

        for endpoint in &self.rpc_endpoints {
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
            power_mw: Some(50),
            battery_impact: Some("low".to_string()),
            continuous_scan: false,
        }
    }
    
    fn is_available(&self) -> bool {
        true
    }
}
