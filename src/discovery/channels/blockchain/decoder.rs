//! Blockchain Decoder
//!
//! Decodes gateway information from blockchain transactions.

use crate::discovery::GatewayInfo;
use anyhow::{Context, Result};
use serde_json;

/// Blockchain decoder for gateway information
#[derive(Clone)]
pub struct BlockchainDecoder {
    /// Collected transaction data
    transaction_data: Vec<Vec<u8>>,
}

impl BlockchainDecoder {
    /// Create new blockchain decoder
    pub fn new() -> Self {
        Self {
            transaction_data: Vec::new(),
        }
    }
    
    /// Process a blockchain transaction and extract data
    pub fn process_transaction(&mut self, tx_data: &[u8]) -> Result<()> {
        // Store transaction data
        self.transaction_data.push(tx_data.to_vec());
        
        Ok(())
    }
    
    /// Try to decode gateway information from collected transactions
    pub fn decode_gateway_info(&self) -> Result<GatewayInfo> {
        // Combine all transaction data
        let mut combined_data = Vec::new();
        for tx in &self.transaction_data {
            combined_data.extend_from_slice(tx);
        }
        
        // Try to find valid JSON in the data
        // Gateway info is JSON-encoded and embedded in transaction data
        let gateway: GatewayInfo = serde_json::from_slice(&combined_data)
            .context("Failed to decode gateway info from blockchain transactions")?;
        
        Ok(gateway)
    }
    
    /// Clear collected data
    pub fn clear(&mut self) {
        self.transaction_data.clear();
    }
}

impl Default for BlockchainDecoder {
    fn default() -> Self {
        Self::new()
    }
}
