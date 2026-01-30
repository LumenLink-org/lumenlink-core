//! Gateway Deduplication
//!
//! Deduplicates gateways discovered across multiple channels.

use crate::discovery::GatewayInfo;
use std::collections::HashMap;

/// Gateway deduplicator
pub struct GatewayDeduplicator {
    /// Deduplication strategy
    strategy: DeduplicationStrategy,
}

/// Deduplication strategy
#[derive(Debug, Clone, Copy)]
pub enum DeduplicationStrategy {
    /// Deduplicate by public key only
    ByPublicKey,
    /// Deduplicate by public key and IP address
    ByPublicKeyAndIp,
    /// Deduplicate by public key, IP, and port
    ByPublicKeyIpAndPort,
}

impl GatewayDeduplicator {
    /// Create new deduplicator
    pub fn new() -> Self {
        Self {
            strategy: DeduplicationStrategy::ByPublicKey,
        }
    }
    
    /// Create with specific strategy
    pub fn with_strategy(strategy: DeduplicationStrategy) -> Self {
        Self { strategy }
    }
    
    /// Deduplicate gateways
    pub fn deduplicate(&self, gateways: Vec<GatewayInfo>) -> Vec<GatewayInfo> {
        match self.strategy {
            DeduplicationStrategy::ByPublicKey => {
                self.deduplicate_by_key(gateways)
            }
            DeduplicationStrategy::ByPublicKeyAndIp => {
                self.deduplicate_by_key_and_ip(gateways)
            }
            DeduplicationStrategy::ByPublicKeyIpAndPort => {
                self.deduplicate_by_key_ip_and_port(gateways)
            }
        }
    }
    
    /// Deduplicate by public key
    fn deduplicate_by_key(&self, gateways: Vec<GatewayInfo>) -> Vec<GatewayInfo> {
        let mut unique: HashMap<Vec<u8>, GatewayInfo> = HashMap::new();
        
        for gateway in gateways {
            let key = gateway.public_key.clone();
            // Keep the first one found, or merge discovery channels
            unique.entry(key).and_modify(|existing| {
                // Merge discovery channels
                for channel in &gateway.discovery_channels {
                    if !existing.discovery_channels.contains(channel) {
                        existing.discovery_channels.push(channel.clone());
                    }
                }
            }).or_insert(gateway);
        }
        
        unique.into_values().collect()
    }
    
    /// Deduplicate by public key and IP
    fn deduplicate_by_key_and_ip(&self, gateways: Vec<GatewayInfo>) -> Vec<GatewayInfo> {
        let mut unique: HashMap<(Vec<u8>, String), GatewayInfo> = HashMap::new();
        
        for gateway in gateways {
            let key = (gateway.public_key.clone(), gateway.ip_address.clone());
            unique.entry(key).and_modify(|existing| {
                for channel in &gateway.discovery_channels {
                    if !existing.discovery_channels.contains(channel) {
                        existing.discovery_channels.push(channel.clone());
                    }
                }
            }).or_insert(gateway);
        }
        
        unique.into_values().collect()
    }
    
    /// Deduplicate by public key, IP, and port
    fn deduplicate_by_key_ip_and_port(&self, gateways: Vec<GatewayInfo>) -> Vec<GatewayInfo> {
        let mut unique: HashMap<(Vec<u8>, String, u16), GatewayInfo> = HashMap::new();
        
        for gateway in gateways {
            let key = (
                gateway.public_key.clone(),
                gateway.ip_address.clone(),
                gateway.port,
            );
            unique.entry(key).and_modify(|existing| {
                for channel in &gateway.discovery_channels {
                    if !existing.discovery_channels.contains(channel) {
                        existing.discovery_channels.push(channel.clone());
                    }
                }
            }).or_insert(gateway);
        }
        
        unique.into_values().collect()
    }
}

impl Default for GatewayDeduplicator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_deduplicate_by_key() {
        let deduplicator = GatewayDeduplicator::new();
        
        let gateway1 = GatewayInfo::new_test(
            "1.2.3.4".to_string(),
            443,
            vec!["masque".to_string()],
        );
        
        let mut gateway2 = gateway1.clone();
        gateway2.discovery_channels.push("GPS".to_string());
        
        let gateways = vec![gateway1, gateway2];
        let deduplicated = deduplicator.deduplicate(gateways);
        
        assert_eq!(deduplicated.len(), 1);
    }
}
