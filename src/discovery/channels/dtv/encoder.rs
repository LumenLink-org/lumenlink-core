//! DTV Encoder
//!
//! Encodes gateway information into MPEG Transport Stream packets.

use crate::discovery::GatewayInfo;
use crate::discovery::channels::dtv::{TsPacket, AdaptationField, pids};
use anyhow::Result;
use serde_json;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

/// DTV encoder for gateway information
pub struct DtvEncoder {
    /// Scatter pattern for hiding data across packets
    scatter_interval: usize,
}

impl DtvEncoder {
    /// Create new DTV encoder
    pub fn new() -> Self {
        Self {
            scatter_interval: 13, // Scatter pattern to avoid detection
        }
    }
    
    /// Create with custom scatter interval
    pub fn with_scatter_interval(interval: usize) -> Self {
        Self {
            scatter_interval: interval,
        }
    }
    
    /// Encode gateway information into TS packets
    pub fn encode_gateway_info(&self, gateway: &GatewayInfo, base_packets: &[TsPacket]) -> Result<Vec<TsPacket>> {
        // Serialize gateway info
        let gateway_json = serde_json::to_vec(gateway)?;
        
        // Base64 encode for safe transmission
        let encoded = URL_SAFE_NO_PAD.encode(&gateway_json);
        let encoded_bytes = encoded.as_bytes();
        
        let mut packets = base_packets.to_vec();
        
        // Method 1: Scatter in adaptation field stuffing bytes
        for (i, byte_chunk) in encoded_bytes.chunks(8).enumerate() {
            let packet_idx = (i * self.scatter_interval) % packets.len();
            
            // Create adaptation field with hidden data
            let stuffing = byte_chunk.to_vec();
            let af = AdaptationField::with_stuffing(stuffing);
            
            // Modify packet
            if let Some(packet) = packets.get_mut(packet_idx) {
                *packet = packet.clone().set_adaptation_field(af.to_bytes());
            }
        }
        
        // Method 2: Add custom descriptor in NIT (Network Information Table)
        // Find NIT packets (PID 0x0010)
        for packet in &mut packets {
            if packet.pid == pids::NIT {
                // TODO: Add custom descriptor to NIT
                // This would require parsing and modifying NIT structure
            }
        }
        
        Ok(packets)
    }
    
    /// Estimate number of packets needed
    pub fn estimate_packet_count(&self, gateway: &GatewayInfo) -> usize {
        // Estimate: gateway JSON is ~200-500 bytes
        // Base64 encoded: ~300-700 bytes
        // 8 bytes per packet in adaptation field
        let estimated_encoded = 500;
        let chunks = (estimated_encoded + 8 - 1) / 8;
        chunks * self.scatter_interval // Account for scatter pattern
    }
}

impl Default for DtvEncoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_dtv_encoder_creation() {
        let encoder = DtvEncoder::new();
        assert_eq!(encoder.scatter_interval, 13);
    }
    
    #[test]
    fn test_encode_gateway_info() {
        let encoder = DtvEncoder::new();
        let gateway = GatewayInfo::new_test(
            "1.2.3.4".to_string(),
            443,
            vec!["masque".to_string()],
        );
        
        // Create some base packets
        let base_packets = vec![
            TsPacket::new(0x0010),
            TsPacket::new(0x0011),
            TsPacket::new(0x0012),
        ];
        
        let packets = encoder.encode_gateway_info(&gateway, &base_packets).unwrap();
        assert!(!packets.is_empty());
    }
}
