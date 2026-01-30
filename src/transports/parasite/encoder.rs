//! Header Encoder/Decoder
//!
//! Encodes and decodes data in HTTP headers (ETag, If-None-Match).

use anyhow::{Context, Result};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

/// Header encoder for Parasite protocol
pub struct HeaderEncoder;

impl HeaderEncoder {
    /// Encode data for If-None-Match header
    pub fn encode(data: &[u8]) -> String {
        URL_SAFE_NO_PAD.encode(data)
    }
    
    /// Decode data from ETag header
    pub fn decode(encoded: &str) -> Result<Vec<u8>> {
        URL_SAFE_NO_PAD.decode(encoded)
            .context("Failed to decode base64 data")
    }
    
    /// Validate header value length (HTTP headers have size limits)
    pub fn validate_length(encoded: &str) -> Result<()> {
        // HTTP header values are typically limited to 8KB
        // But we'll be more conservative for ETag/If-None-Match
        const MAX_HEADER_LENGTH: usize = 4096;
        
        if encoded.len() > MAX_HEADER_LENGTH {
            return Err(anyhow::anyhow!(
                "Encoded data too long: {} bytes (max: {})",
                encoded.len(),
                MAX_HEADER_LENGTH
            ));
        }
        
        Ok(())
    }
    
    /// Split large data into chunks for multiple requests
    pub fn chunk_data(data: &[u8], chunk_size: usize) -> Vec<Vec<u8>> {
        data.chunks(chunk_size)
            .map(|chunk| chunk.to_vec())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_encode_decode() {
        let data = b"test data";
        let encoded = HeaderEncoder::encode(data);
        let decoded = HeaderEncoder::decode(&encoded).unwrap();
        
        assert_eq!(data, decoded.as_slice());
    }
    
    #[test]
    fn test_validate_length() {
        let short = "a".repeat(100);
        assert!(HeaderEncoder::validate_length(&short).is_ok());
        
        let long = "a".repeat(5000);
        assert!(HeaderEncoder::validate_length(&long).is_err());
    }
    
    #[test]
    fn test_chunk_data() {
        let data = b"1234567890";
        let chunks = HeaderEncoder::chunk_data(data, 3);
        
        assert_eq!(chunks.len(), 4);
        assert_eq!(chunks[0], b"123");
        assert_eq!(chunks[3], b"0");
    }
}
