//! FM RDS Discovery Channel
//!
//! Discovers gateways by decoding information embedded in FM RDS signals.

mod fm_rds;
pub use fm_rds::*;

use crate::discovery::{GatewayInfo, DiscoveryChannel};
use crate::discovery::channels::fm_rds::{FmRdsDecoder, RdsGroup};
use anyhow::{Context, Result};
use std::time::Duration;

/// FM RDS discovery channel
pub struct FmRdsDiscoveryChannel {
    decoder: FmRdsDecoder,
    frequency: f64,
    scan_timeout: Duration,
}

impl FmRdsDiscoveryChannel {
    /// Create new FM RDS discovery channel
    pub fn new(frequency: f64) -> Self {
        Self {
            decoder: FmRdsDecoder::new(),
            frequency,
            scan_timeout: Duration::from_secs(60), // 1 minute (RDS discovery is faster than GPS)
        }
    }
    
    /// Create with custom timeout
    pub fn with_timeout(frequency: f64, timeout: Duration) -> Self {
        Self {
            decoder: FmRdsDecoder::new(),
            frequency,
            scan_timeout: timeout,
        }
    }
    
    /// Process FM RDS signal data
    async fn process_rds_signal(&mut self, signal_data: &[u8]) -> Result<()> {
        // TODO: Parse FM RDS signal into groups
        // - Demodulate FM signal
        // - Extract RDS subcarrier (57 kHz)
        // - Decode RDS blocks
        // - Parse into RdsGroup structures
        
        // For now, placeholder: assume signal_data contains RDS block data
        // In production, this would use SDR to receive FM signals
        
        // Try to parse as RDS blocks (4 × 16-bit words)
        if signal_data.len() >= 8 {
            let blocks: Vec<u16> = signal_data.chunks(2)
                .take(4)
                .map(|chunk| u16::from_be_bytes([chunk[0], chunk[1]]))
                .collect();
            
            if let Ok(group) = RdsGroup::from_blocks(&blocks) {
                self.decoder.process_group(group)?;
            }
        }
        
        Ok(())
    }
}

#[async_trait::async_trait]
impl DiscoveryChannel for FmRdsDiscoveryChannel {
    fn name(&self) -> &str {
        "FM RDS"
    }
    
    async fn scan(&self) -> Result<Vec<GatewayInfo>> {
        tracing::debug!("Starting FM RDS discovery scan on {:.1} MHz", self.frequency);
        
        #[cfg(feature = "sdr")]
        {
            use crate::discovery::sdr::{SdrDevice, SdrDeviceType, detect_sdr_devices};
            use crate::discovery::sdr::hackrf::HackRFDevice;
            use crate::discovery::sdr::rtl_sdr::RtlSdrDevice;
            
            // Check for available SDR devices
            let devices = detect_sdr_devices();
            
            if devices.is_empty() {
                tracing::warn!("No SDR devices available for FM RDS discovery");
                return Ok(Vec::new());
            }
            
            // Try to use first available device
            let mut sdr_device: Box<dyn SdrDevice> = if devices.contains(&SdrDeviceType::HackRF) {
                Box::new(HackRFDevice::new())
            } else if devices.contains(&SdrDeviceType::RtlSdr) {
                Box::new(RtlSdrDevice::new())
            } else {
                tracing::warn!("No supported SDR device available");
                return Ok(Vec::new());
            };
            
            // Initialize SDR device
            sdr_device.initialize()
                .context("Failed to initialize SDR device")?;
            
            // Configure for FM frequency
            let frequency_hz = (self.frequency * 1_000_000.0) as u64;
            const FM_SAMPLE_RATE_HZ: u64 = 240_000; // 240 kHz (enough for FM + RDS)
            
            sdr_device.set_frequency(frequency_hz)
                .context("Failed to set FM frequency")?;
            sdr_device.set_sample_rate(FM_SAMPLE_RATE_HZ)
                .context("Failed to set FM sample rate")?;
            
            // Start receiving
            sdr_device.start_rx()
                .context("Failed to start FM signal reception")?;
            
            // Receive and process signals
            let mut gateways = Vec::new();
            let mut sample_buffer = vec![0u8; 4096];
            let mut decoder = FmRdsDecoder::new();
            
            // Scan for specified timeout
            let start_time = std::time::Instant::now();
            while start_time.elapsed() < self.scan_timeout {
                // Read samples from SDR
                match sdr_device.read_samples(&mut sample_buffer) {
                    Ok(samples_read) if samples_read > 0 => {
                        // Process FM RDS signal samples
                        // Full FM RDS processing requires:
                        // 1. FM demodulation (discriminator)
                        // 2. RDS subcarrier extraction (57 kHz above carrier)
                        // 3. BPSK demodulation of RDS subcarrier
                        // 4. Group synchronization
                        // 5. RDS group decoding
                        // 6. Gateway info extraction
                        //
                        // This requires specialized DSP code or libraries.
                        
                        // TODO: Implement full FM RDS signal processing pipeline
                        // - Demodulate FM signal
                        // - Extract 57 kHz RDS subcarrier
                        // - Demodulate BPSK RDS signal
                        // - Synchronize to RDS groups
                        // - Decode RDS groups (0A, 2A, 4A)
                        // - Extract gateway info from RDS data
                        
                        tracing::debug!("Received {} FM samples (signal processing not yet implemented)", samples_read);
                    }
                    Ok(_) => {
                        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    }
                    Err(e) => {
                        tracing::debug!("Error reading FM samples: {}", e);
                        break;
                    }
                }
            }
            
            // Stop receiving
            sdr_device.stop_rx()
                .context("Failed to stop FM signal reception")?;
            
            tracing::info!("FM RDS discovery scan complete: found {} gateways", gateways.len());
            Ok(gateways)
        }
        
        #[cfg(not(feature = "sdr"))]
        {
            tracing::warn!("FM RDS discovery requires SDR feature and hardware - returning empty results");
            Ok(Vec::new())
        }
    }
    
    fn power_metadata(&self) -> crate::discovery::channels::PowerConsumptionMetadata {
        crate::discovery::channels::PowerConsumptionMetadata {
            power_mw: Some(150),
            battery_impact: Some("medium".to_string()),
            continuous_scan: true,
        }
    }

    fn is_available(&self) -> bool {
        #[cfg(feature = "sdr")]
        {
            use crate::discovery::sdr::{detect_sdr_devices, SdrDeviceType};
            let devices = detect_sdr_devices();
            !devices.is_empty() && 
            (devices.contains(&SdrDeviceType::HackRF) || devices.contains(&SdrDeviceType::RtlSdr))
        }
        
        #[cfg(not(feature = "sdr"))]
        {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_fm_rds_channel_creation() {
        let channel = FmRdsDiscoveryChannel::new(88.5);
        assert_eq!(channel.name(), "FM RDS");
    }
    
    #[tokio::test]
    async fn test_fm_rds_channel_scan() {
        let channel = FmRdsDiscoveryChannel::new(88.5);
        // Scan will return empty without SDR hardware
        let result = channel.scan().await.unwrap();
        assert!(result.is_empty());
    }
    
    #[tokio::test]
    async fn test_fm_rds_channel_availability() {
        let channel = FmRdsDiscoveryChannel::new(88.5);
        // Should return false without SDR hardware
        assert!(!channel.is_available());
    }
}
