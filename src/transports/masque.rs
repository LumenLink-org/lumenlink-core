//! MASQUE Transport (RFC 9298)
//!
//! Implements HTTP/3 UDP tunneling to mimic Apple iCloud Private Relay.

mod masque;
pub use masque::*;

use crate::transports::{Connection, Transport, TransportPriority};
use crate::transports::masque::{MasqueClient, MasqueConnection};
use anyhow::{Context, Result};
use std::net::SocketAddr;

/// MASQUE transport implementation
#[derive(Clone)]
pub struct MasqueTransport {
    server_addr: SocketAddr,
    server_name: String,
}

impl MasqueTransport {
    /// Create new MASQUE transport
    pub fn new(server_addr: SocketAddr, server_name: String) -> Self {
        Self {
            server_addr,
            server_name,
        }
    }
}

#[async_trait::async_trait]
impl Transport for MasqueTransport {
    fn name(&self) -> &str {
        "MASQUE"
    }
    
    fn priority(&self) -> TransportPriority {
        TransportPriority::Secondary
    }
    
    async fn connect(&self) -> Result<Box<dyn Connection>> {
        tracing::debug!(
            "Attempting MASQUE connection to {}:{}",
            self.server_addr,
            self.server_name
        );
        
        // Create MASQUE client
        let client = MasqueClient::new(self.server_addr, self.server_name.clone()).await
            .context("Failed to create MASQUE client")?;
        
        // Establish connection
        let connection = client.connect().await
            .context("Failed to establish MASQUE connection")?;
        
        Ok(Box::new(connection))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_masque_transport_creation() {
        let addr: SocketAddr = "127.0.0.1:443".parse().unwrap();
        let transport = MasqueTransport::new(addr, "mask.icloud.com".to_string());
        
        assert_eq!(transport.name(), "MASQUE");
        assert_eq!(transport.priority(), TransportPriority::Secondary);
    }
    
    #[tokio::test]
    async fn test_masque_transport_connect() {
        // This will fail without a server, but tests the structure
        let addr: SocketAddr = "127.0.0.1:443".parse().unwrap();
        let transport = MasqueTransport::new(addr, "mask.icloud.com".to_string());
        
        // Connection will fail, but should not panic
        let result = transport.connect().await;
        // Expected to fail without server
        assert!(result.is_err());
    }
}
