//! Key Manager
//!
//! Manages encryption keys with automatic rotation and secure storage.

use crate::crypto::SessionKey;
use anyhow::Result;
use std::time::{Duration, Instant};

/// Key manager with automatic rotation
pub struct KeyManager {
    current_key: SessionKey,
    rotation_interval: Duration,
    last_rotation: Instant,
}

impl KeyManager {
    /// Create new key manager
    pub fn new() -> Self {
        Self {
            current_key: SessionKey::generate(),
            rotation_interval: Duration::from_secs(3600), // 1 hour
            last_rotation: Instant::now(),
        }
    }
    
    /// Generate new session key
    pub fn generate_session_key(&mut self) -> Result<SessionKey> {
        // Check if rotation needed
        if self.last_rotation.elapsed() >= self.rotation_interval {
            self.rotate_keys()?;
        }
        
        Ok(self.current_key.clone())
    }
    
    /// Rotate keys
    fn rotate_keys(&mut self) -> Result<()> {
        // Generate new key
        let old_key = std::mem::replace(&mut self.current_key, SessionKey::generate());
        
        // Zeroize old key (automatic via Drop trait)
        drop(old_key);
        
        self.last_rotation = Instant::now();
        Ok(())
    }
    
    /// Force key rotation
    pub fn force_rotation(&mut self) -> Result<()> {
        self.rotate_keys()
    }
    
    /// Get time until next rotation
    pub fn time_until_rotation(&self) -> Duration {
        self.rotation_interval.saturating_sub(self.last_rotation.elapsed())
    }
}

impl Default for KeyManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_key_manager_creation() {
        let manager = KeyManager::new();
        assert!(manager.time_until_rotation() <= Duration::from_secs(3600));
    }
    
    #[test]
    fn test_key_generation() {
        let mut manager = KeyManager::new();
        let key1 = manager.generate_session_key().unwrap();
        let key2 = manager.generate_session_key().unwrap();
        
        // Same key should be returned until rotation
        assert_eq!(key1.as_bytes(), key2.as_bytes());
    }
    
    #[test]
    fn test_force_rotation() {
        let mut manager = KeyManager::new();
        let key1 = manager.generate_session_key().unwrap();
        
        manager.force_rotation().unwrap();
        let key2 = manager.generate_session_key().unwrap();
        
        // Keys should be different after rotation
        assert_ne!(key1.as_bytes(), key2.as_bytes());
    }
}
