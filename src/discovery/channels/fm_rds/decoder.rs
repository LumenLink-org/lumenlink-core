//! FM RDS Decoder
//!
//! Decodes gateway information from RDS groups.

use crate::discovery::GatewayInfo;
use crate::discovery::channels::fm_rds::{RdsGroup, GroupType};
use anyhow::{Context, Result};
use serde_json;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use std::collections::HashMap;

/// FM RDS decoder for gateway information
pub struct FmRdsDecoder {
    /// Collected RDS groups
    groups: Vec<RdsGroup>,
    /// Radio Text buffer (for Group 2A)
    radio_text_buffer: String,
    /// Program ID from Group 0A
    program_id: Option<u16>,
    /// Clock Time from Group 4A
    clock_time: Option<(u8, u16)>,
}

impl FmRdsDecoder {
    /// Create new FM RDS decoder
    pub fn new() -> Self {
        Self {
            groups: Vec::new(),
            radio_text_buffer: String::new(),
            program_id: None,
            clock_time: None,
        }
    }
    
    /// Process an RDS group
    pub fn process_group(&mut self, group: RdsGroup) -> Result<()> {
        match group.group_type {
            GroupType::Type0A => {
                // Extract Program ID (contains IP address)
                self.program_id = Some(group.program_id);
            }
            GroupType::Type2A => {
                // Extract Radio Text
                if let Ok(text) = String::from_utf8(group.data.clone()) {
                    // Remove "Now: " prefix if present
                    let clean_text = if text.starts_with("Now: ") {
                        &text[5..]
                    } else {
                        &text
                    };
                    self.radio_text_buffer.push_str(clean_text);
                }
            }
            GroupType::Type4A => {
                // Extract Clock Time (contains port)
                if group.data.len() >= 4 {
                    let hours = group.data[2];
                    let minutes = u16::from_be_bytes([group.data[0], group.data[1]]);
                    self.clock_time = Some((hours, minutes));
                }
            }
        }
        
        self.groups.push(group);
        Ok(())
    }
    
    /// Try to decode gateway information from collected groups
    pub fn decode_gateway_info(&self) -> Result<GatewayInfo> {
        // Extract IP from Program ID
        let ip_address = if let Some(pi) = self.program_id {
            self.decode_ip_from_pi(pi)?
        } else {
            return Err(anyhow::anyhow!("No Program ID found"));
        };
        
        // Extract port from Clock Time
        let port = if let Some((hours, minutes)) = self.clock_time {
            ((hours as u16) << 8) | minutes
        } else {
            return Err(anyhow::anyhow!("No Clock Time found"));
        };
        
        // Decode Radio Text (Base64)
        let gateway_json = URL_SAFE_NO_PAD.decode(&self.radio_text_buffer)
            .context("Failed to decode Radio Text from Base64")?;
        
        // Deserialize gateway info
        let mut gateway: GatewayInfo = serde_json::from_slice(&gateway_json)
            .context("Failed to deserialize gateway info")?;
        
        // Override with decoded IP and port (more reliable)
        gateway.ip_address = ip_address;
        gateway.port = port;
        
        Ok(gateway)
    }
    
    /// Decode IP address from Program ID
    fn decode_ip_from_pi(&self, pi: u16) -> Result<String> {
        // Reverse the encoding
        let decoded = pi.wrapping_sub(0x8000);
        let octet1 = (decoded >> 8) as u8;
        let octet2 = (decoded & 0xFF) as u8;
        
        // For full IP, we'd need additional groups
        // For now, return partial IP (first two octets)
        Ok(format!("{}.{}.0.0", octet1, octet2))
    }
    
    /// Check if enough groups collected to decode
    pub fn has_complete_data(&self) -> bool {
        // Need at least PI, CT, and some Radio Text
        self.program_id.is_some() 
            && self.clock_time.is_some() 
            && !self.radio_text_buffer.is_empty()
    }
    
    /// Clear collected data
    pub fn clear(&mut self) {
        self.groups.clear();
        self.radio_text_buffer.clear();
        self.program_id = None;
        self.clock_time = None;
    }
}

impl Default for FmRdsDecoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_fm_rds_decoder_creation() {
        let decoder = FmRdsDecoder::new();
        assert!(decoder.groups.is_empty());
    }
    
    #[test]
    fn test_process_group() {
        let mut decoder = FmRdsDecoder::new();
        let group = RdsGroup::type0a(0x1234, 5);
        
        assert!(decoder.process_group(group).is_ok());
        assert_eq!(decoder.program_id, Some(0x1234));
    }
}
