//! HackRF One SDR Integration
//!
//! Integration with HackRF One for GPS L1 C/A and FM RDS signal reception.
//! Signal processing pipeline: IQ samples -> GPS decoder / FM RDS decoder.
//!
//! Requires:
//! - HackRF One hardware
//! - libhackrf library (when available)
//! - Feature flag: `sdr`

use super::{FM_RDS_SAMPLE_RATE_HZ, GPS_L1_FREQ_HZ, GPS_SAMPLE_RATE_HZ};
use super::SdrDevice;
use anyhow::Result;

/// HackRF One SDR device
pub struct HackRFDevice {
    frequency_hz: u64,
    sample_rate_hz: u64,
    is_running: bool,
}

impl HackRFDevice {
    /// Create new HackRF device
    pub fn new() -> Self {
        Self {
            frequency_hz: 0,
            sample_rate_hz: 0,
            is_running: false,
        }
    }

    /// Check if HackRF is available (via USB VID/PID or libhackrf)
    pub fn check_availability() -> bool {
        #[cfg(target_os = "linux")]
        {
            use std::fs;
            if let Ok(entries) = fs::read_dir("/sys/bus/usb/devices") {
                for entry in entries.flatten() {
                    if let Ok(name) = entry.file_name().into_string() {
                        let id_vendor = fs::read_to_string(entry.path().join("idVendor")).unwrap_or_default();
                        let id_product = fs::read_to_string(entry.path().join("idProduct")).unwrap_or_default();
                        if id_vendor.trim() == "1d50" && id_product.trim() == "604b" {
                            return true;
                        }
                    }
                }
            }
        }
        #[cfg(target_os = "macos")]
        {
            use std::process::Command;
            if let Ok(output) = Command::new("system_profiler").args(["SPUSBDataType"]).output() {
                let out = String::from_utf8_lossy(&output.stdout);
                if out.contains("HackRF") || out.contains("Great Scott Gadgets") {
                    return true;
                }
            }
        }
        false
    }

    /// Configure for GPS L1 C/A reception
    pub fn configure_for_gps(&mut self) -> Result<()> {
        self.set_frequency(GPS_L1_FREQ_HZ)?;
        self.set_sample_rate(GPS_SAMPLE_RATE_HZ)?;
        Ok(())
    }

    /// Configure for FM RDS reception (center freq = FM station + RDS subcarrier)
    pub fn configure_for_fm_rds(&mut self, fm_center_mhz: u64) -> Result<()> {
        self.set_frequency(fm_center_mhz * 1_000_000)?;
        self.set_sample_rate(FM_RDS_SAMPLE_RATE_HZ)?;
        Ok(())
    }
}

impl SdrDevice for HackRFDevice {
    fn initialize(&mut self) -> Result<()> {
        // TODO: Initialize HackRF device
        // - Open device via libhackrf
        // - Set default parameters
        // - Verify device is working
        
        // For now, return error (requires hardware)
        Err(anyhow::anyhow!("HackRF device not available (requires hardware)"))
    }
    
    fn set_frequency(&mut self, frequency_hz: u64) -> Result<()> {
        self.frequency_hz = frequency_hz;
        // TODO: Set frequency on HackRF device
        Ok(())
    }
    
    fn set_sample_rate(&mut self, sample_rate_hz: u64) -> Result<()> {
        self.sample_rate_hz = sample_rate_hz;
        // TODO: Set sample rate on HackRF device
        Ok(())
    }
    
    fn start_rx(&mut self) -> Result<()> {
        // TODO: Start receiving on HackRF
        self.is_running = true;
        Ok(())
    }
    
    fn stop_rx(&mut self) -> Result<()> {
        // TODO: Stop receiving on HackRF
        self.is_running = false;
        Ok(())
    }
    
    fn read_samples(&mut self, _buffer: &mut [u8]) -> Result<usize> {
        // TODO: Read samples from HackRF
        // For now, return 0 (requires hardware)
        Ok(0)
    }
    
    fn is_available(&self) -> bool {
        Self::check_availability()
    }
    
    fn device_name(&self) -> &str {
        "HackRF One"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_hackrf_availability() {
        // Without hardware, should return false
        assert!(!HackRFDevice::check_availability());
    }
}
