//! Adaptation Field Manipulation
//!
//! Encodes data in MPEG-TS adaptation field stuffing bytes.

use anyhow::Result;

/// Adaptation Field structure
pub struct AdaptationField {
    /// Adaptation Field Length
    pub length: u8,
    /// Discontinuity Indicator
    pub discontinuity_indicator: bool,
    /// Random Access Indicator
    pub random_access_indicator: bool,
    /// Elementary Stream Priority Indicator
    pub elementary_stream_priority_indicator: bool,
    /// PCR flag
    pub pcr_flag: bool,
    /// OPCR flag
    pub opcr_flag: bool,
    /// Splicing Point flag
    pub splicing_point_flag: bool,
    /// Transport Private Data flag
    pub transport_private_data_flag: bool,
    /// Adaptation Field Extension flag
    pub adaptation_field_extension_flag: bool,
    /// Stuffing bytes (where we hide data)
    pub stuffing_bytes: Vec<u8>,
}

impl AdaptationField {
    /// Create new adaptation field
    pub fn new() -> Self {
        Self {
            length: 0,
            discontinuity_indicator: false,
            random_access_indicator: false,
            elementary_stream_priority_indicator: false,
            pcr_flag: false,
            opcr_flag: false,
            splicing_point_flag: false,
            transport_private_data_flag: false,
            adaptation_field_extension_flag: false,
            stuffing_bytes: Vec::new(),
        }
    }
    
    /// Create adaptation field with stuffing bytes (for steganography)
    pub fn with_stuffing(data: Vec<u8>) -> Self {
        let length = (1 + data.len()).min(183) as u8; // Max 183 bytes
        
        Self {
            length,
            stuffing_bytes: data,
            ..Self::new()
        }
    }
    
    /// Encode adaptation field to bytes
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        
        // Length byte
        bytes.push(self.length);
        
        if self.length > 0 {
            // Flags byte
            let flags = ((self.discontinuity_indicator as u8) << 7)
                | ((self.random_access_indicator as u8) << 6)
                | ((self.elementary_stream_priority_indicator as u8) << 5)
                | ((self.pcr_flag as u8) << 4)
                | ((self.opcr_flag as u8) << 3)
                | ((self.splicing_point_flag as u8) << 2)
                | ((self.transport_private_data_flag as u8) << 1)
                | (self.adaptation_field_extension_flag as u8);
            bytes.push(flags);
            
            // Stuffing bytes (where we hide gateway data)
            bytes.extend_from_slice(&self.stuffing_bytes);
        }
        
        bytes
    }
    
    /// Decode adaptation field from bytes
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        if data.is_empty() {
            return Err(anyhow::anyhow!("Empty adaptation field"));
        }
        
        let length = data[0] as usize;
        
        if length == 0 {
            return Ok(Self::new());
        }
        
        if data.len() < length + 1 {
            return Err(anyhow::anyhow!("Invalid adaptation field length"));
        }
        
        let flags = if data.len() > 1 { data[1] } else { 0 };
        
        // Extract stuffing bytes (everything after flags)
        let stuffing_bytes = if data.len() > 2 {
            data[2..].to_vec()
        } else {
            Vec::new()
        };
        
        Ok(Self {
            length: length as u8,
            discontinuity_indicator: (flags & 0x80) != 0,
            random_access_indicator: (flags & 0x40) != 0,
            elementary_stream_priority_indicator: (flags & 0x20) != 0,
            pcr_flag: (flags & 0x10) != 0,
            opcr_flag: (flags & 0x08) != 0,
            splicing_point_flag: (flags & 0x04) != 0,
            transport_private_data_flag: (flags & 0x02) != 0,
            adaptation_field_extension_flag: (flags & 0x01) != 0,
            stuffing_bytes,
        })
    }
    
    /// Extract hidden data from stuffing bytes
    pub fn extract_data(&self) -> Vec<u8> {
        self.stuffing_bytes.clone()
    }
}

impl Default for AdaptationField {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_adaptation_field_creation() {
        let af = AdaptationField::new();
        assert_eq!(af.length, 0);
    }
    
    #[test]
    fn test_adaptation_field_with_stuffing() {
        let data = vec![1, 2, 3, 4];
        let af = AdaptationField::with_stuffing(data.clone());
        assert!(!af.stuffing_bytes.is_empty());
    }
    
    #[test]
    fn test_adaptation_field_encoding() {
        let af = AdaptationField::with_stuffing(vec![1, 2, 3]);
        let bytes = af.to_bytes();
        assert!(!bytes.is_empty());
    }
    
    #[test]
    fn test_adaptation_field_decoding() {
        let original = AdaptationField::with_stuffing(vec![1, 2, 3, 4]);
        let bytes = original.to_bytes();
        let decoded = AdaptationField::from_bytes(&bytes).unwrap();
        
        assert_eq!(decoded.stuffing_bytes, original.stuffing_bytes);
    }
}
