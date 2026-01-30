//! MASQUE Configuration
//!
//! Configuration for MASQUE transport including TLS fingerprint mimicry.

use anyhow::Result;
use rustls::ClientConfig;
use std::sync::Arc;

/// MASQUE transport configuration
pub struct MasqueConfig {
    /// TLS client configuration
    pub tls_config: Arc<ClientConfig>,
    /// Server name for SNI
    pub server_name: String,
    /// Idle timeout
    pub idle_timeout_secs: u64,
    /// Maximum concurrent streams
    pub max_streams: u64,
}

impl MasqueConfig {
    /// Create default configuration that mimics iCloud Private Relay
    pub fn icloud_mimic(server_name: String) -> Result<Self> {
        let tls_config = Self::create_icloud_tls_config()?;
        
        Ok(Self {
            tls_config,
            server_name,
            idle_timeout_secs: 30,
            max_streams: 100,
        })
    }
    
    /// Create TLS configuration that mimics iCloud Private Relay fingerprint
    /// 
    /// iCloud Private Relay uses:
    /// - TLS 1.3 only
    /// - Cipher suites: TLS_AES_128_GCM_SHA256, TLS_AES_256_GCM_SHA384 (in that order)
    /// - ALPN: "h3"
    /// - Supported groups: X25519, secp256r1, secp384r1, secp521r1
    /// - Signature algorithms: rsa_pss_rsae_sha256, ecdsa_secp256r1_sha256, etc.
    /// - Extension order: server_name, status_request, supported_groups, signature_algorithms, etc.
    fn create_icloud_tls_config() -> Result<Arc<ClientConfig>> {
        use rustls::cipher_suite::{TLS13_AES_128_GCM_SHA256, TLS13_AES_256_GCM_SHA384};
        use rustls::SupportedCipherSuite;
        
        // Create config builder
        let mut config = rustls::ClientConfig::builder()
            .with_safe_defaults()
            .with_root_certificates(rustls::RootCertStore::empty())
            .with_no_client_auth();
        
        // Configure for TLS 1.3 only
        config.versions = vec![rustls::ProtocolVersion::TLSv1_3];
        
        // Set cipher suites to match iCloud (order matters for fingerprint)
        // iCloud uses: TLS_AES_128_GCM_SHA256, TLS_AES_256_GCM_SHA384
        config.cipher_suites = vec![
            TLS13_AES_128_GCM_SHA256,
            TLS13_AES_256_GCM_SHA384,
        ];
        
        // Set ALPN to h3 (HTTP/3) - this is critical for iCloud fingerprint
        config.alpn_protocols = vec![b"h3".to_vec()];
        
        // Configure supported groups (elliptic curves)
        // iCloud uses: X25519, secp256r1, secp384r1, secp521r1
        // Note: rustls handles this automatically, but we ensure X25519 is preferred
        // The order in rustls is already correct for iCloud
        
        // Note: Extension order and other TLS fingerprint details are handled
        // by rustls internally. For exact fingerprint matching, we may need
        // to use a lower-level TLS library or customize rustls extensions.
        // This implementation provides a good approximation.
        
        Ok(Arc::new(config))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_masque_config_creation() {
        let config = MasqueConfig::icloud_mimic("mask.icloud.com".to_string()).unwrap();
        assert_eq!(config.server_name, "mask.icloud.com");
        assert_eq!(config.idle_timeout_secs, 30);
    }
}
