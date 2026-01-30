//! Cryptography Module
//!
//! Hybrid Post-Quantum cryptography:
//! - X25519 (Classical) + Kyber768 (Post-Quantum)
//! - Dilithium3 for signatures
//! - Argon2id for key derivation
//! - Secure key management

pub mod hybrid;
pub mod key_manager;

pub use hybrid::HybridKeyExchange;
pub use key_manager::KeyManager;

use zeroize::Zeroize;
use ring::aead::{self, Aead, BoundKey, Nonce, NonceSequence, UnboundKey, AES_256_GCM, OpeningKey, SealingKey};
use ring::error::Unspecified;
use ring::rand::{SecureRandom, SystemRandom};

/// Session key for encryption (AES-256-GCM)
#[derive(Clone, Zeroize)]
#[zeroize(drop)]
pub struct SessionKey {
    key: [u8; 32],
}

impl SessionKey {
    /// Create new session key
    pub fn new(key: [u8; 32]) -> Self {
        Self { key }
    }
    
    /// Generate random session key
    pub fn generate() -> Self {
        let rng = SystemRandom::new();
        let mut key = [0u8; 32];
        rng.fill(&mut key).expect("Failed to generate random key");
        Self { key }
    }
    
    /// Encrypt data using AES-256-GCM with a random 96-bit nonce
    pub fn encrypt(&self, data: &[u8]) -> Result<Vec<u8>, anyhow::Error> {
        let rng = SystemRandom::new();
        let mut nonce_bytes = [0u8; 12];
        rng.fill(&mut nonce_bytes).map_err(|_| anyhow::anyhow!("Failed to generate nonce"))?;
        
        let unbound_key = UnboundKey::new(&AES_256_GCM, &self.key)
            .map_err(|_| anyhow::anyhow!("Failed to create unbound key"))?;
        let sealing_key = SealingKey::new(unbound_key, OneNonceSequence(nonce_bytes));
        
        let mut in_out = data.to_vec();
        let tag = sealing_key.seal_in_place_append_tag(aead::Aad::empty(), &mut in_out)
            .map_err(|_| anyhow::anyhow!("Encryption failed"))?;
        
        // Result format: [nonce (12 bytes)][ciphertext][tag (16 bytes)]
        let mut result = Vec::with_capacity(12 + in_out.len() + tag.as_ref().len());
        result.extend_from_slice(&nonce_bytes);
        result.extend_from_slice(&in_out);
        // Tag is already appended by seal_in_place_append_tag if using sealing_key directly, 
        // but SealingKey::seal_in_place_append_tag handles the buffer.
        
        Ok(result)
    }
    
    /// Decrypt data using AES-256-GCM
    pub fn decrypt(&self, encrypted: &[u8]) -> Result<Vec<u8>, anyhow::Error> {
        if encrypted.len() < 12 + 16 {
            return Err(anyhow::anyhow!("Ciphertext too short"));
        }
        
        let (nonce_bytes, ciphertext_with_tag) = encrypted.split_at(12);
        let mut nonce_fixed = [0u8; 12];
        nonce_fixed.copy_from_slice(nonce_bytes);
        
        let unbound_key = UnboundKey::new(&AES_256_GCM, &self.key)
            .map_err(|_| anyhow::anyhow!("Failed to create unbound key"))?;
        let opening_key = OpeningKey::new(unbound_key, OneNonceSequence(nonce_fixed));
        
        let mut in_out = ciphertext_with_tag.to_vec();
        let decrypted_data = opening_key.open_in_place(aead::Aad::empty(), &mut in_out)
            .map_err(|_| anyhow::anyhow!("Decryption failed (authentication error)"))?;
        
        Ok(decrypted_data.to_vec())
    }
    
    /// Get key bytes (for testing only)
    #[cfg(test)]
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.key
    }
}

/// A nonce sequence that returns a single nonce and then panics.
/// Used for one-shot encryption/decryption where we manage the nonce externally.
struct OneNonceSequence([u8; 12]);

impl NonceSequence for OneNonceSequence {
    fn advance(&mut self) -> Result<Nonce, Unspecified> {
        Ok(Nonce::assume_unique_for_key(self.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_session_key_generation() {
        let key1 = SessionKey::generate();
        let key2 = SessionKey::generate();
        
        // Keys should be different
        assert_ne!(key1.as_bytes(), key2.as_bytes());
    }
    
    #[test]
    fn test_session_key_encrypt_decrypt() {
        let key = SessionKey::generate();
        let data = b"test data";
        
        let encrypted = key.encrypt(data).unwrap();
        let decrypted = key.decrypt(&encrypted).unwrap();
        
        assert_eq!(data, decrypted.as_slice());
    }
}
