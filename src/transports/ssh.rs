//! SSH and Obfuscated-SSH Transport
//!
//! Standard SSH tunneling with obfuscation layer.

mod ssh;
pub use ssh::*;

use crate::transports::{Connection, Transport, TransportPriority};
use crate::transports::ssh::{SshClient, SshConnection, SshConfig};
use anyhow::{Context, Result};
use std::net::SocketAddr;

/// SSH transport
#[derive(Clone)]
pub struct SshTransport {
    config: SshConfig,
}

impl SshTransport {
    /// Create new SSH transport
    pub fn new(server_addr: SocketAddr, server_name: String, username: String) -> Self {
        Self {
            config: SshConfig::new(server_addr, server_name, username),
        }
    }
    
    /// Create new obfuscated SSH transport
    pub fn new_obfuscated(
        server_addr: SocketAddr,
        server_name: String,
        username: String,
        obfuscation_key: Vec<u8>
    ) -> Self {
        Self {
            config: SshConfig::new(server_addr, server_name, username)
                .with_obfuscation(obfuscation_key),
        }
    }
    
    /// Create with custom configuration
    pub fn with_config(config: SshConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl Transport for SshTransport {
    fn name(&self) -> &str {
        if self.config.obfuscated {
            "Obfuscated-SSH"
        } else {
            "SSH"
        }
    }
    
    fn priority(&self) -> TransportPriority {
        TransportPriority::Fallback
    }
    
    async fn connect(&self) -> Result<Box<dyn Connection>> {
        tracing::debug!(
            "Attempting {} connection to {}:{}",
            if self.config.obfuscated { "Obfuscated-SSH" } else { "SSH" },
            self.config.server_addr,
            self.config.server_name
        );
        
        // Create SSH client
        let mut client = SshClient::new(self.config.clone());
        
        // Establish connection
        let connection = client.connect().await
            .context("Failed to establish SSH connection")?;
        
        Ok(Box::new(connection))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_ssh_transport_creation() {
        let addr: SocketAddr = "127.0.0.1:22".parse().unwrap();
        let transport = SshTransport::new(addr, "example.com".to_string(), "user".to_string());
        
        assert_eq!(transport.name(), "SSH");
        assert_eq!(transport.priority(), TransportPriority::Fallback);
    }
    
    #[tokio::test]
    async fn test_obfuscated_ssh_transport() {
        let addr: SocketAddr = "127.0.0.1:22".parse().unwrap();
        let transport = SshTransport::new_obfuscated(
            addr,
            "example.com".to_string(),
            "user".to_string(),
            vec![1, 2, 3, 4]
        );
        
        assert_eq!(transport.name(), "Obfuscated-SSH");
    }
    
    #[tokio::test]
    async fn test_ssh_transport_connect() {
        // This will fail without a server, but tests the structure
        let addr: SocketAddr = "127.0.0.1:22".parse().unwrap();
        let transport = SshTransport::new(addr, "example.com".to_string(), "user".to_string());
        
        // Connection will fail, but should not panic
        let result = transport.connect().await;
        // Expected to fail without server
        assert!(result.is_err());
    }
}
