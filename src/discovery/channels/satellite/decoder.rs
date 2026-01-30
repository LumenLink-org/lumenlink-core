//! Satellite Decoder
//!
//! Decodes gateway information from satellite API responses.

use crate::discovery::GatewayInfo;
use anyhow::{Context, Result};
use serde_json;

/// Satellite decoder for gateway information
#[derive(Clone)]
pub struct SatelliteDecoder {
    /// Collected API response data
    response_data: Vec<Vec<u8>>,
}

impl SatelliteDecoder {
    /// Create new satellite decoder
    pub fn new() -> Self {
        Self {
            response_data: Vec::new(),
        }
    }
    
    /// Process a satellite API response and extract data
    pub fn process_response(&mut self, response_data: &[u8]) -> Result<()> {
        self.response_data.push(response_data.to_vec());
        Ok(())
    }
    
    /// Try to decode gateway information from collected responses
    pub fn decode_gateway_info(&self) -> Result<GatewayInfo> {
        // Combine all response data
        let mut combined_data = Vec::new();
        for resp in &self.response_data {
            combined_data.extend_from_slice(resp);
        }
        
        // Try to find valid JSON in the data
        let gateway: GatewayInfo = serde_json::from_slice(&combined_data)
            .context("Failed to decode gateway info from satellite API responses")?;
        
        Ok(gateway)
    }
    
    /// Clear collected data
    pub fn clear(&mut self) {
        self.response_data.clear();
    }
}

impl Default for SatelliteDecoder {
    fn default() -> Self {
        Self::new()
    }
}
