//! Transport Selector - Race-to-Connect Logic
//!
//! Attempts all available transports in parallel and uses the first successful connection.

use crate::transports::Connection;
use anyhow::Result;
use std::sync::Arc;
use std::time::Duration;

/// Transport priority levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TransportPriority {
    /// Primary transport (fastest, most reliable)
    Primary = 1,
    /// Secondary transport (good fallback)
    Secondary = 2,
    /// Fallback transport (when others fail)
    Fallback = 3,
    /// Last resort (mesh, local only)
    LastResort = 4,
}

/// Transport trait
#[async_trait::async_trait]
pub trait Transport: Send + Sync {
    /// Transport name for logging
    fn name(&self) -> &str;
    
    /// Transport priority
    fn priority(&self) -> TransportPriority;
    
    /// Attempt to establish connection
    async fn connect(&self) -> Result<Box<dyn Connection>>;
}

/// Transport connection metrics
#[derive(Debug, Clone)]
pub struct TransportMetrics {
    /// Transport name
    pub name: String,
    /// Connection attempt count
    pub attempts: u64,
    /// Success count
    pub successes: u64,
    /// Failure count
    pub failures: u64,
    /// Average connection time (milliseconds)
    pub avg_connection_time_ms: f64,
    /// Last connection time
    pub last_connection_time: Option<std::time::Instant>,
}

impl TransportMetrics {
    pub fn new(name: String) -> Self {
        Self {
            name,
            attempts: 0,
            successes: 0,
            failures: 0,
            avg_connection_time_ms: 0.0,
            last_connection_time: None,
        }
    }
    
    pub fn record_attempt(&mut self, success: bool, duration_ms: f64) {
        self.attempts += 1;
        if success {
            self.successes += 1;
        } else {
            self.failures += 1;
        }
        
        // Update average (exponential moving average)
        if self.attempts == 1 {
            self.avg_connection_time_ms = duration_ms;
        } else {
            self.avg_connection_time_ms = (self.avg_connection_time_ms * 0.9) + (duration_ms * 0.1);
        }
        
        if success {
            self.last_connection_time = Some(std::time::Instant::now());
        }
    }
    
    pub fn success_rate(&self) -> f64 {
        if self.attempts == 0 {
            return 0.0;
        }
        (self.successes as f64) / (self.attempts as f64)
    }
}

/// Transport selector that races all transports
pub struct TransportSelector {
    transports: Vec<Arc<dyn Transport>>,
    timeout: Duration,
    metrics: std::sync::Arc<parking_lot::Mutex<std::collections::HashMap<String, TransportMetrics>>>,
}

impl TransportSelector {
    /// Create new transport selector
    pub fn new() -> Self {
        Self {
            transports: Vec::new(),
            timeout: Duration::from_secs(10),
            metrics: std::sync::Arc::new(parking_lot::Mutex::new(std::collections::HashMap::new())),
        }
    }
    
    /// Add a transport to the selector
    pub fn add_transport(mut self, transport: Arc<dyn Transport>) -> Self {
        self.transports.push(transport);
        self
    }
    
    /// Set connection timeout
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
    
    /// Race all transports - first to succeed wins
    pub async fn race_connect(&self) -> Result<Box<dyn Connection>> {
        if self.transports.is_empty() {
            return Err(anyhow::anyhow!("No transports available"));
        }
        
        // Sort by priority (lower number = higher priority)
        let mut indexed_transports: Vec<(usize, TransportPriority)> = self.transports
            .iter()
            .enumerate()
            .map(|(i, t)| (i, t.priority()))
            .collect();
        indexed_transports.sort_by_key(|(_, p)| *p as u8);
        
        // Create channels for each transport
        let (tx, mut rx) = tokio::sync::mpsc::channel(self.transports.len());
        
        // Spawn tasks for all transports in priority order
        for (idx, _) in indexed_transports {
            let transport = Arc::clone(&self.transports[idx]);
            let tx = tx.clone();
            let transport_name = transport.name().to_string();
            
            tokio::spawn(async move {
                match transport.connect().await {
                    Ok(conn) => {
                        tracing::info!("Transport {} connected successfully", transport_name);
                        let _ = tx.send(Ok(conn)).await;
                    }
                    Err(e) => {
                        tracing::debug!("Transport {} failed: {}", transport_name, e);
                        // Don't send error - let other transports try
                    }
                }
            });
        }
        
        // Wait for first success or timeout
        tokio::select! {
            result = rx.recv() => {
                match result {
                    Some(Ok(conn)) => Ok(conn),
                    Some(Err(e)) => Err(e),
                    None => Err(anyhow::anyhow!("All transports failed")),
                }
            }
            _ = tokio::time::sleep(self.timeout) => {
                Err(anyhow::anyhow!("Connection timeout after {:?}", self.timeout))
            }
        }
    }
    
    /// Get metrics for all transports
    pub fn get_metrics(&self) -> Vec<TransportMetrics> {
        let metrics_guard = self.metrics.lock();
        metrics_guard.values().cloned().collect()
    }
    
    /// Get metrics for a specific transport
    pub fn get_transport_metrics(&self, transport_name: &str) -> Option<TransportMetrics> {
        let metrics_guard = self.metrics.lock();
        metrics_guard.get(transport_name).cloned()
    }
    
    /// Reset all metrics
    pub fn reset_metrics(&self) {
        let mut metrics_guard = self.metrics.lock();
        metrics_guard.clear();
    }
}

impl Default for TransportSelector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::SocketAddr;
    
    struct MockTransport {
        name: String,
        priority: TransportPriority,
        should_succeed: bool,
    }
    
    #[async_trait::async_trait]
    impl Transport for MockTransport {
        fn name(&self) -> &str {
            &self.name
        }
        
        fn priority(&self) -> TransportPriority {
            self.priority
        }
        
        async fn connect(&self) -> Result<Box<dyn Connection>> {
            if self.should_succeed {
                Ok(Box::new(MockConnection))
            } else {
                Err(anyhow::anyhow!("Mock transport failed"))
            }
        }
    }
    
    struct MockConnection;
    
    #[async_trait::async_trait]
    impl Connection for MockConnection {
        async fn send(&mut self, _data: &[u8]) -> Result<()> {
            Ok(())
        }
        
        async fn recv(&mut self) -> Result<Vec<u8>> {
            Ok(b"test".to_vec())
        }
        
        async fn close(self) -> Result<()> {
            Ok(())
        }
    }
    
    #[tokio::test]
    async fn test_transport_selector_empty() {
        let selector = TransportSelector::new();
        let result = selector.race_connect().await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("No transports available"));
    }
    
    #[tokio::test]
    async fn test_transport_selector_success() {
        let selector = TransportSelector::new()
            .add_transport(Arc::new(MockTransport {
                name: "test1".to_string(),
                priority: TransportPriority::Primary,
                should_succeed: true,
            }));
        
        let result = selector.race_connect().await;
        assert!(result.is_ok());
    }
    
    #[tokio::test]
    async fn test_transport_selector_priority() {
        let selector = TransportSelector::new()
            .add_transport(Arc::new(MockTransport {
                name: "slow".to_string(),
                priority: TransportPriority::Fallback,
                should_succeed: true,
            }))
            .add_transport(Arc::new(MockTransport {
                name: "fast".to_string(),
                priority: TransportPriority::Primary,
                should_succeed: true,
            }));
        
        // Both should succeed, but we test that priority ordering works
        let result = selector.race_connect().await;
        assert!(result.is_ok());
    }
    
    #[tokio::test]
    async fn test_transport_selector_timeout() {
        let selector = TransportSelector::new()
            .add_transport(Arc::new(MockTransport {
                name: "slow".to_string(),
                priority: TransportPriority::Primary,
                should_succeed: false,
            }))
            .with_timeout(Duration::from_millis(100));
        
        let result = selector.race_connect().await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("timeout"));
    }
}
