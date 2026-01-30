//! Parasite Client
//!
//! Client implementation for Parasite transport using HTTP header smuggling.

use crate::transports::parasite::{ParasiteConfig, HeaderEncoder};
use anyhow::{Context, Result};
use reqwest::Client;
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::time::Duration;

/// Parasite client for HTTP header smuggling
pub struct ParasiteClient {
    http_client: Client,
    pub config: ParasiteConfig,
}

impl ParasiteClient {
    /// Create new Parasite client
    pub fn new(config: ParasiteConfig) -> Result<Self> {
        let http_client = Client::builder()
            .timeout(Duration::from_secs(config.request_timeout_secs))
            .user_agent(&config.user_agent)
            .build()
            .context("Failed to create HTTP client")?;
        
        Ok(Self {
            http_client,
            config,
        })
    }
    
    /// Send data via Parasite protocol
    pub async fn send(&self, encrypted_data: &[u8]) -> Result<Vec<u8>> {
        // Encode data for If-None-Match header
        let encoded = HeaderEncoder::encode(encrypted_data);
        
        // Validate length
        HeaderEncoder::validate_length(&encoded)?;
        
        // Select random CDN reflector
        let url = self.config.reflector_urls
            .choose(&mut thread_rng())
            .ok_or_else(|| anyhow::anyhow!("No reflector URLs available"))?;
        
        tracing::debug!("Sending Parasite request to {}", url);
        
        // Send request with hidden data in If-None-Match header
        let response = self.http_client
            .get(url)
            .header("If-None-Match", &encoded)
            .send()
            .await
            .context("Failed to send HTTP request")?;
        
        // Extract response from ETag header
        let etag = response.headers()
            .get("ETag")
            .and_then(|h| h.to_str().ok())
            .ok_or_else(|| anyhow::anyhow!("No ETag header in response"))?;
        
        // Decode response data
        let decoded = HeaderEncoder::decode(etag)
            .context("Failed to decode ETag header")?;
        
        Ok(decoded)
    }
    
    /// Send data with automatic retry on different CDNs
    pub async fn send_with_retry(&self, encrypted_data: &[u8]) -> Result<Vec<u8>> {
        let mut last_error = None;
        
        // Try each reflector URL
        for url in &self.config.reflector_urls {
            for attempt in 0..self.config.max_retries {
                match self.send_to_url(encrypted_data, url).await {
                    Ok(response) => {
                        tracing::info!("Parasite request succeeded to {} (attempt {})", url, attempt + 1);
                        return Ok(response);
                    }
                    Err(e) => {
                        tracing::debug!("Parasite request failed to {} (attempt {}): {}", url, attempt + 1, e);
                        last_error = Some(e);
                        
                        // Wait before retry (except on last attempt)
                        if attempt < self.config.max_retries - 1 {
                            tokio::time::sleep(Duration::from_secs(self.config.retry_delay_secs)).await;
                        }
                    }
                }
            }
        }
        
        Err(last_error.unwrap_or_else(|| anyhow::anyhow!("All retry attempts failed")))
    }
    
    /// Poll for pending data (request-based receive - sends minimal request to fetch queued data)
    pub async fn poll_for_data(&self) -> Result<Vec<u8>> {
        let encoded = HeaderEncoder::encode(&[]);
        let url = self.config.reflector_urls
            .choose(&mut thread_rng())
            .ok_or_else(|| anyhow::anyhow!("No reflector URLs available"))?;
        let response = self.http_client
            .get(url)
            .header("If-None-Match", encoded)
            .header("X-LumenLink-Poll", "1")
            .send()
            .await
            .context("Failed to send poll request")?;
        let etag = response.headers()
            .get("ETag")
            .and_then(|h| h.to_str().ok())
            .ok_or_else(|| anyhow::anyhow!("No ETag header in poll response"))?;
        HeaderEncoder::decode(etag).context("Failed to decode poll response")
    }
    
    /// Send data to a specific URL
    async fn send_to_url(&self, encrypted_data: &[u8], url: &str) -> Result<Vec<u8>> {
        let encoded = HeaderEncoder::encode(encrypted_data);
        HeaderEncoder::validate_length(&encoded)?;
        
        let response = self.http_client
            .get(url)
            .header("If-None-Match", &encoded)
            .send()
            .await
            .context("Failed to send HTTP request")?;
        
        let etag = response.headers()
            .get("ETag")
            .and_then(|h| h.to_str().ok())
            .ok_or_else(|| anyhow::anyhow!("No ETag header in response"))?;
        
        HeaderEncoder::decode(etag)
            .context("Failed to decode ETag header")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_parasite_client_creation() {
        let config = ParasiteConfig::default();
        let client = ParasiteClient::new(config);
        
        // Client creation should succeed
        assert!(client.is_ok());
    }
    
    #[tokio::test]
    async fn test_parasite_client_send() {
        // This will fail without a real reflector server
        // But tests the structure
        let config = ParasiteConfig::default();
        let client = ParasiteClient::new(config).unwrap();
        
        let data = b"test data";
        // Expected to fail without real server
        assert!(client.send(data).await.is_err());
    }
}
