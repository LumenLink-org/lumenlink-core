//! Solana Discovery Channel
//!
//! Discovers gateways by decoding information embedded in Solana transactions.

use crate::discovery::{GatewayInfo, DiscoveryChannel};
use crate::discovery::channels::blockchain::BlockchainDecoder;
use anyhow::Result;
use std::time::Duration;

/// Solana discovery channel
pub struct SolanaDiscoveryChannel {
    decoder: BlockchainDecoder,
    rpc_endpoints: Vec<String>,
    scan_timeout: Duration,
}

impl SolanaDiscoveryChannel {
    /// Create new Solana discovery channel
    pub fn new() -> Self {
        Self {
            decoder: BlockchainDecoder::new(),
            rpc_endpoints: vec![
                "https://api.mainnet-beta.solana.com".to_string(),
                "https://solana-api.projectserum.com".to_string(),
            ],
            scan_timeout: Duration::from_secs(120),
        }
    }
}

impl Default for SolanaDiscoveryChannel {
    fn default() -> Self {
        Self::new()
    }
}

impl SolanaDiscoveryChannel {
    async fn scan_endpoint(
        &self,
        client: &reqwest::Client,
        endpoint: &str,
    ) -> Result<Vec<GatewayInfo>> {
        let slot_resp: serde_json::Value = client
            .post(endpoint)
            .json(&serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "getSlot"
            }))
            .send()
            .await?
            .json()
            .await?;

        let slot = slot_resp.get("result").and_then(|v| v.as_u64()).unwrap_or(0);

        for offset in 0..5 {
            let block_slot = slot.saturating_sub(offset);
            let block_resp: serde_json::Value = client
                .post(endpoint)
                .json(&serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": "getBlock",
                    "params": [block_slot, {"encoding": "jsonParsed", "transactionDetails": "full"}]
                }))
                .send()
                .await?
                .json()
                .await?;

            let block = block_resp.get("result");
            let txs = block
                .and_then(|b| b.get("transactions"))
                .and_then(|t| t.as_array())
                .unwrap_or(&vec![]);

            for tx in txs.iter().take(30) {
                if let Some(meta) = tx.get("transaction") {
                    if let Some(msg) = meta.get("message") {
                        for inst in msg.get("instructions").and_then(|i| i.as_array()).unwrap_or(&vec![]) {
                            if let Some(data) = inst.get("data") {
                                let data_str = data.as_str().unwrap_or("");
                                if let Ok(data_bytes) = STANDARD.decode(data_str) {
                                    let mut dec = self.decoder.clone();
                                    if dec.process_transaction(&data_bytes).is_ok() {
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
impl DiscoveryChannel for SolanaDiscoveryChannel {
    fn name(&self) -> &str {
        "Solana Blockchain"
    }
    
    async fn scan(&self) -> Result<Vec<GatewayInfo>> {
        tracing::debug!("Starting Solana blockchain discovery scan");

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
