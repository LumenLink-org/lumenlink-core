//! MPEG Transport Stream Structures
//!
//! Represents MPEG-TS packet structure for DTV steganography.

use anyhow::Result;

/// PID (Packet Identifier) type
pub type Pid = u16;

/// MPEG Transport Stream packet (188 bytes)
pub struct TsPacket {
    /// Sync byte (0x47)
    pub sync_byte: u8,
    /// Transport Error Indicator
    pub transport_error_indicator: bool,
    /// Payload Unit Start Indicator
    pub payload_unit_start_indicator: bool,
    /// Transport Priority
    pub transport_priority: bool,
    /// PID (Packet Identifier)
    pub pid: Pid,
    /// Transport Scrambling Control
    pub transport_scrambling_control: u8,
    /// Adaptation Field Control
    pub adaptation_field_control: u8,
    /// Continuity Counter
    pub continuity_counter: u8,
    /// Adaptation Field (if present)
    pub adaptation_field: Option<Vec<u8>>,
    /// Payload (if present)
    pub payload: Vec<u8>,
}

impl TsPacket {
    /// Create new TS packet
    pub fn new(pid: Pid) -> Self {
        Self {
            sync_byte: 0x47,
            transport_error_indicator: false,
            payload_unit_start_indicator: false,
            transport_priority: false,
            pid,
            transport_scrambling_control: 0,
            adaptation_field_control: 0b11, // Both adaptation field and payload
            continuity_counter: 0,
            adaptation_field: None,
            payload: Vec::new(),
        }
    }
    
    /// Set adaptation field
    pub fn set_adaptation_field(mut self, field: Vec<u8>) -> Self {
        self.adaptation_field = Some(field);
        self.adaptation_field_control = 0b11; // Both adaptation and payload
        self
    }
    
    /// Encode packet to bytes (188 bytes)
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![0u8; 188];
        
        // Header (4 bytes)
        bytes[0] = self.sync_byte;
        bytes[1] = ((self.transport_error_indicator as u8) << 7)
            | ((self.payload_unit_start_indicator as u8) << 6)
            | ((self.transport_priority as u8) << 5)
            | ((self.pid >> 8) as u8);
        bytes[2] = (self.pid & 0xFF) as u8;
        bytes[3] = ((self.transport_scrambling_control & 0x03) << 6)
            | ((self.adaptation_field_control & 0x03) << 4)
            | (self.continuity_counter & 0x0F);
        
        let mut offset = 4;
        
        // Adaptation Field
        if let Some(ref af) = self.adaptation_field {
            if !af.is_empty() {
                let af_len = af.len().min(183); // Max adaptation field size
                bytes[offset] = af_len as u8;
                offset += 1;
                bytes[offset..offset + af_len].copy_from_slice(&af[..af_len]);
                offset += af_len;
            }
        }
        
        // Payload
        let payload_len = (188 - offset).min(self.payload.len());
        bytes[offset..offset + payload_len].copy_from_slice(&self.payload[..payload_len]);
        
        bytes
    }
    
    /// Decode packet from bytes
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        if data.len() < 4 {
            return Err(anyhow::anyhow!("Invalid TS packet length"));
        }
        
        if data[0] != 0x47 {
            return Err(anyhow::anyhow!("Invalid sync byte"));
        }
        
        let transport_error_indicator = (data[1] & 0x80) != 0;
        let payload_unit_start_indicator = (data[1] & 0x40) != 0;
        let transport_priority = (data[1] & 0x20) != 0;
        let pid = ((data[1] & 0x1F) as u16) << 8 | data[2] as u16;
        
        let transport_scrambling_control = (data[3] >> 6) & 0x03;
        let adaptation_field_control = (data[3] >> 4) & 0x03;
        let continuity_counter = data[3] & 0x0F;
        
        let mut offset = 4;
        let mut adaptation_field = None;
        let mut payload = Vec::new();
        
        // Parse adaptation field
        if adaptation_field_control & 0x02 != 0 {
            if data.len() > offset {
                let af_len = data[offset] as usize;
                offset += 1;
                if offset + af_len <= data.len() {
                    adaptation_field = Some(data[offset..offset + af_len].to_vec());
                    offset += af_len;
                }
            }
        }
        
        // Parse payload
        if adaptation_field_control & 0x01 != 0 {
            if offset < data.len() {
                payload = data[offset..].to_vec();
            }
        }
        
        Ok(Self {
            sync_byte: 0x47,
            transport_error_indicator,
            payload_unit_start_indicator,
            transport_priority,
            pid,
            transport_scrambling_control,
            adaptation_field_control,
            continuity_counter,
            adaptation_field,
            payload,
        })
    }
}

/// Common PIDs
pub mod pids {
    use super::Pid;
    
    /// Program Association Table
    pub const PAT: Pid = 0x0000;
    /// Network Information Table
    pub const NIT: Pid = 0x0010;
    /// Service Description Table
    pub const SDT: Pid = 0x0011;
    /// Event Information Table
    pub const EIT: Pid = 0x0012;
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_ts_packet_creation() {
        let packet = TsPacket::new(0x0010);
        assert_eq!(packet.pid, 0x0010);
        assert_eq!(packet.sync_byte, 0x47);
    }
    
    #[test]
    fn test_ts_packet_encoding() {
        let packet = TsPacket::new(0x0010)
            .set_adaptation_field(vec![0, 1, 2, 3]);
        
        let bytes = packet.to_bytes();
        assert_eq!(bytes.len(), 188);
        assert_eq!(bytes[0], 0x47);
    }
    
    #[test]
    fn test_ts_packet_decoding() {
        let original = TsPacket::new(0x0010)
            .set_adaptation_field(vec![0, 1, 2, 3]);
        
        let bytes = original.to_bytes();
        let decoded = TsPacket::from_bytes(&bytes).unwrap();
        
        assert_eq!(decoded.pid, original.pid);
    }
}
