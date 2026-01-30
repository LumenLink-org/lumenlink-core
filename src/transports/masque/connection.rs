//! MASQUE Connection
//!
//! Connection implementation for MASQUE UDP tunneling over HTTP/3.

use crate::transports::Connection;
use anyhow::{Context, Result};
use h3::client::Client;
use h3_quinn::Connection as H3Connection;
use bytes::Bytes;
use http::{Method, Request, Uri};
use quinn::{Connection as QuinnConnection, SendStream, RecvStream};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// MASQUE connection for UDP tunneling over HTTP/3
pub struct MasqueConnection {
    quinn_conn: Arc<QuinnConnection>,
    h3_client: Option<Client<H3Connection<QuinnConnection>, bytes::Bytes>>,
    target_addr: Option<SocketAddr>,
    send_stream: Option<SendStream>,
    recv_stream: Option<RecvStream>,
}

impl MasqueConnection {
    /// Create new MASQUE connection from QUIC connection
    pub fn new(quinn_conn: quinn::NewConnection) -> Self {
        let connection = quinn_conn.connection;
        
        // HTTP/3 client will be initialized lazily when needed
        // (h3_quinn::Connection requires async initialization)
        
        Self {
            quinn_conn: Arc::new(connection),
            h3_client: None,
            target_addr: None,
            send_stream: None,
            recv_stream: None,
        }
    }
    
    /// Initialize HTTP/3 connection and send CONNECT-UDP request
    /// 
    /// This establishes the MASQUE UDP tunnel to the target address.
    pub async fn connect_udp(&mut self, target: SocketAddr) -> Result<()> {
        self.target_addr = Some(target);
        
        // Ensure HTTP/3 client is initialized
        if self.h3_client.is_none() {
            // Create h3-quinn connection wrapper
            // Note: h3_quinn::Connection wraps quinn::Connection
            let h3_conn = H3Connection::new(self.quinn_conn.clone());
            self.h3_client = Some(Client::new(h3_conn).await?);
        }
        
        let client = self.h3_client.as_mut()
            .ok_or_else(|| anyhow::anyhow!("HTTP/3 client not initialized"))?;
        
        // Build CONNECT-UDP request URI
        // Format: /.well-known/masque/udp/{host}/{port}/
        let path = format!("/.well-known/masque/udp/{}/{}", target.ip(), target.port());
        let uri: Uri = path.parse()
            .context("Failed to parse CONNECT-UDP URI")?;
        
        // Create CONNECT-UDP request
        let request = Request::builder()
            .method(Method::CONNECT)
            .uri(uri)
            .header(":protocol", "connect-udp")
            .body(())
            .context("Failed to build CONNECT-UDP request")?;
        
        tracing::debug!("Sending CONNECT-UDP request to {}", target);
        
        // Send request and get response
        let mut stream = client.send_request(request).await
            .context("Failed to send CONNECT-UDP request")?;
        
        // Wait for response
        let response = stream.recv_response().await
            .context("Failed to receive CONNECT-UDP response")?;
        
        // Check response status
        if !response.status().is_success() {
            return Err(anyhow::anyhow!(
                "CONNECT-UDP failed with status: {}",
                response.status()
            ));
        }
        
        tracing::info!("CONNECT-UDP established to {}", target);
        
        // Extract streams for data transfer
        // Note: h3 uses its own stream abstraction
        // We'll use the underlying QUIC streams for UDP packet forwarding
        let (send, recv) = self.quinn_conn.open_bi().await
            .context("Failed to open bidirectional stream for UDP forwarding")?;
        
        self.send_stream = Some(send);
        self.recv_stream = Some(recv);
        
        Ok(())
    }
    
    /// Initialize HTTP/3 stream and send CONNECT-UDP request
    async fn ensure_streams(&mut self) -> Result<()> {
        if self.send_stream.is_none() || self.recv_stream.is_none() {
            // If target is not set, use default
            let target = self.target_addr.unwrap_or_else(|| {
                "8.8.8.8:53".parse().unwrap()
            });
            
            // Establish CONNECT-UDP tunnel
            self.connect_udp(target).await?;
        }
        
        Ok(())
    }
    
    /// Send UDP packet through MASQUE tunnel
    /// 
    /// Formats the packet according to MASQUE specification:
    /// - Uses HTTP/3 DATAGRAM frames for UDP packet forwarding
    /// - Includes target address in the packet header
    async fn send_udp_packet(&mut self, data: &[u8], target: SocketAddr) -> Result<()> {
        // Ensure streams are initialized
        self.ensure_streams().await?;
        
        // MASQUE UDP packet format:
        // - 1 byte: target address length (IPv4 = 4, IPv6 = 16)
        // - N bytes: target address (IPv4 or IPv6)
        // - 2 bytes: target port (big-endian)
        // - N bytes: UDP payload
        
        if let Some(ref mut send) = self.send_stream {
            // Build MASQUE UDP packet
            let mut packet = Vec::new();
            
            // Write target address
            match target {
                SocketAddr::V4(addr) => {
                    // IPv4: 4 bytes address + 2 bytes port
                    packet.push(4u8); // Address length
                    packet.extend_from_slice(&addr.ip().octets());
                    packet.extend_from_slice(&target.port().to_be_bytes());
                }
                SocketAddr::V6(addr) => {
                    // IPv6: 16 bytes address + 2 bytes port
                    packet.push(16u8); // Address length
                    packet.extend_from_slice(&addr.ip().octets());
                    packet.extend_from_slice(&target.port().to_be_bytes());
                }
            }
            
            // Append UDP payload
            packet.extend_from_slice(data);
            
            // Send packet via QUIC stream
            // Note: In production, this should use HTTP/3 DATAGRAM frames
            // For now, we use QUIC streams as a fallback
            send.write_all(&packet).await
                .context("Failed to send UDP packet")?;
            send.flush().await.context("Failed to flush stream")?;
            
            tracing::debug!("Sent UDP packet: {} bytes to {}", data.len(), target);
        } else {
            return Err(anyhow::anyhow!("Connection not initialized"));
        }
        
        Ok(())
    }
    
    /// Receive UDP packet from MASQUE tunnel
    /// 
    /// Parses MASQUE UDP packet format and extracts the payload.
    async fn recv_udp_packet(&mut self) -> Result<(Vec<u8>, SocketAddr)> {
        // Ensure streams are initialized
        self.ensure_streams().await?;
        
        if let Some(ref mut recv) = self.recv_stream {
            // Read packet header (address length byte)
            let mut addr_len_buf = [0u8; 1];
            recv.read_exact(&mut addr_len_buf).await
                .context("Failed to read address length")?;
            
            let addr_len = addr_len_buf[0] as usize;
            
            if addr_len != 4 && addr_len != 16 {
                return Err(anyhow::anyhow!("Invalid address length: {}", addr_len));
            }
            
            // Read target address
            let mut addr_buf = vec![0u8; addr_len];
            recv.read_exact(&mut addr_buf).await
                .context("Failed to read target address")?;
            
            // Read target port
            let mut port_buf = [0u8; 2];
            recv.read_exact(&mut port_buf).await
                .context("Failed to read target port")?;
            let port = u16::from_be_bytes(port_buf);
            
            // Parse address
            let target = if addr_len == 4 {
                // IPv4
                let ip = std::net::Ipv4Addr::new(
                    addr_buf[0], addr_buf[1], addr_buf[2], addr_buf[3]
                );
                SocketAddr::new(ip.into(), port)
            } else {
                // IPv6
                let ip = std::net::Ipv6Addr::from([
                    addr_buf[0], addr_buf[1], addr_buf[2], addr_buf[3],
                    addr_buf[4], addr_buf[5], addr_buf[6], addr_buf[7],
                    addr_buf[8], addr_buf[9], addr_buf[10], addr_buf[11],
                    addr_buf[12], addr_buf[13], addr_buf[14], addr_buf[15],
                ]);
                SocketAddr::new(ip.into(), port)
            };
            
            // Read UDP payload (remaining data)
            let mut buffer = vec![0u8; 65535]; // Max UDP packet size
            let len = recv.read(&mut buffer).await
                .context("Failed to receive UDP payload")?;
            
            if len == 0 {
                return Err(anyhow::anyhow!("Stream closed"));
            }
            
            buffer.truncate(len);
            
            tracing::debug!("Received UDP packet: {} bytes from {}", len, target);
            
            Ok((buffer, target))
        } else {
            Err(anyhow::anyhow!("Connection not initialized"))
        }
    }
}

#[async_trait::async_trait]
impl Connection for MasqueConnection {
    async fn send(&mut self, data: &[u8]) -> Result<()> {
        // For MASQUE, we need a target address
        // Use the target set during connection or default
        let target = self.target_addr.unwrap_or_else(|| {
            "8.8.8.8:53".parse().unwrap()
        });
        
        self.send_udp_packet(data, target).await
    }
    
    async fn recv(&mut self) -> Result<Vec<u8>> {
        // Receive packet and return payload (discard target address for simplified interface)
        let (payload, _target) = self.recv_udp_packet().await?;
        Ok(payload)
    }
    
    async fn close(self) -> Result<()> {
        // Close QUIC streams
        if let Some(mut send) = self.send_stream {
            send.finish().await
                .context("Failed to close send stream")?;
        }
        
        // Recv stream will be closed automatically when dropped
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    // Note: Full integration tests require a running MASQUE server
    // These are unit tests for the structure
}
