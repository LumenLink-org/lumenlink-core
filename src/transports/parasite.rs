//! Parasite Protocol
//!
//! HTTP header smuggling to hide encrypted data in CDN requests.

mod parasite;
pub use parasite::*;

use crate::transports::{Connection, Transport, TransportPriority};
use crate::transports::parasite::{ParasiteClient, ParasiteConnection, ParasiteConfig};
use anyhow::{Context, Result};

/// Parasite transport
#[derive(Clone)]
pub struct ParasiteTransport {
    config: ParasiteConfig,
}

impl ParasiteTransport {
    /// Create new Parasite transport with default configuration
    pub fn new() -> Self {
        Self {
            config: ParasiteConfig::default(),
        }
    }
    
    /// Create new Parasite transport with custom reflector URLs
    pub fn with_reflectors(reflector_urls: Vec<String>) -> Self {
        Self {
            config: ParasiteConfig::with_reflectors(reflector_urls),
        }
    }
    
    /// Create new Parasite transport with custom configuration
    pub fn with_config(config: ParasiteConfig) -> Self {
        Self { config }
    }
}

impl Default for ParasiteTransport {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl Transport for ParasiteTransport {
    fn name(&self) -> &str {
        "Parasite"
    }
    
    fn priority(&self) -> TransportPriority {
        TransportPriority::Fallback
    }
    
    async fn connect(&self) -> Result<Box<dyn Connection>> {
        tracing::debug!(
            "Attempting Parasite connection via {} reflectors",
            self.config.reflector_urls.len()
        );
        
        // Create Parasite client
        let client = ParasiteClient::new(self.config.clone())
            .context("Failed to create Parasite client")?;
        
        // Create connection
        let connection = ParasiteConnection::new(client);
        
        Ok(Box::new(connection))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_parasite_transport_creation() {
        let transport = ParasiteTransport::new();
        
        assert_eq!(transport.name(), "Parasite");
        assert_eq!(transport.priority(), TransportPriority::Fallback);
    }
    
    #[tokio::test]
    async fn test_parasite_transport_with_reflectors() {
        let transport = ParasiteTransport::with_reflectors(vec![
            "https://cdn.example.com".to_string(),
        ]);
        
        assert_eq!(transport.name(), "Parasite");
    }
    
    #[tokio::test]
    async fn test_parasite_transport_connect() {
        let transport = ParasiteTransport::new();
        
        // Connection should succeed (creates client)
        let result = transport.connect().await;
        assert!(result.is_ok());
    }
}
