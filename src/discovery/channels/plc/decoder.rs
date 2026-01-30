//! PLC Decoder
//!
//! Decodes gateway information from PLC frames (smart meter readings).

use crate::discovery::GatewayInfo;
use crate::discovery::channels::plc::{PlcFrame, PlcEncoder};
use anyhow::{Context, Result};
use serde_json;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

/// PLC decoder for gateway information
pub struct PlcDecoder {
    /// Collected PLC frames
    frames: Vec<PlcFrame>,
    /// Extracted gateway data
    extracted_data: Vec<u8>,
}

impl PlcDecoder {
    /// Create new PLC decoder
    pub fn new() -> Self {
        Self {
            frames: Vec::new(),
            extracted_data: Vec::new(),
        }
    }
    
    /// Process a PLC frame
    pub fn process_frame(&mut self, frame: PlcFrame) -> Result<()> {
        // Extract gateway data from smart meter reading
        let gateway_data = PlcEncoder::extract_gateway_data(&frame.payload)?;
        self.extracted_data.extend_from_slice(&gateway_data);
        
        self.frames.push(frame);
        Ok(())
    }
    
    /// Try to decode gateway information from collected frames
    pub fn decode_gateway_info(&self) -> Result<GatewayInfo> {
        // Try to decode as Base64
        let gateway_json = URL_SAFE_NO_PAD.decode(&self.extracted_data)
            .context("Failed to decode PLC frame data from Base64")?;
        
        // Deserialize gateway info
        let gateway: GatewayInfo = serde_json::from_slice(&gateway_json)
            .context("Failed to deserialize gateway info from PLC frames")?;
        
        Ok(gateway)
    }
    
    /// Check if enough frames collected to decode
    pub fn has_complete_data(&self) -> bool {
        // Need at least one frame with gateway data
        !self.frames.is_empty() && !self.extracted_data.is_empty()
    }
    
    /// Clear collected data
    pub fn clear(&mut self) {
        self.frames.clear();
        self.extracted_data.clear();
    }
}

impl Default for PlcDecoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::channels::plc::PlcEncoder;

    #[test]
    fn test_plc_decoder_creation() {
        let decoder = PlcDecoder::new();
        assert!(decoder.frames.is_empty());
    }

    #[test]
    fn test_process_frame() {
        let mut decoder = PlcDecoder::new();
        let encoder = PlcEncoder::new();
        let gateway = GatewayInfo::new_test(
            "1.2.3.4".to_string(),
            443,
            vec!["masque".to_string()],
        );

        let frame = encoder.encode_gateway_info(&gateway).unwrap();
        assert!(decoder.process_frame(frame).is_ok());
    }

    #[test]
    fn test_plc_encode_decode_end_to_end() {
        let gateway = GatewayInfo::new_test(
            "192.168.1.1".to_string(),
            8443,
            vec!["masque".to_string(), "xtls".to_string()],
        );

        let encoder = PlcEncoder::new();
        let frame = encoder.encode_gateway_info(&gateway).unwrap();

        let mut decoder = PlcDecoder::new();
        decoder.process_frame(frame).unwrap();

        assert!(decoder.has_complete_data());
        let decoded = decoder.decode_gateway_info().unwrap();
        assert_eq!(decoded.ip_address, gateway.ip_address);
        assert_eq!(decoded.port, gateway.port);
    }
}
