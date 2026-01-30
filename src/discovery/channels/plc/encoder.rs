//! PLC Encoder
//!
//! Encodes gateway information as fake smart meter readings.

use crate::discovery::GatewayInfo;
use crate::discovery::channels::plc::{PlcFrame, FrameControl, PlcAddressing};
use anyhow::Result;
use serde_json;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

/// PLC encoder for gateway information
pub struct PlcEncoder {
    /// Smart meter ID to use (for stealth)
    smart_meter_id: u16,
}

impl PlcEncoder {
    /// Create new PLC encoder
    pub fn new() -> Self {
        Self {
            smart_meter_id: 0x1234, // Default fake smart meter ID
        }
    }
    
    /// Create with custom smart meter ID
    pub fn with_meter_id(meter_id: u16) -> Self {
        Self {
            smart_meter_id: meter_id,
        }
    }
    
    /// Encode gateway information as smart meter reading
    pub fn encode_gateway_info(&self, gateway: &GatewayInfo) -> Result<PlcFrame> {
        // Serialize gateway info
        let gateway_json = serde_json::to_vec(gateway)?;
        
        // Base64 encode for safe transmission
        let encoded = URL_SAFE_NO_PAD.encode(&gateway_json);
        let encoded_bytes = encoded.as_bytes();
        
        // Create fake smart meter reading payload
        // Format: [timestamp][energy_kwh][gateway_data]
        let mut payload = Vec::new();
        
        // Timestamp (4 bytes) - looks like meter reading time
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as u32;
        payload.extend_from_slice(&timestamp.to_be_bytes());
        
        // Energy reading (4 bytes) - fake kWh value
        let energy_kwh: f32 = 1234.56; // Fake energy reading
        payload.extend_from_slice(&energy_kwh.to_bits().to_be_bytes());
        
        // Gateway data (encoded)
        payload.extend_from_slice(encoded_bytes);
        
        // Create PLC frame that looks like smart meter data
        let frame = PlcFrame::new(
            FrameControl::Data,
            PlcAddressing::Broadcast,
            payload,
        )
        .with_source_address(self.smart_meter_id);
        
        Ok(frame)
    }
    
    /// Extract gateway data from smart meter reading payload
    pub fn extract_gateway_data(payload: &[u8]) -> Result<Vec<u8>> {
        // Skip timestamp (4 bytes) and energy reading (4 bytes)
        if payload.len() < 8 {
            return Err(anyhow::anyhow!("Invalid smart meter payload"));
        }
        
        // Gateway data starts after 8 bytes
        let gateway_data = payload[8..].to_vec();
        Ok(gateway_data)
    }
}

impl Default for PlcEncoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_plc_encoder_creation() {
        let encoder = PlcEncoder::new();
        assert_eq!(encoder.smart_meter_id, 0x1234);
    }
    
    #[test]
    fn test_encode_gateway_info() {
        let encoder = PlcEncoder::new();
        let gateway = GatewayInfo::new_test(
            "1.2.3.4".to_string(),
            443,
            vec!["masque".to_string()],
        );
        
        let frame = encoder.encode_gateway_info(&gateway).unwrap();
        assert_eq!(frame.frame_control, FrameControl::Data);
        assert!(!frame.payload.is_empty());
    }
    
    #[test]
    fn test_extract_gateway_data() {
        let mut payload = vec![0u8; 8];
        payload.extend_from_slice(b"test_data");
        
        let extracted = PlcEncoder::extract_gateway_data(&payload).unwrap();
        assert_eq!(extracted, b"test_data");
    }
}
