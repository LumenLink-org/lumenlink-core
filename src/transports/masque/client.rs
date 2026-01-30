//! MASQUE Client
//!
//! Client implementation for MASQUE transport using QUIC and HTTP/3.

use crate::transports::masque::{MasqueConnection, MasqueConfig};
use anyhow::{Context, Result};
use quinn::{ClientConfig, Endpoint, NewConnection};
use std::net::SocketAddr;
use std::sync::Arc;

/// MASQUE client for establishing HTTP/3 connections
pub struct MasqueClient {
    endpoint: Endpoint,
    server_addr: SocketAddr,
    server_name: String,
    config: MasqueConfig,
}

impl MasqueClient {
    /// Create new MASQUE client
    pub async fn new(server_addr: SocketAddr, server_name: String) -> Result<Self> {
        let config = MasqueConfig::icloud_mimic(server_name.clone())?;
        
        // Create QUIC endpoint
        let mut endpoint = Endpoint::client("[::]:0".parse()?)?;
        
        // Configure endpoint with custom TLS config
        // Note: quinn uses its own config format, we'll need to convert
        let quinn_config = Self::create_quinn_config(&config)?;
        endpoint.set_default_client_config(quinn_config);
        
        Ok(Self {
            endpoint,
            server_addr,
            server_name,
            config,
        })
    }
    
    /// Connect to MASQUE server and establish UDP tunnel
    pub async fn connect(&self) -> Result<MasqueConnection> {
        tracing::debug!(
            "Connecting to MASQUE server {} at {}",
            self.server_name,
            self.server_addr
        );
        
        // Establish QUIC connection
        let connection = self.endpoint
            .connect(self.server_addr, &self.server_name)?
            .await
            .context("Failed to establish QUIC connection")?;
        
        tracing::info!("QUIC connection established to {}", self.server_name);
        
        // Create MASQUE connection
        // HTTP/3 client will be initialized in the connection
        Ok(MasqueConnection::new(connection))
    }
    
    /// Create Quinn client configuration from MASQUE config
    fn create_quinn_config(masque_config: &MasqueConfig) -> Result<ClientConfig> {
        // TODO: Convert rustls config to quinn config
        // Quinn has its own TLS configuration format
        // For now, use default quinn config
        
        // Create a basic quinn client config
        // In production, this should match iCloud fingerprint exactly
        let crypto = rustls::ClientConfig::builder()
            .with_safe_defaults()
            .with_root_certificates(rustls::RootCertStore::empty())
            .with_no_client_auth();
        
        let mut config = quinn::ClientConfig::new(Arc::new(crypto));
        
        // Configure transport parameters
        let mut transport = quinn::TransportConfig::default();
        transport.max_idle_timeout(Some(
            std::time::Duration::from_secs(masque_config.idle_timeout_secs)
                .try_into()
                .context("Invalid timeout duration")?
        ));
        transport.initial_max_streams_bidi(masque_config.max_streams);
        config.transport = Arc::new(transport);
        
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_masque_client_creation() {
        let addr: SocketAddr = "127.0.0.1:443".parse().unwrap();
        let client = MasqueClient::new(addr, "mask.icloud.com".to_string()).await;
        
        // Should create client (connection will fail without server)
        assert!(client.is_ok());
    }
}
