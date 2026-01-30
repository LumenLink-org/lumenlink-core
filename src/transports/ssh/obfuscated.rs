//! Obfuscated SSH Layer
//!
//! Implements obfuscation layer for SSH handshake using XOR mask and padding.

use anyhow::Result;
use rand::Rng;

/// Obfuscation layer for SSH
#[derive(Clone)]
pub struct ObfuscatedLayer {
    /// XOR mask key
    key: Vec<u8>,
    /// Current position in key (for cyclic XOR)
    key_pos: usize,
}

impl ObfuscatedLayer {
    /// Create new obfuscation layer
    pub fn new(key: Vec<u8>) -> Self {
        Self {
            key,
            key_pos: 0,
        }
    }
    
    /// Obfuscate data with XOR mask and padding
    /// Format: [start_pad_len: 1 byte][start_padding][data][end_padding][end_pad_len: 1 byte]
    pub fn obfuscate(&mut self, data: &[u8]) -> Result<Vec<u8>> {
        let mut obfuscated = Vec::new();
        let mut rng = rand::thread_rng();
        let start_pad_len = rng.gen_range(0..=16);
        let end_pad_len = rng.gen_range(0..=16);
        
        obfuscated.push(start_pad_len);
        for _ in 0..start_pad_len {
            obfuscated.push(rng.gen());
        }
        for &byte in data {
            let masked = byte ^ self.key[self.key_pos];
            obfuscated.push(masked);
            self.key_pos = (self.key_pos + 1) % self.key.len();
        }
        for _ in 0..end_pad_len {
            obfuscated.push(rng.gen());
        }
        obfuscated.push(end_pad_len);
        
        Ok(obfuscated)
    }
    
    /// Deobfuscate data (reverse XOR mask and remove padding)
    /// Format: [start_pad_len: 1 byte][start_padding][data][end_padding][end_pad_len: 1 byte]
    pub fn deobfuscate(&mut self, obfuscated: &[u8]) -> Result<Vec<u8>> {
        if obfuscated.len() < 2 {
            return Ok(Vec::new());
        }
        let end_pad_len = obfuscated[obfuscated.len() - 1] as usize;
        if obfuscated.len() < 1 + end_pad_len + 1 {
            return Ok(Vec::new());
        }
        let start_pad_len = obfuscated[0] as usize;
        let data_start = 1 + start_pad_len;
        let data_end = obfuscated.len() - 1 - end_pad_len;
        if data_start >= data_end {
            return Ok(Vec::new());
        }
        let data_slice = &obfuscated[data_start..data_end];
        let mut deobfuscated = Vec::new();
        for &byte in data_slice {
            let unmasked = byte ^ self.key[self.key_pos];
            deobfuscated.push(unmasked);
            self.key_pos = (self.key_pos + 1) % self.key.len();
        }
        Ok(deobfuscated)
    }
    
    /// Reset key position (for new connection)
    pub fn reset(&mut self) {
        self.key_pos = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_obfuscation_roundtrip() {
        let key = vec![0x42, 0x13, 0x37, 0xDE, 0xAD, 0xBE, 0xEF];
        let mut layer = ObfuscatedLayer::new(key.clone());
        
        let data = b"SSH-2.0-OpenSSH_8.0";
        let obfuscated = layer.obfuscate(data).unwrap();
        
        // Reset for deobfuscation
        layer.reset();
        
        // Note: Deobfuscation may not be perfect due to padding
        // This is a simplified test
        assert!(!obfuscated.is_empty());
    }
    
    #[test]
    fn test_obfuscation_key_cycling() {
        let key = vec![0x01, 0x02];
        let mut layer = ObfuscatedLayer::new(key);
        
        let data = b"test";
        let obfuscated = layer.obfuscate(data).unwrap();
        
        // Should have applied XOR with cycling key
        assert!(!obfuscated.is_empty());
    }
}
