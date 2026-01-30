//! Parasite Connection
//!
//! Connection implementation for Parasite transport.

use crate::transports::Connection;
use crate::transports::parasite::{ParasiteClient, HeaderEncoder, ParasiteConfig};
use anyhow::{Context, Result};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{Duration, Instant};
use std::time::SystemTime;

/// Parasite connection for HTTP header smuggling
pub struct ParasiteConnection {
    client: Arc<Mutex<ParasiteClient>>,
    config: ParasiteConfig,
    send_buffer: Vec<u8>,
    recv_buffer: Vec<u8>,
    last_send_time: Instant,
    batch_timeout: Duration,
    optimal_batch_size: usize,
}

impl ParasiteConnection {
    /// Create new Parasite connection
    pub fn new(client: ParasiteClient) -> Self {
        let config = client.config.clone();
        // Optimal batch size: aim for ~4KB per request (HTTP header limit is ~8KB, but we leave margin)
        // After Base64 encoding, 4KB raw data becomes ~5.3KB encoded
        let optimal_batch_size = 4096;
        // Batch timeout: send if no data for 100ms (reduces latency for low-traffic scenarios)
        let batch_timeout = Duration::from_millis(100);
        
        Self {
            client: Arc::new(Mutex::new(client)),
            config,
            send_buffer: Vec::new(),
            recv_buffer: Vec::new(),
            last_send_time: Instant::now(),
            batch_timeout,
            optimal_batch_size,
        }
    }
    
    /// Send data through Parasite tunnel with intelligent batching
    async fn send_data(&mut self, data: &[u8]) -> Result<()> {
        // Add data to buffer
        self.send_buffer.extend_from_slice(data);
        
        // Check if we should send now
        let should_send = self.should_flush_batch().await;
        
        if should_send {
            self.flush_batch().await?;
        }
        
        Ok(())
    }
    
    /// Determine if we should flush the current batch
    async fn should_flush_batch(&self) -> bool {
        // Flush if buffer is at optimal size
        if self.send_buffer.len() >= self.optimal_batch_size {
            return true;
        }
        
        // Flush if timeout has elapsed (reduces latency)
        if self.last_send_time.elapsed() >= self.batch_timeout {
            return true;
        }
        
        // Don't flush yet - wait for more data or timeout
        false
    }
    
    /// Flush the current batch by sending it via Parasite protocol
    async fn flush_batch(&mut self) -> Result<()> {
        if self.send_buffer.is_empty() {
            return Ok(());
        }
        
        // Chunk data if it exceeds maximum header size
        // HTTP header limit is typically 8KB, but we use 6KB as safe limit
        // After Base64 encoding, 6KB raw becomes ~8KB encoded
        let max_chunk_size = 6144; // 6KB
        
        while !self.send_buffer.is_empty() {
            // Take a chunk from the buffer
            let chunk_size = self.send_buffer.len().min(max_chunk_size);
            let chunk: Vec<u8> = self.send_buffer.drain(..chunk_size).collect();
            
            // Send chunk via Parasite protocol
            let client = self.client.lock().await;
            let response = client.send_with_retry(&chunk).await
                .context("Failed to send data via Parasite")?;
            
            // Append response to receive buffer
            self.recv_buffer.extend_from_slice(&response);
            
            // Add small delay between chunks to mimic natural traffic patterns
            // This helps with stealth by avoiding burst patterns
            if !self.send_buffer.is_empty() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
        
        // Update last send time
        self.last_send_time = Instant::now();
        
        Ok(())
    }
    
    /// Force flush any remaining data in the buffer
    pub async fn force_flush(&mut self) -> Result<()> {
        self.flush_batch().await
    }
    
    /// Receive data from Parasite tunnel (polling/request-based)
    async fn recv_data(&mut self) -> Result<Vec<u8>> {
        // Return buffered data if available
        if !self.recv_buffer.is_empty() {
            let data = std::mem::take(&mut self.recv_buffer);
            return Ok(data);
        }
        
        // Poll for pending data (request-based receive)
        let client = self.client.lock().await;
        match client.poll_for_data().await {
            Ok(data) if !data.is_empty() => Ok(data),
            Ok(_) => Ok(Vec::new()),
            Err(e) => {
                tracing::debug!("Parasite poll failed: {}", e);
                Ok(Vec::new())
            }
        }
    }
}

#[async_trait::async_trait]
impl Connection for ParasiteConnection {
    async fn send(&mut self, data: &[u8]) -> Result<()> {
        self.send_data(data).await
    }
    
    async fn recv(&mut self) -> Result<Vec<u8>> {
        self.recv_data().await
    }
    
    async fn close(mut self) -> Result<()> {
        // Flush any remaining data before closing
        self.force_flush().await?;
        
        // No persistent connection to close
        // HTTP requests are stateless
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transports::parasite::ParasiteConfig;
    
    #[tokio::test]
    async fn test_parasite_connection_creation() {
        let config = ParasiteConfig::default();
        let client = ParasiteClient::new(config).unwrap();
        let conn = ParasiteConnection::new(client);
        
        // Connection creation should succeed
        // Note: send/recv will fail without real server
    }
}
