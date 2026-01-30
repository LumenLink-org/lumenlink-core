//! GPS Frame Structure
//!
//! Represents GPS L1 C/A subframe structure.

use anyhow::Result;

/// GPS/GNSS frame structure
pub struct GnssFrame {
    /// PRN (Pseudo-Random Noise) code number (1-32)
    pub prn: u8,
    /// Subframe number (1-5)
    pub subframe: u8,
    /// Handover Word (HOW) - 30 bits
    pub handover_word: u32,
    /// Telemetry word - 30 bits
    pub telemetry_word: u32,
    /// Data words (10 words of 30 bits each)
    pub data_words: [u32; 10],
}

impl GnssFrame {
    /// Create new GPS frame
    pub fn new(prn: u8) -> Self {
        Self {
            prn,
            subframe: 1,
            handover_word: 0,
            telemetry_word: 0,
            data_words: [0; 10],
        }
    }
    
    /// Set subframe number
    pub fn set_subframe(mut self, subframe: u8) -> Self {
        self.subframe = subframe;
        self
    }
    
    /// Set Handover Word
    pub fn set_handover_word(mut self, how: u32) -> Self {
        self.handover_word = how;
        self
    }
    
    /// Set telemetry word
    pub fn set_telemetry_word(mut self, tlm: u32) -> Self {
        self.telemetry_word = tlm;
        self
    }
    
    /// Set data word at index
    pub fn set_data_word(mut self, index: usize, word: u32) -> Self {
        if index < 10 {
            self.data_words[index] = word;
        }
        self
    }
    
    /// Encode frame to bytes
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        
        // TLM word (30 bits = 4 bytes with padding)
        bytes.extend_from_slice(&self.telemetry_word.to_be_bytes());
        
        // HOW word (30 bits)
        bytes.extend_from_slice(&self.handover_word.to_be_bytes());
        
        // Data words (10 words × 30 bits)
        for word in &self.data_words {
            bytes.extend_from_slice(&word.to_be_bytes());
        }
        
        bytes
    }
    
    /// Decode frame from bytes
    pub fn from_bytes(data: &[u8], prn: u8) -> Result<Self> {
        if data.len() < 48 {
            return Err(anyhow::anyhow!("Invalid frame length"));
        }
        
        let mut frame = Self::new(prn);
        
        // Decode TLM word
        frame.telemetry_word = u32::from_be_bytes([
            data[0], data[1], data[2], data[3]
        ]);
        
        // Decode HOW word
        frame.handover_word = u32::from_be_bytes([
            data[4], data[5], data[6], data[7]
        ]);
        
        // Decode data words
        for i in 0..10 {
            let offset = 8 + (i * 4);
            frame.data_words[i] = u32::from_be_bytes([
                data[offset],
                data[offset + 1],
                data[offset + 2],
                data[offset + 3],
            ]);
        }
        
        Ok(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_frame_creation() {
        let frame = GnssFrame::new(1);
        assert_eq!(frame.prn, 1);
        assert_eq!(frame.subframe, 1);
    }
    
    #[test]
    fn test_frame_encoding() {
        let frame = GnssFrame::new(1)
            .set_handover_word(0x12345678)
            .set_telemetry_word(0xABCDEF00);
        
        let bytes = frame.to_bytes();
        assert!(!bytes.is_empty());
    }
    
    #[test]
    fn test_frame_decoding() {
        let original = GnssFrame::new(1)
            .set_handover_word(0x12345678)
            .set_telemetry_word(0xABCDEF00);
        
        let bytes = original.to_bytes();
        let decoded = GnssFrame::from_bytes(&bytes, 1).unwrap();
        
        assert_eq!(decoded.handover_word, original.handover_word);
        assert_eq!(decoded.telemetry_word, original.telemetry_word);
    }
}
