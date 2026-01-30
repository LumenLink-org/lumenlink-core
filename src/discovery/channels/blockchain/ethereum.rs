//! Ethereum Discovery Channel
//!
//! Discovers gateways by decoding information embedded in Ethereum transactions.

use crate::discovery::{GatewayInfo, DiscoveryChannel};
use crate::discovery::channels::blockchain::BlockchainDecoder;
use anyhow::{Context, Result};
use std::time::Duration;

/// Ethereum discovery channel
pub struct EthereumDiscoveryChannel {
    decoder: BlockchainDecoder,
    rpc_endpoints: Vec<String>,
    scan_timeout: Duration,
}

impl EthereumDiscoveryChannel {
    /// Create new Ethereum discovery channel
    pub fn new() -> Self {
        Self {
            decoder: BlockchainDecoder::new(),
            rpc_endpoints: vec![
                "https://eth.llamarpc.com".to_string(),
                "https://rpc.ankr.com/eth".to_string(),
                "https://ethereum.publicnode.com".to_string(),
            ],
            scan_timeout: Duration::from_secs(120), // 2 minutes
        }
    }
    
    /// Create with custom RPC endpoints
    pub fn with_endpoints(rpc_endpoints: Vec<String>) -> Self {
        Self {
            decoder: BlockchainDecoder::new(),
            rpc_endpoints,
            scan_timeout: Duration::from_secs(120),
        }
    }
}

impl Default for EthereumDiscoveryChannel {
    fn default() -> Self {
        Self::new()
    }
}

impl EthereumDiscoveryChannel {
    async fn scan_endpoint(
        &self,
        client: &reqwest::Client,
        endpoint: &str,
    ) -> Result<Vec<GatewayInfo>> {
        let block_num: String = client
            .post(endpoint)
            .json(&serde_json::json!({
                "jsonrpc": "2.0",
                "method": "eth_blockNumber",
                "params": [],
                "id": 1
            }))
            .send()
            .await?
            .json::<serde_json::Value>()
            .await?
            .get("result")
            .and_then(|v| v.as_str())
            .unwrap_or("0x0")
            .to_string();

        let block_hex = block_num.trim_start_matches("0x");
        let block_num = u64::from_str_radix(block_hex, 16).unwrap_or(0);

        for offset in 0..5 {
            let block = format!("0x{:x}", block_num.saturating_sub(offset));
            let block_resp: serde_json::Value = client
                .post(endpoint)
                .json(&serde_json::json!({
                    "jsonrpc": "2.0",
                    "method": "eth_getBlockByNumber",
                    "params": [block, true],
                    "id": 1
                }))
                .send()
                .await?
                .json()
                .await?;

            let txs = block_resp
                .get("result")
                .and_then(|b| b.get("transactions"))
                .and_then(|t| t.as_array())
                .unwrap_or(&vec![]);

            for tx in txs.iter().take(30) {
                let input = tx
                    .get("input")
                    .and_then(|i| i.as_str())
                    .unwrap_or("0x");
                if input.len() > 10 {
                    let hex_data = input.trim_start_matches("0x");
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

        Ok(Vec::new())
    }
}

#[async_trait::async_trait]
impl DiscoveryChannel for EthereumDiscoveryChannel {
    fn name(&self) -> &str {
        "Ethereum Blockchain"
    }
    
    async fn scan(&self) -> Result<Vec<GatewayInfo>> {
        tracing::debug!("Starting Ethereum blockchain discovery scan");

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
        // Ethereum RPC endpoints are generally available
        // Check if we can reach at least one endpoint
        true // Assume available (would check connectivity in production)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_ethereum_channel_creation() {
        let channel = EthereumDiscoveryChannel::new();
        assert_eq!(channel.name(), "Ethereum Blockchain");
    }
}
