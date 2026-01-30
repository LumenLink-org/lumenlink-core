//! Monero Discovery Channel
//!
//! Discovers gateways by decoding information embedded in Monero transactions.

use crate::discovery::{GatewayInfo, DiscoveryChannel};
use crate::discovery::channels::blockchain::BlockchainDecoder;
use anyhow::Result;
use std::time::Duration;

/// Monero discovery channel
pub struct MoneroDiscoveryChannel {
    decoder: BlockchainDecoder,
    rpc_endpoints: Vec<String>,
    scan_timeout: Duration,
}

impl MoneroDiscoveryChannel {
    /// Create new Monero discovery channel
    pub fn new() -> Self {
        Self {
            decoder: BlockchainDecoder::new(),
            rpc_endpoints: vec![
                "https://xmr-node.cakewallet.com:18081".to_string(),
            ],
            scan_timeout: Duration::from_secs(120),
        }
    }
}

impl Default for MoneroDiscoveryChannel {
    fn default() -> Self {
        Self::new()
    }
}

impl MoneroDiscoveryChannel {
    async fn scan_endpoint(
        &self,
        client: &reqwest::Client,
        endpoint: &str,
    ) -> Result<Vec<GatewayInfo>> {
        let block_resp: serde_json::Value = client
            .post(endpoint)
            .json(&serde_json::json!({
                "jsonrpc": "2.0",
                "id": "0",
                "method": "get_block_count"
            }))
            .send()
            .await?
            .json()
            .await?;

        let height = block_resp
            .get("result")
            .and_then(|v| v.as_u64().or_else(|| v.get("count").and_then(|c| c.as_u64())))
            .unwrap_or(0);

        for offset in 0..3 {
            let block_height = height.saturating_sub(offset);
            let block: serde_json::Value = client
                .post(endpoint)
                .json(&serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": "0",
                    "method": "get_block",
                    "params": {"height": block_height}
                }))
                .send()
                .await?
                .json()
                .await?;

            if let Some(txs) = block.get("result").and_then(|r| r.get("tx_hashes")).and_then(|t| t.as_array()) {
                for tx_hash in txs.iter().take(10) {
                    if let Some(hash) = tx_hash.as_str() {
                        let tx: serde_json::Value = client
                            .post(endpoint)
                            .json(&serde_json::json!({
                                "jsonrpc": "2.0",
                                "id": "0",
                                "method": "get_transactions",
                                "params": {"txs_hashes": [hash], "decode_as_json": true}
                            }))
                            .send()
                            .await?
                            .json()
                            .await?;

                        if let Some(txs_data) = tx.get("result").and_then(|r| r.get("txs")).and_then(|t| t.as_array()) {
                            for t in txs_data {
                                if let Some(extra) = t.get("as_json").and_then(|j| j.get("extra")) {
                                    if let Some(extra_hex) = extra.as_str() {
                                        if let Ok(data) = hex::decode(extra_hex.trim_start_matches("0x")) {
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
            }
        }

        Ok(Vec::new())
    }
}

#[async_trait::async_trait]
impl DiscoveryChannel for MoneroDiscoveryChannel {
    fn name(&self) -> &str {
        "Monero Blockchain"
    }
    
    async fn scan(&self) -> Result<Vec<GatewayInfo>> {
        tracing::debug!("Starting Monero blockchain discovery scan");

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
