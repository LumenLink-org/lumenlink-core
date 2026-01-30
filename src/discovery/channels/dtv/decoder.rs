//! DTV Decoder
//!
//! Decodes gateway information from MPEG Transport Stream packets.

use crate::discovery::GatewayInfo;
use crate::discovery::channels::dtv::{TsPacket, AdaptationField, pids};
use anyhow::{Context, Result};
use serde_json;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

/// DTV decoder for gateway information
pub struct DtvDecoder {
    /// Collected TS packets
    packets: Vec<TsPacket>,
    /// Extracted data from adaptation fields
    extracted_data: Vec<u8>,
    /// Scatter pattern (same as encoder)
    scatter_interval: usize,
}

impl DtvDecoder {
    /// Create new DTV decoder
    pub fn new() -> Self {
        Self {
            packets: Vec::new(),
            extracted_data: Vec::new(),
            scatter_interval: 13,
        }
    }
    
    /// Process a TS packet
    pub fn process_packet(&mut self, packet: TsPacket) -> Result<()> {
        // Extract data from adaptation field
        if let Some(ref af_bytes) = packet.adaptation_field {
            if let Ok(af) = AdaptationField::from_bytes(af_bytes) {
                let data = af.extract_data();
                if !data.is_empty() {
                    self.extracted_data.extend_from_slice(&data);
                }
            }
        }
        
        self.packets.push(packet);
        Ok(())
    }
    
    /// Try to decode gateway information from collected packets
    pub fn decode_gateway_info(&self) -> Result<GatewayInfo> {
        // Reconstruct data from scattered packets
        // Data is scattered every 13 packets
        let mut combined_data = Vec::new();
        
        // Collect data from adaptation fields in scatter pattern
        for (i, packet) in self.packets.iter().enumerate() {
            if i % self.scatter_interval == 0 {
                if let Some(ref af_bytes) = packet.adaptation_field {
                    if let Ok(af) = AdaptationField::from_bytes(af_bytes) {
                        combined_data.extend_from_slice(&af.stuffing_bytes);
                    }
                }
            }
        }
        
        // Try to decode as Base64
        let gateway_json = URL_SAFE_NO_PAD.decode(&combined_data)
            .context("Failed to decode adaptation field data from Base64")?;
        
        // Deserialize gateway info
        let gateway: GatewayInfo = serde_json::from_slice(&gateway_json)
            .context("Failed to deserialize gateway info from DTV packets")?;
        
        Ok(gateway)
    }
    
    /// Check if enough packets collected to decode
    pub fn has_complete_data(&self) -> bool {
        // Need at least a few packets with adaptation fields
        self.packets.len() >= self.scatter_interval * 2
            && !self.extracted_data.is_empty()
    }
    
    /// Clear collected data
    pub fn clear(&mut self) {
        self.packets.clear();
        self.extracted_data.clear();
    }
}

impl Default for DtvDecoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::channels::dtv::DtvEncoder;

    #[test]
    fn test_dtv_decoder_creation() {
        let decoder = DtvDecoder::new();
        assert!(decoder.packets.is_empty());
    }

    #[test]
    fn test_process_packet() {
        let mut decoder = DtvDecoder::new();
        let packet = TsPacket::new(0x0010);

        assert!(decoder.process_packet(packet).is_ok());
    }

    #[test]
    fn test_dtv_encode_decode_end_to_end() {
        let gateway = crate::discovery::GatewayInfo::new_test(
            "10.0.0.1".to_string(),
            443,
            vec!["masque".to_string(), "xtls".to_string()],
        );

        let encoder = DtvEncoder::new();
        let base_packets: Vec<TsPacket> = (0..50).map(|i| TsPacket::new(0x0010 + (i % 10))).collect();
        let encoded_packets = encoder.encode_gateway_info(&gateway, &base_packets).unwrap();

        let mut decoder = DtvDecoder::new();
        for packet in encoded_packets {
            decoder.process_packet(packet).unwrap();
        }

        assert!(decoder.has_complete_data());
        let decoded = decoder.decode_gateway_info().unwrap();
        assert_eq!(decoded.ip_address, gateway.ip_address);
        assert_eq!(decoded.port, gateway.port);
    }
}
