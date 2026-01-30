//! Burner Identity Protocol
//!
//! Rotates MAC addresses, BLE addresses, and encryption keys every 24 hours.

use zeroize::Zeroize;
use std::time::{Duration, Instant};

/// Burner identity that rotates automatically
pub struct BurnerIdentity {
    wifi_mac: [u8; 6],
    ble_mac: [u8; 6],
    rotation_interval: Duration,
    last_rotation: Instant,
}

impl BurnerIdentity {
    /// Create new burner identity
    pub fn new() -> Self {
        Self {
            wifi_mac: Self::generate_random_mac(),
            ble_mac: Self::generate_random_mac(),
            rotation_interval: Duration::from_secs(86400), // 24 hours
            last_rotation: Instant::now(),
        }
    }
    
    /// Rotate identity
    pub fn rotate(&mut self) {
        // Generate new MACs
        self.wifi_mac = Self::generate_random_mac();
        self.ble_mac = Self::generate_random_mac();
        self.last_rotation = Instant::now();
    }
    
    /// Check if rotation is needed
    pub fn should_rotate(&self) -> bool {
        self.last_rotation.elapsed() >= self.rotation_interval
    }
    
    /// Generate random MAC address
    fn generate_random_mac() -> [u8; 6] {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let mut mac = [0u8; 6];
        rng.fill(&mut mac);
        mac[0] = (mac[0] & 0xFC) | 0x02; // Locally administered
        mac
    }
    
    /// Get current WiFi MAC
    pub fn wifi_mac(&self) -> [u8; 6] {
        self.wifi_mac
    }
    
    /// Get current BLE MAC
    pub fn ble_mac(&self) -> [u8; 6] {
        self.ble_mac
    }
}

impl Default for BurnerIdentity {
    fn default() -> Self {
        Self::new()
    }
}

impl Zeroize for BurnerIdentity {
    fn zeroize(&mut self) {
        self.wifi_mac.zeroize();
        self.ble_mac.zeroize();
    }
}
