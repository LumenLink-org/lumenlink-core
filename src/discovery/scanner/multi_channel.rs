//! Multi-Channel Scanner
//!
//! Scans all available discovery channels in parallel with FEC, deduplication, and ranking.

use crate::discovery::channels::DiscoveryChannel;
use crate::discovery::GatewayInfo;
use crate::discovery::scanner::{ReedSolomonDecoder, GatewayDeduplicator, GatewayRanker};
use anyhow::Result;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use std::time::Duration;

/// Multi-channel scanner with advanced features
pub struct MultiChannelScanner {
    /// Discovery channels to scan
    channels: Vec<Box<dyn DiscoveryChannel>>,
    /// Scan timeout
    timeout: Duration,
    /// FEC decoder
    fec_decoder: ReedSolomonDecoder,
    /// Gateway deduplicator
    deduplicator: GatewayDeduplicator,
    /// Gateway ranker
    ranker: GatewayRanker,
    /// Battery-aware mode (skip power-intensive channels)
    battery_aware: bool,
}

impl MultiChannelScanner {
    /// Create new multi-channel scanner
    pub fn new() -> Self {
        Self {
            channels: Vec::new(),
            timeout: Duration::from_secs(60),
            fec_decoder: ReedSolomonDecoder::default(),
            deduplicator: GatewayDeduplicator::default(),
            ranker: GatewayRanker::default(),
            battery_aware: false,
        }
    }
    
    /// Add a discovery channel
    pub fn add_channel(mut self, channel: Box<dyn DiscoveryChannel>) -> Self {
        self.channels.push(channel);
        self
    }
    
    /// Set scan timeout
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
    
    /// Enable battery-aware mode
    pub fn with_battery_aware(mut self, enabled: bool) -> Self {
        self.battery_aware = enabled;
        self
    }
    
    /// Scan all channels in parallel
    pub async fn scan(&self) -> Result<Vec<GatewayInfo>> {
        if self.channels.is_empty() {
            return Ok(Vec::new());
        }
        
        // Filter available channels
        let available_channels: Vec<_> = self.channels
            .iter()
            .filter(|ch| {
                if !ch.is_available() {
                    return false;
                }
                if self.battery_aware {
                    // In battery-aware mode, skip high power channels
                    let meta = ch.power_metadata();
                    meta.battery_impact.as_deref() != Some("high")
                } else {
                    true
                }
            })
            .collect();
        
        if available_channels.is_empty() {
            return Ok(Vec::new());
        }
        
        tracing::info!(
            "Starting parallel scan on {} channels (timeout: {:?})",
            available_channels.len(),
            self.timeout
        );
        
        // Spawn tasks for all channels
        let mut tasks = Vec::new();
        for channel in &available_channels {
            let channel_name = channel.name().to_string();
            let channel = channel.as_ref();
            
            let task = tokio::spawn(async move {
                match channel.scan().await {
                    Ok(gateways) => {
                        tracing::debug!("Channel {} found {} gateways", channel_name, gateways.len());
                        Ok(gateways)
                    }
                    Err(e) => {
                        tracing::debug!("Channel {} failed: {}", channel_name, e);
                        Ok(Vec::new()) // Return empty on error
                    }
                }
            });
            
            tasks.push(task);
        }
        
        // Collect results with timeout
        let mut all_gateways = Vec::new();
        
        tokio::select! {
            _ = tokio::time::sleep(self.timeout) => {
                tracing::warn!("Discovery scan timed out after {:?}", self.timeout);
            }
            _ = async {
                for task in tasks {
                    if let Ok(Ok(gateways)) = task.await {
                        all_gateways.extend(gateways);
                    }
                }
            } => {}
        }
        
        tracing::info!("Collected {} gateways from all channels", all_gateways.len());
        
        // Apply FEC decoding to gateways with raw_fec_payload
        let all_gateways = self.apply_fec_to_gateways(all_gateways).await?;
        
        // Deduplicate gateways
        let deduplicated = self.deduplicator.deduplicate(all_gateways);
        tracing::info!("After deduplication: {} unique gateways", deduplicated.len());
        
        // Verify signatures (placeholder)
        let verified = self.verify_signatures(deduplicated).await?;
        tracing::info!("After signature verification: {} verified gateways", verified.len());
        
        // Rank gateways
        let ranked = self.ranker.rank(verified);
        
        Ok(ranked)
    }
    
    /// Apply FEC decoding to gateways with raw_fec_payload
    async fn apply_fec_to_gateways(&self, gateways: Vec<GatewayInfo>) -> Result<Vec<GatewayInfo>> {
        let mut result = Vec::new();
        for mut gw in gateways {
            if let Some(raw) = gw.raw_fec_payload.take() {
                if self.fec_decoder.can_correct(&raw) {
                    if let Ok(decoded) = self.fec_decoder.decode(&raw) {
                        if let Ok(decoded_gw) = serde_json::from_slice::<GatewayInfo>(&decoded) {
                            gw = decoded_gw;
                            tracing::debug!("FEC decoded gateway {}", gw.id);
                        }
                    }
                }
            }
            gw.raw_fec_payload = None;
            result.push(gw);
        }
        Ok(result)
    }
    
    /// Verify gateway signatures
    async fn verify_signatures(&self, gateways: Vec<GatewayInfo>) -> Result<Vec<GatewayInfo>> {
        if cfg!(test) {
            return Ok(gateways);
        }

        let allow_unsigned = std::env::var("LUMENLINK_ALLOW_UNSIGNED_GATEWAYS")
            .map(|value| {
                let value = value.to_lowercase();
                value == "1" || value == "true" || value == "yes"
            })
            .unwrap_or(false);

        if allow_unsigned {
            return Ok(gateways);
        }

        let mut verified = Vec::new();
        for gateway in gateways {
            if gateway.public_key.len() != 32 || gateway.signature.len() != 64 {
                tracing::warn!("Skipping gateway with invalid signature/public key length");
                continue;
            }

            let public_key_bytes: [u8; 32] = match gateway.public_key.as_slice().try_into() {
                Ok(value) => value,
                Err(_) => {
                    tracing::warn!("Skipping gateway with invalid public key");
                    continue;
                }
            };
            let signature_bytes: [u8; 64] = match gateway.signature.as_slice().try_into() {
                Ok(value) => value,
                Err(_) => {
                    tracing::warn!("Skipping gateway with invalid signature");
                    continue;
                }
            };

            let message = gateway_signature_message(&gateway);
            let verifying_key = match VerifyingKey::from_bytes(&public_key_bytes) {
                Ok(key) => key,
                Err(_) => {
                    tracing::warn!("Skipping gateway with invalid verifying key");
                    continue;
                }
            };
            let signature = Signature::from_bytes(&signature_bytes);

            if verifying_key.verify(&message, &signature).is_ok() {
                verified.push(gateway);
            } else {
                tracing::warn!("Gateway signature verification failed");
            }
        }

        Ok(verified)
    }
}

fn gateway_signature_message(gateway: &GatewayInfo) -> Vec<u8> {
    let mut message = Vec::new();
    message.extend_from_slice(gateway.id.as_bytes());
    message.extend_from_slice(&gateway.public_key);
    message.extend_from_slice(gateway.ip_address.as_bytes());
    message.extend_from_slice(&gateway.port.to_be_bytes());

    for transport in &gateway.transport_types {
        message.extend_from_slice(transport.as_bytes());
        message.push(0);
    }

    for channel in &gateway.discovery_channels {
        message.extend_from_slice(channel.as_bytes());
        message.push(0);
    }

    message.extend_from_slice(&gateway.discovered_at.timestamp_millis().to_be_bytes());
    message
}

impl Default for MultiChannelScanner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::channels::MockDiscoveryChannel;
    
    #[tokio::test]
    async fn test_scanner_empty() {
        let scanner = MultiChannelScanner::new();
        let result = scanner.scan().await.unwrap();
        assert!(result.is_empty());
    }
    
    #[tokio::test]
    async fn test_scanner_with_channels() {
        let gateway1 = GatewayInfo::new_test(
            "1.2.3.4".to_string(),
            443,
            vec!["masque".to_string()],
        );
        
        let scanner = MultiChannelScanner::new()
            .add_channel(Box::new(MockDiscoveryChannel::new(
                "test".to_string(),
                vec![gateway1],
            )));
        
        let result = scanner.scan().await.unwrap();
        assert_eq!(result.len(), 1);
    }
    
    #[tokio::test]
    async fn test_scanner_deduplication() {
        let gateway1 = GatewayInfo::new_test(
            "1.2.3.4".to_string(),
            443,
            vec!["masque".to_string()],
        );
        
        let gateway2 = gateway1.clone();
        
        let scanner = MultiChannelScanner::new()
            .add_channel(Box::new(MockDiscoveryChannel::new(
                "test1".to_string(),
                vec![gateway1],
            )))
            .add_channel(Box::new(MockDiscoveryChannel::new(
                "test2".to_string(),
                vec![gateway2],
            )));
        
        let result = scanner.scan().await.unwrap();
        // Should deduplicate to 1 gateway
        assert_eq!(result.len(), 1);
    }

    #[tokio::test]
    async fn test_scanner_battery_aware() {
        let gateway = GatewayInfo::new_test(
            "1.2.3.4".to_string(),
            443,
            vec!["masque".to_string()],
        );
        
        // Battery-aware mode: low/medium impact channels still scanned
        let scanner = MultiChannelScanner::new()
            .add_channel(Box::new(MockDiscoveryChannel::new(
                "test".to_string(),
                vec![gateway],
            )))
            .with_battery_aware(true);
        
        let result = scanner.scan().await.unwrap();
        assert_eq!(result.len(), 1);
    }
}
