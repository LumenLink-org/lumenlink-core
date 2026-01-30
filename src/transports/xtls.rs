//! XTLS-Reality Transport
//!
//! Implements XTLS with Reality protocol to mimic Apple/Microsoft TLS fingerprints.

mod xtls;
pub use xtls::*;

use crate::transports::{Connection, Transport, TransportPriority};
use crate::transports::xtls::{XtlsClient, XtlsConnection, XtlsConfig};
use anyhow::{Context, Result};
use std::net::SocketAddr;

/// XTLS-Reality transport
#[derive(Clone)]
pub struct XtlsTransport {
    server_addr: SocketAddr,
    server_name: String,
    fingerprint_target: crate::transports::xtls::fingerprint::FingerprintTarget,
}

impl XtlsTransport {
    /// Create new XTLS transport with Apple fingerprint
    pub fn new_apple(server_addr: SocketAddr, server_name: String) -> Self {
        Self {
            server_addr,
            server_name,
            fingerprint_target: crate::transports::xtls::fingerprint::FingerprintTarget::Apple,
        }
    }
    
    /// Create new XTLS transport with Microsoft fingerprint
    pub fn new_microsoft(server_addr: SocketAddr, server_name: String) -> Self {
        Self {
            server_addr,
            server_name,
            fingerprint_target: crate::transports::xtls::fingerprint::FingerprintTarget::Microsoft,
        }
    }
    
    /// Create new XTLS transport (defaults to Apple)
    pub fn new(server_addr: SocketAddr, server_name: String) -> Self {
        Self::new_apple(server_addr, server_name)
    }
}

#[async_trait::async_trait]
impl Transport for XtlsTransport {
    fn name(&self) -> &str {
        "XTLS-Reality"
    }
    
    fn priority(&self) -> TransportPriority {
        TransportPriority::Primary
    }
    
    async fn connect(&self) -> Result<Box<dyn Connection>> {
        tracing::debug!(
            "Attempting XTLS-Reality connection to {}:{}",
            self.server_addr,
            self.server_name
        );
        
        // Create configuration based on fingerprint target
        let config = match self.fingerprint_target {
            crate::transports::xtls::fingerprint::FingerprintTarget::Apple => {
                XtlsConfig::apple_mimic(self.server_name.clone(), None)?
            }
            crate::transports::xtls::fingerprint::FingerprintTarget::Microsoft => {
                XtlsConfig::microsoft_mimic(self.server_name.clone(), None)?
            }
        };
        
        // Create XTLS client
        let client = XtlsClient::new(self.server_addr, config);
        
        // Establish connection
        let connection = client.connect().await
            .context("Failed to establish XTLS connection")?;
        
        Ok(Box::new(connection))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_xtls_transport_creation() {
        let addr: SocketAddr = "127.0.0.1:443".parse().unwrap();
        let transport = XtlsTransport::new(addr, "example.com".to_string());
        
        assert_eq!(transport.name(), "XTLS-Reality");
        assert_eq!(transport.priority(), TransportPriority::Primary);
    }
    
    #[tokio::test]
    async fn test_xtls_transport_connect() {
        // This will fail without a server, but tests the structure
        let addr: SocketAddr = "127.0.0.1:443".parse().unwrap();
        let transport = XtlsTransport::new(addr, "example.com".to_string());
        
        // Connection will fail, but should not panic
        let result = transport.connect().await;
        // Expected to fail without server
        assert!(result.is_err());
    }
}
