//! SSH Configuration
//!
//! Configuration for SSH transport including authentication and obfuscation.

use anyhow::Result;
use std::net::SocketAddr;

/// SSH transport configuration
#[derive(Clone)]
pub struct SshConfig {
    /// Server address
    pub server_addr: SocketAddr,
    /// Server hostname
    pub server_name: String,
    /// Username for authentication
    pub username: String,
    /// Password for authentication (if using password auth)
    pub password: Option<String>,
    /// Private key for authentication (if using key auth)
    pub private_key: Option<Vec<u8>>,
    /// Enable obfuscation layer
    pub obfuscated: bool,
    /// Obfuscation key (XOR mask)
    pub obfuscation_key: Option<Vec<u8>>,
    /// Connection timeout in seconds
    pub connect_timeout_secs: u64,
    /// Enable connection pooling
    pub enable_pooling: bool,
    /// Maximum pool size
    pub max_pool_size: usize,
}

impl SshConfig {
    /// Create new SSH configuration
    pub fn new(server_addr: SocketAddr, server_name: String, username: String) -> Self {
        Self {
            server_addr,
            server_name,
            username,
            password: None,
            private_key: None,
            obfuscated: false,
            obfuscation_key: None,
            connect_timeout_secs: 30,
            enable_pooling: true,
            max_pool_size: 10,
        }
    }
    
    /// Enable obfuscation
    pub fn with_obfuscation(mut self, key: Vec<u8>) -> Self {
        self.obfuscated = true;
        self.obfuscation_key = Some(key);
        self
    }
    
    /// Set password authentication
    pub fn with_password(mut self, password: String) -> Self {
        self.password = Some(password);
        self
    }
    
    /// Set private key authentication
    pub fn with_private_key(mut self, key: Vec<u8>) -> Self {
        self.private_key = Some(key);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_ssh_config_creation() {
        let addr: SocketAddr = "127.0.0.1:22".parse().unwrap();
        let config = SshConfig::new(addr, "example.com".to_string(), "user".to_string());
        
        assert_eq!(config.server_name, "example.com");
        assert_eq!(config.username, "user");
        assert!(!config.obfuscated);
    }
    
    #[test]
    fn test_ssh_config_obfuscation() {
        let addr: SocketAddr = "127.0.0.1:22".parse().unwrap();
        let config = SshConfig::new(addr, "example.com".to_string(), "user".to_string())
            .with_obfuscation(vec![1, 2, 3, 4]);
        
        assert!(config.obfuscated);
        assert!(config.obfuscation_key.is_some());
    }
}
