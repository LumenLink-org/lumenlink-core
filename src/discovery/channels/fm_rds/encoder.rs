//! FM RDS Encoder
//!
//! Encodes gateway information into RDS groups.

use crate::discovery::GatewayInfo;
use crate::discovery::channels::fm_rds::{RdsGroup, GroupType};
use anyhow::Result;
use serde_json;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

/// FM RDS encoder for gateway information
pub struct FmRdsEncoder {
    /// FM frequency in MHz
    frequency: f64,
    /// Station name (for camouflage)
    station_name: String,
}

impl FmRdsEncoder {
    /// Create new FM RDS encoder
    pub fn new(frequency: f64) -> Self {
        Self {
            frequency,
            station_name: "LUMENLNK".to_string(), // Looks like legitimate station
        }
    }
    
    /// Create with custom station name
    pub fn with_station_name(frequency: f64, station_name: String) -> Self {
        Self {
            frequency,
            station_name,
        }
    }
    
    /// Encode gateway information into RDS groups
    pub fn encode_gateway_info(&self, gateway: &GatewayInfo) -> Result<Vec<RdsGroup>> {
        // Serialize gateway info
        let gateway_json = serde_json::to_vec(gateway)?;
        
        // Base64 encode for safe transmission
        let encoded = URL_SAFE_NO_PAD.encode(&gateway_json);
        
        let mut groups = Vec::new();
        
        // Method 1: Encode in Program ID (PI) - 16 bits
        // Can encode IP address in PI code
        let pi_code = self.encode_ip_in_pi(&gateway.ip_address)?;
        groups.push(RdsGroup::type0a(pi_code, 0));
        
        // Method 2: Encode in Radio Text (Group 2A) - 64 characters
        // Split encoded data across multiple Group 2A messages
        let rt_chunks: Vec<&str> = encoded.chunks(58).collect(); // Leave room for "Now: " prefix
        for (idx, chunk) in rt_chunks.iter().enumerate() {
            let text = if idx == 0 {
                format!("Now: {}", chunk)
            } else {
                chunk.to_string()
            };
            groups.push(RdsGroup::type2a(&text));
        }
        
        // Method 3: Encode in Clock Time offset (Group 4A)
        // Use time offset to encode port and other data
        let port = gateway.port;
        let hours = (port >> 8) as u8;
        let minutes = (port & 0xFF) as u16;
        groups.push(RdsGroup::type4a(
            pi_code,
            minutes,
            hours,
            0, // day
            0, // month
            0, // year
        ));
        
        Ok(groups)
    }
    
    /// Encode IP address in Program ID
    fn encode_ip_in_pi(&self, ip: &str) -> Result<u16> {
        // Parse IP address (e.g., "1.2.3.4")
        let parts: Vec<&str> = ip.split('.').collect();
        if parts.len() != 4 {
            return Err(anyhow::anyhow!("Invalid IP address format"));
        }
        
        // Encode first two octets in PI (16 bits)
        let octet1: u16 = parts[0].parse()?;
        let octet2: u16 = parts[1].parse()?;
        
        // Combine into PI code
        let pi = (octet1 << 8) | octet2;
        
        // Add magic number to make it look like legitimate PI
        Ok(pi.wrapping_add(0x8000))
    }
    
    /// Get number of RDS groups needed
    pub fn estimate_group_count(&self, gateway: &GatewayInfo) -> usize {
        // Estimate: gateway JSON is ~200-500 bytes
        // Base64 encoded: ~300-700 bytes
        // Radio Text: 58 bytes per group (with prefix)
        // Plus PI and CT groups
        let estimated_encoded = 500;
        let rt_groups = (estimated_encoded + 58 - 1) / 58;
        rt_groups + 2 // +1 for PI, +1 for CT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_fm_rds_encoder_creation() {
        let encoder = FmRdsEncoder::new(88.5);
        assert_eq!(encoder.frequency, 88.5);
    }
    
    #[test]
    fn test_encode_ip_in_pi() {
        let encoder = FmRdsEncoder::new(88.5);
        let pi = encoder.encode_ip_in_pi("1.2.3.4").unwrap();
        assert!(pi > 0);
    }
    
    #[test]
    fn test_encode_gateway_info() {
        let encoder = FmRdsEncoder::new(88.5);
        let gateway = GatewayInfo::new_test(
            "1.2.3.4".to_string(),
            443,
            vec!["masque".to_string()],
        );
        
        let groups = encoder.encode_gateway_info(&gateway).unwrap();
        assert!(!groups.is_empty());
    }
}
