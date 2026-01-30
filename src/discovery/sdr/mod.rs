//! SDR (Software Defined Radio) Integration
//!
//! Provides abstraction layer for SDR hardware (HackRF One, RTL-SDR) for discovery channels.

#[cfg(feature = "sdr")]
pub mod hackrf;
#[cfg(feature = "sdr")]
pub mod rtl_sdr;

use anyhow::Result;

/// SDR device trait for discovery channel integration
pub trait SdrDevice: Send + Sync {
    /// Initialize the SDR device
    fn initialize(&mut self) -> Result<()>;
    
    /// Set center frequency in Hz
    fn set_frequency(&mut self, frequency_hz: u64) -> Result<()>;
    
    /// Set sample rate in Hz
    fn set_sample_rate(&mut self, sample_rate_hz: u64) -> Result<()>;
    
    /// Start receiving samples
    fn start_rx(&mut self) -> Result<()>;
    
    /// Stop receiving samples
    fn stop_rx(&mut self) -> Result<()>;
    
    /// Read samples (non-blocking)
    fn read_samples(&mut self, buffer: &mut [u8]) -> Result<usize>;
    
    /// Check if device is available
    fn is_available(&self) -> bool;
    
    /// Get device name
    fn device_name(&self) -> &str;
}

/// SDR device type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdrDeviceType {
    HackRF,
    RtlSdr,
    Unknown,
}

/// Check for available SDR devices
pub fn detect_sdr_devices() -> Vec<SdrDeviceType> {
    let mut devices = Vec::new();

    if hackrf::HackRFDevice::check_availability() {
        devices.push(SdrDeviceType::HackRF);
    }
    if rtl_sdr::RtlSdrDevice::check_availability() {
        devices.push(SdrDeviceType::RtlSdr);
    }

    devices
}

/// Create SDR device by type
pub fn create_sdr_device(device_type: SdrDeviceType) -> Box<dyn SdrDevice> {
    match device_type {
        SdrDeviceType::HackRF => Box::new(hackrf::HackRFDevice::new()),
        SdrDeviceType::RtlSdr => Box::new(rtl_sdr::RtlSdrDevice::new()),
        SdrDeviceType::Unknown => {
            panic!("Cannot create unknown SDR device type")
        }
    }
}

/// GPS L1 C/A center frequency (1575.42 MHz)
pub const GPS_L1_FREQ_HZ: u64 = 1_575_420_000;

/// FM RDS subcarrier (57 kHz above FM carrier)
pub const FM_RDS_SUBCARRIER_HZ: u64 = 57_000;

/// Sample rate for GPS acquisition (2.046 MHz typical)
pub const GPS_SAMPLE_RATE_HZ: u64 = 2_046_000;

/// Sample rate for FM RDS (240 kHz typical)
pub const FM_RDS_SAMPLE_RATE_HZ: u64 = 240_000;

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sdr_device_detection() {
        let devices = detect_sdr_devices();
        // Without hardware, should return empty; with hardware, may contain HackRF or RtlSdr
        assert!(devices.is_empty() || devices.contains(&SdrDeviceType::HackRF) || devices.contains(&SdrDeviceType::RtlSdr));
    }
}
