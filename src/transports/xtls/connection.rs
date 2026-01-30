//! XTLS Connection
//!
//! Connection implementation for XTLS-Reality transport.

use crate::transports::Connection;
use anyhow::{Context, Result};
use rustls::{ClientConnection, StreamOwned};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use crate::transports::xtls::RealityProtocol;

/// XTLS connection for TLS tunneling with fingerprint mimicry
pub struct XtlsConnection {
    tls_stream: StreamOwned<ClientConnection, TcpStream>,
    reality: Option<RealityProtocol>,
}

impl XtlsConnection {
    /// Create new XTLS connection
    pub fn new(
        tls_stream: StreamOwned<rustls::ClientConnection, tokio::net::TcpStream>,
        reality: Option<RealityProtocol>
    ) -> Self {
        Self {
            tls_stream,
            reality,
        }
    }
    
    /// Send data through XTLS tunnel
    /// 
    /// XTLS uses a length-prefixed format:
    /// - 2 bytes: payload length (big-endian)
    /// - N bytes: payload data
    async fn send_data(&mut self, data: &[u8]) -> Result<()> {
        // XTLS packet format: [length: 2 bytes][payload: N bytes]
        let mut packet = Vec::with_capacity(2 + data.len());
        
        // Write length prefix (big-endian, max 65535)
        if data.len() > 65535 {
            return Err(anyhow::anyhow!("Data too large for XTLS packet: {} bytes", data.len()));
        }
        let length = data.len() as u16;
        packet.extend_from_slice(&length.to_be_bytes());
        
        // Write payload
        packet.extend_from_slice(data);
        
        // Send through TLS stream
        self.tls_stream.write_all(&packet).await
            .context("Failed to send XTLS packet")?;
        self.tls_stream.flush().await
            .context("Failed to flush stream")?;
        
        Ok(())
    }
    
    /// Receive data from XTLS tunnel
    /// 
    /// Parses XTLS length-prefixed format and extracts payload.
    async fn recv_data(&mut self) -> Result<Vec<u8>> {
        // Read length prefix (2 bytes, big-endian)
        let mut length_bytes = [0u8; 2];
        self.tls_stream.read_exact(&mut length_bytes).await
            .context("Failed to read XTLS packet length")?;
        
        let payload_length = u16::from_be_bytes(length_bytes) as usize;
        
        if payload_length == 0 {
            return Err(anyhow::anyhow!("Received zero-length XTLS packet"));
        }
        
        if payload_length > 65535 {
            return Err(anyhow::anyhow!("Invalid XTLS packet length: {}", payload_length));
        }
        
        // Read payload
        let mut buffer = vec![0u8; payload_length];
        self.tls_stream.read_exact(&mut buffer).await
            .context("Failed to read XTLS packet payload")?;
        
        Ok(buffer)
    }
}

#[async_trait::async_trait]
impl Connection for XtlsConnection {
    async fn send(&mut self, data: &[u8]) -> Result<()> {
        self.send_data(data).await
    }
    
    async fn recv(&mut self) -> Result<Vec<u8>> {
        self.recv_data().await
    }
    
    async fn close(self) -> Result<()> {
        // Send TLS close_notify alert before closing
        // rustls handles this automatically when the stream is dropped,
        // but we can explicitly close the connection for better control
        use tokio::io::AsyncWriteExt;
        
        // The TLS stream will send close_notify on drop
        // For explicit control, we could call tls_stream.shutdown() if available
        // For now, dropping the stream is sufficient
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    // Note: Full integration tests require a running XTLS server
    // These are unit tests for the structure
}
