//! PLC Frame Structure
//!
//! Represents PLC frames that look like legitimate smart meter data.

use anyhow::Result;

/// Frame Control field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameControl {
    /// Data frame
    Data = 0x01,
    /// Acknowledgment frame
    Ack = 0x02,
    /// Beacon frame
    Beacon = 0x03,
}

/// PLC Addressing mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlcAddressing {
    /// Unicast addressing
    Unicast = 0x01,
    /// Broadcast addressing
    Broadcast = 0x02,
    /// Multicast addressing
    Multicast = 0x03,
}

/// PLC Frame structure
pub struct PlcFrame {
    /// Frame Control
    pub frame_control: FrameControl,
    /// Addressing mode
    pub addressing: PlcAddressing,
    /// Source address (smart meter ID)
    pub source_address: u16,
    /// Destination address
    pub destination_address: u16,
    /// Payload (encoded gateway data)
    pub payload: Vec<u8>,
    /// CRC checksum
    pub crc: u16,
}

impl PlcFrame {
    /// Create new PLC frame
    pub fn new(
        frame_control: FrameControl,
        addressing: PlcAddressing,
        payload: Vec<u8>,
    ) -> Self {
        let crc = Self::calculate_crc(&payload);
        
        Self {
            frame_control,
            addressing,
            source_address: 0x0000, // Will be set to look like smart meter
            destination_address: 0xFFFF, // Broadcast
            payload,
            crc,
        }
    }
    
    /// Create frame that looks like smart meter reading
    pub fn smart_meter_reading(payload: Vec<u8>) -> Self {
        Self::new(FrameControl::Data, PlcAddressing::Broadcast, payload)
            .with_source_address(0x1234) // Fake smart meter ID
    }
    
    /// Set source address (smart meter ID)
    pub fn with_source_address(mut self, address: u16) -> Self {
        self.source_address = address;
        self.crc = Self::calculate_crc(&self.payload); // Recalculate CRC
        self
    }
    
    /// Encode frame to bytes
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        
        // Frame Control (1 byte)
        bytes.push(self.frame_control as u8);
        
        // Addressing (1 byte)
        bytes.push(self.addressing as u8);
        
        // Source Address (2 bytes)
        bytes.extend_from_slice(&self.source_address.to_be_bytes());
        
        // Destination Address (2 bytes)
        bytes.extend_from_slice(&self.destination_address.to_be_bytes());
        
        // Payload Length (2 bytes)
        bytes.extend_from_slice(&(self.payload.len() as u16).to_be_bytes());
        
        // Payload
        bytes.extend_from_slice(&self.payload);
        
        // CRC (2 bytes)
        bytes.extend_from_slice(&self.crc.to_be_bytes());
        
        bytes
    }
    
    /// Decode frame from bytes
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        if data.len() < 10 {
            return Err(anyhow::anyhow!("Invalid PLC frame length"));
        }
        
        let frame_control = match data[0] {
            0x01 => FrameControl::Data,
            0x02 => FrameControl::Ack,
            0x03 => FrameControl::Beacon,
            _ => return Err(anyhow::anyhow!("Invalid frame control")),
        };
        
        let addressing = match data[1] {
            0x01 => PlcAddressing::Unicast,
            0x02 => PlcAddressing::Broadcast,
            0x03 => PlcAddressing::Multicast,
            _ => return Err(anyhow::anyhow!("Invalid addressing mode")),
        };
        
        let source_address = u16::from_be_bytes([data[2], data[3]]);
        let destination_address = u16::from_be_bytes([data[4], data[5]]);
        let payload_len = u16::from_be_bytes([data[6], data[7]]) as usize;
        
        if data.len() < 10 + payload_len {
            return Err(anyhow::anyhow!("Invalid payload length"));
        }
        
        let payload = data[8..8 + payload_len].to_vec();
        let crc = u16::from_be_bytes([data[8 + payload_len], data[9 + payload_len]]);
        
        // Verify CRC
        let calculated_crc = Self::calculate_crc(&payload);
        if crc != calculated_crc {
            return Err(anyhow::anyhow!("CRC mismatch"));
        }
        
        Ok(Self {
            frame_control,
            addressing,
            source_address,
            destination_address,
            payload,
            crc,
        })
    }
    
    /// Calculate CRC-16 checksum
    fn calculate_crc(data: &[u8]) -> u16 {
        let mut crc: u16 = 0xFFFF;
        
        for &byte in data {
            crc ^= byte as u16;
            for _ in 0..8 {
                if crc & 0x0001 != 0 {
                    crc = (crc >> 1) ^ 0x8408;
                } else {
                    crc >>= 1;
                }
            }
        }
        
        crc ^ 0xFFFF
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_plc_frame_creation() {
        let frame = PlcFrame::smart_meter_reading(vec![1, 2, 3, 4]);
        assert_eq!(frame.frame_control, FrameControl::Data);
        assert_eq!(frame.addressing, PlcAddressing::Broadcast);
    }
    
    #[test]
    fn test_plc_frame_encoding() {
        let frame = PlcFrame::smart_meter_reading(vec![1, 2, 3, 4]);
        let bytes = frame.to_bytes();
        assert!(!bytes.is_empty());
    }
    
    #[test]
    fn test_plc_frame_decoding() {
        let original = PlcFrame::smart_meter_reading(vec![1, 2, 3, 4]);
        let bytes = original.to_bytes();
        let decoded = PlcFrame::from_bytes(&bytes).unwrap();
        
        assert_eq!(decoded.payload, original.payload);
    }
}
