//! Parasite Configuration
//!
//! Configuration for Parasite transport including CDN reflector URLs.

use anyhow::Result;

/// Parasite transport configuration
#[derive(Clone)]
pub struct ParasiteConfig {
    /// CDN reflector URLs
    pub reflector_urls: Vec<String>,
    /// Maximum retry attempts per CDN
    pub max_retries: u32,
    /// Retry delay in seconds
    pub retry_delay_secs: u64,
    /// Request timeout in seconds
    pub request_timeout_secs: u64,
    /// User agent to mimic legitimate browser
    pub user_agent: String,
}

impl ParasiteConfig {
    /// Create default configuration with common CDN reflectors
    pub fn default() -> Self {
        Self {
            reflector_urls: vec![
                // Common CDN endpoints that support ETag/If-None-Match
                "https://cdn.jsdelivr.net/npm/bootstrap@5/dist/css/bootstrap.min.css".to_string(),
                "https://cdnjs.cloudflare.com/ajax/libs/jquery/3.6.0/jquery.min.js".to_string(),
                "https://unpkg.com/react@18/umd/react.production.min.js".to_string(),
            ],
            max_retries: 3,
            retry_delay_secs: 1,
            request_timeout_secs: 10,
            user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string(),
        }
    }
    
    /// Create configuration with custom reflector URLs
    pub fn with_reflectors(reflector_urls: Vec<String>) -> Self {
        Self {
            reflector_urls,
            ..Self::default()
        }
    }
    
    /// Add a reflector URL
    pub fn add_reflector(mut self, url: String) -> Self {
        self.reflector_urls.push(url);
        self
    }
}

impl Default for ParasiteConfig {
    fn default() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parasite_config_default() {
        let config = ParasiteConfig::default();
        assert!(!config.reflector_urls.is_empty());
        assert!(config.max_retries > 0);
    }
    
    #[test]
    fn test_parasite_config_custom() {
        let config = ParasiteConfig::with_reflectors(vec![
            "https://example.com".to_string(),
        ]);
        assert_eq!(config.reflector_urls.len(), 1);
    }
}
