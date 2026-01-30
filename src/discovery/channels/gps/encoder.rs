//! GPS Encoder
//!
//! Encodes gateway information into GPS frames.

use crate::discovery::GatewayInfo;
use crate::discovery::channels::gps::{GnssFrame, ParityEncoder};
use anyhow::Result;
use serde_json;

/// GPS encoder for gateway information
pub struct GpsEncoder {
    /// PRN codes for GPS satellites (1-32)
    prn_codes: Vec<u8>,
}

impl GpsEncoder {
    /// Create new GPS encoder
    pub fn new() -> Self {
        // Use all 32 PRN codes for redundancy
        Self {
            prn_codes: (1..=32).collect(),
        }
    }
    
    /// Create encoder with specific PRN codes
    pub fn with_prns(prn_codes: Vec<u8>) -> Self {
        Self { prn_codes }
    }
    
    /// Encode gateway information into GPS frames
    pub fn encode_gateway_info(&self, gateway: &GatewayInfo) -> Result<Vec<GnssFrame>> {
        // Serialize gateway info to bytes
        let gateway_json = serde_json::to_vec(gateway)?;
        
        // Split into chunks that fit in GPS frames
        // Each frame can carry ~2 bytes in parity + 1 byte in telemetry = 3 bytes
        let chunk_size = 3;
        let chunks: Vec<&[u8]> = gateway_json.chunks(chunk_size).collect();
        
        let mut frames = Vec::new();
        
        // Encode in multiple PRN codes for redundancy
        for &prn in &self.prn_codes {
            // Create frames for each chunk
            for (idx, chunk) in chunks.iter().enumerate() {
                let mut frame = GnssFrame::new(prn)
                    .set_subframe((idx % 5 + 1) as u8); // Cycle through subframes 1-5
                
                // Method 1: Encode in Handover Word parity bits
                if !chunk.is_empty() {
                    let parity_data = if chunk.len() >= 2 {
                        &chunk[0..2]
                    } else {
                        chunk
                    };
                    let hw_code = ParityEncoder::encode_in_parity(parity_data, prn)?;
                    frame = frame.set_handover_word(hw_code);
                }
                
                // Method 2: Encode in telemetry reserved bits
                if chunk.len() >= 3 {
                    let tlm_data = &chunk[2..3];
                    let tlm_code = ParityEncoder::encode_in_telemetry(tlm_data)?;
                    frame = frame.set_telemetry_word(tlm_code);
                }
                
                frames.push(frame);
            }
        }
        
        Ok(frames)
    }
    
    /// Get number of frames needed for gateway info
    pub fn estimate_frame_count(&self, gateway: &GatewayInfo) -> usize {
        // Estimate: gateway JSON is typically ~200-500 bytes
        // Each frame carries ~3 bytes
        // With 32 PRN codes, we get redundancy
        let estimated_bytes = 300; // Conservative estimate
        let bytes_per_frame = 3;
        let frames_per_prn = (estimated_bytes + bytes_per_frame - 1) / bytes_per_frame;
        frames_per_prn * self.prn_codes.len()
    }
}

impl Default for GpsEncoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_gps_encoder_creation() {
        let encoder = GpsEncoder::new();
        assert_eq!(encoder.prn_codes.len(), 32);
    }
    
    #[test]
    fn test_encode_gateway_info() {
        let encoder = GpsEncoder::new();
        let gateway = GatewayInfo::new_test(
            "1.2.3.4".to_string(),
            443,
            vec!["masque".to_string()],
        );
        
        let frames = encoder.encode_gateway_info(&gateway).unwrap();
        assert!(!frames.is_empty());
    }
    
    #[test]
    fn test_estimate_frame_count() {
        let encoder = GpsEncoder::new();
        let gateway = GatewayInfo::new_test(
            "1.2.3.4".to_string(),
            443,
            vec!["masque".to_string()],
        );
        
        let count = encoder.estimate_frame_count(&gateway);
        assert!(count > 0);
    }
}
