//! GPS Decoder
//!
//! Decodes gateway information from GPS frames.

use crate::discovery::GatewayInfo;
use crate::discovery::channels::gps::{GnssFrame, ParityEncoder};
use anyhow::{Context, Result};
use serde_json;
use std::collections::HashMap;

/// GPS decoder for gateway information
pub struct GpsDecoder {
    /// Buffer for collecting frames
    frame_buffer: HashMap<(u8, u8), GnssFrame>, // (PRN, Subframe) -> Frame
    /// Collected data chunks
    data_chunks: Vec<Vec<u8>>,
}

impl GpsDecoder {
    /// Create new GPS decoder
    pub fn new() -> Self {
        Self {
            frame_buffer: HashMap::new(),
            data_chunks: Vec::new(),
        }
    }
    
    /// Process a GPS frame and extract data
    pub fn process_frame(&mut self, frame: GnssFrame) -> Result<()> {
        let key = (frame.prn, frame.subframe);
        
        // Store frame
        self.frame_buffer.insert(key, frame);
        
        // Try to extract data from this frame
        self.extract_data_from_frame(&frame)?;
        
        Ok(())
    }
    
    /// Extract data from a single frame
    fn extract_data_from_frame(&mut self, frame: &GnssFrame) -> Result<()> {
        // Extract from Handover Word parity bits
        let parity_data = ParityEncoder::decode_from_parity(
            frame.handover_word,
            frame.prn
        )?;
        
        // Extract from telemetry reserved bits
        let tlm_data = ParityEncoder::decode_from_telemetry(
            frame.telemetry_word
        )?;
        
        // Combine data
        let mut chunk = parity_data;
        chunk.extend_from_slice(&tlm_data);
        
        // Store chunk (indexed by subframe)
        if frame.subframe as usize <= self.data_chunks.len() {
            self.data_chunks.resize(frame.subframe as usize + 1, Vec::new());
        }
        self.data_chunks[frame.subframe as usize - 1] = chunk;
        
        Ok(())
    }
    
    /// Try to decode gateway information from collected frames
    pub fn decode_gateway_info(&self) -> Result<GatewayInfo> {
        // Combine all data chunks
        let mut combined_data = Vec::new();
        for chunk in &self.data_chunks {
            combined_data.extend_from_slice(chunk);
        }
        
        // Try to find valid JSON in the data
        // Gateway info is JSON-encoded
        let gateway: GatewayInfo = serde_json::from_slice(&combined_data)
            .context("Failed to decode gateway info from GPS frames")?;
        
        Ok(gateway)
    }
    
    /// Check if enough frames collected to decode
    pub fn has_complete_data(&self) -> bool {
        // Need at least a few frames to decode gateway info
        self.frame_buffer.len() >= 5
    }
    
    /// Clear collected data
    pub fn clear(&mut self) {
        self.frame_buffer.clear();
        self.data_chunks.clear();
    }
}

impl Default for GpsDecoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_gps_decoder_creation() {
        let decoder = GpsDecoder::new();
        assert!(decoder.frame_buffer.is_empty());
    }
    
    #[test]
    fn test_process_frame() {
        let mut decoder = GpsDecoder::new();
        let frame = GnssFrame::new(1);
        
        // Should not error
        assert!(decoder.process_frame(frame).is_ok());
    }
}
