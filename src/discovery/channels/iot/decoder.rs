//! IoT Decoder
//!
//! Decodes gateway information from MQTT and CoAP messages.

use crate::discovery::GatewayInfo;
use anyhow::{Context, Result};
use serde_json;

/// IoT decoder for gateway information
#[derive(Clone)]
pub struct IoTDecoder {
    /// Collected message data
    message_data: Vec<Vec<u8>>,
}

impl IoTDecoder {
    /// Create new IoT decoder
    pub fn new() -> Self {
        Self {
            message_data: Vec::new(),
        }
    }
    
    /// Process an IoT message and extract data
    pub fn process_message(&mut self, message_data: &[u8]) -> Result<()> {
        // Store message data
        self.message_data.push(message_data.to_vec());
        Ok(())
    }
    
    /// Try to decode gateway information from collected messages
    pub fn decode_gateway_info(&self) -> Result<GatewayInfo> {
        // Combine all message data
        let mut combined_data = Vec::new();
        for msg in &self.message_data {
            combined_data.extend_from_slice(msg);
        }
        
        // Try to find valid JSON in the data
        let gateway: GatewayInfo = serde_json::from_slice(&combined_data)
            .context("Failed to decode gateway info from IoT messages")?;
        
        Ok(gateway)
    }
    
    /// Clear collected data
    pub fn clear(&mut self) {
        self.message_data.clear();
    }
}

impl Default for IoTDecoder {
    fn default() -> Self {
        Self::new()
    }
}
