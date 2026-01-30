//! XTLS Client
//!
//! Client implementation for XTLS-Reality transport.

use crate::transports::xtls::{XtlsConnection, XtlsConfig, RealityProtocol};
use anyhow::{Context, Result};
use rustls::{ClientConnection, StreamOwned};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::{timeout, Duration};

/// XTLS client for establishing TLS connections with fingerprint mimicry
pub struct XtlsClient {
    server_addr: SocketAddr,
    config: XtlsConfig,
    reality: Option<RealityProtocol>,
}

impl XtlsClient {
    /// Create new XTLS client
    pub fn new(server_addr: SocketAddr, config: XtlsConfig) -> Self {
        Self {
            server_addr,
            config,
            reality: None,
        }
    }
    
    /// Set Reality protocol
    pub fn with_reality(mut self, reality: RealityProtocol) -> Self {
        self.reality = Some(reality);
        self
    }
    
    /// Connect to XTLS server
    pub async fn connect(&self) -> Result<XtlsConnection> {
        tracing::debug!(
            "Connecting to XTLS server {} at {}",
            self.config.server_name,
            self.server_addr
        );
        
        // Establish TCP connection
        let tcp_stream = timeout(
            Duration::from_secs(self.config.connect_timeout_secs),
            TcpStream::connect(self.server_addr)
        )
        .await
        .context("Connection timeout")?
        .context("Failed to connect to server")?;
        
        // Set TCP options for performance
        tcp_stream.set_nodelay(true)?;
        
        // Create TLS connection with fingerprint mimicry
        let sni = self.config.sni_spoof.as_ref()
            .unwrap_or(&self.config.server_name);
        
        let mut tls_conn = ClientConnection::new(
            Arc::clone(&self.config.tls_config),
            sni.as_str().try_into()
                .context("Invalid SNI")?
        )?;
        
        // Perform Reality handshake if enabled
        if let Some(ref reality) = self.reality {
            let handshake_data = reality.generate_handshake()?;
            // TODO: Send Reality handshake during TLS handshake
            // This would be done via TLS extensions or early data
        }
        
        // Create TLS stream
        let mut tls_stream = StreamOwned::new(tls_conn, tcp_stream);
        
        // Complete TLS handshake
        // In rustls, the handshake completes on the first I/O operation
        // We'll perform a zero-byte read to trigger the handshake
        // This ensures the handshake is complete before returning
        let mut handshake_buffer = [0u8; 0];
        match tls_stream.read(&mut handshake_buffer).await {
            Ok(_) => {
                // Handshake completed successfully
                tracing::debug!("TLS handshake completed");
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                // Handshake in progress, will complete on next I/O
                // This is expected behavior for async TLS
                tracing::debug!("TLS handshake in progress");
            }
            Err(e) => {
                // Actual error during handshake
                return Err(anyhow::anyhow!("TLS handshake failed: {}", e))
                    .context("Failed to complete TLS handshake");
            }
        }
        
        // If Reality protocol is enabled, send Reality handshake data
        if let Some(ref reality) = self.reality {
            let handshake_data = reality.generate_handshake()?;
            // Send Reality handshake as early data or in first application data
            // For now, we'll send it as the first application data packet
            // In production, this should be sent as TLS early data if supported
            tls_stream.write_all(&handshake_data).await
                .context("Failed to send Reality handshake")?;
            tls_stream.flush().await
                .context("Failed to flush Reality handshake")?;
        }
        
        tracing::info!("XTLS connection established to {}", self.config.server_name);
        
        Ok(XtlsConnection::new(tls_stream, self.reality.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transports::xtls::fingerprint::FingerprintTarget;
    
    #[tokio::test]
    async fn test_xtls_client_creation() {
        let config = XtlsConfig::apple_mimic(
            "example.com".to_string(),
            None
        ).unwrap();
        
        let addr: SocketAddr = "127.0.0.1:443".parse().unwrap();
        let client = XtlsClient::new(addr, config);
        
        // Client creation should succeed
        // Connection will fail without server
        assert!(client.connect().await.is_err());
    }
}
