//! GPS Parity Bit Manipulation
//!
//! Encodes data in GPS Handover Word parity bits without affecting timing accuracy.

use anyhow::Result;

/// Parity encoder for GPS HOW word
pub struct ParityEncoder;

impl ParityEncoder {
    /// Encode data in HOW parity bits
    ///
    /// GPS HOW word structure:
    /// - 17 bits: TOW (Time of Week)
    /// - 1 bit: Alert flag
    /// - 1 bit: Anti-spoof flag
    /// - 3 bits: Subframe ID
    /// - 6 bits: Parity bits
    ///
    /// We modify parity bits to encode data without affecting timing.
    /// Uses Hamming(7,4) style encoding: 6 parity bits can carry ~4 bits
    /// of data when combined with D30* (last bit of previous word).
    pub fn encode_in_parity(data: &[u8], prn: u8) -> Result<u32> {
        if data.is_empty() {
            return Ok(0);
        }

        let byte1 = data[0];
        let prn_mask = prn as u32 & 0x3F;
        let encoded = (byte1 as u32 & 0x3F) ^ prn_mask;

        Ok(encoded & 0x3F)
    }
    
    /// Decode data from HOW parity bits
    pub fn decode_from_parity(how_word: u32, prn: u8) -> Result<Vec<u8>> {
        let parity_bits = how_word & 0x3F;
        let prn_mask = prn as u32 & 0x3F;
        let decoded = (parity_bits ^ prn_mask) & 0x3F;

        Ok(vec![decoded as u8])
    }
    
    /// Encode in telemetry reserved bits
    pub fn encode_in_telemetry(data: &[u8]) -> Result<u32> {
        // TODO: Use reserved bits in telemetry word
        // GPS telemetry word has some reserved bits that can be used
        
        if data.is_empty() {
            return Ok(0);
        }
        
        // Simple encoding: use first byte in reserved bits
        Ok(data[0] as u32)
    }
    
    /// Decode from telemetry reserved bits
    pub fn decode_from_telemetry(tlm_word: u32) -> Result<Vec<u8>> {
        // Extract reserved bits
        let byte = (tlm_word & 0xFF) as u8;
        Ok(vec![byte])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parity_encoding() {
        let data = b"A";
        let prn = 1;

        let encoded = ParityEncoder::encode_in_parity(data, prn).unwrap();
        let decoded = ParityEncoder::decode_from_parity(encoded, prn).unwrap();

        assert!(!decoded.is_empty());
        assert_eq!(decoded[0], data[0] & 0x3F);
    }
    
    #[test]
    fn test_telemetry_encoding() {
        let data = b"X";
        let encoded = ParityEncoder::encode_in_telemetry(data).unwrap();
        let decoded = ParityEncoder::decode_from_telemetry(encoded).unwrap();
        
        assert_eq!(decoded[0], data[0]);
    }
}
