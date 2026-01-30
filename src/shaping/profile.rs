//! Traffic Profiles
//!
//! Defines traffic patterns to mimic legitimate applications.

use serde::{Deserialize, Serialize};

/// Traffic profile for mimicking applications
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficProfile {
    /// Profile ID
    pub id: u8,
    /// Profile name
    pub name: String,
    /// Target application to mimic
    pub mimic_target: String,
    /// Packet size distribution (mean, std_dev)
    pub packet_size_mean: u16,
    pub packet_size_std: u16,
    /// Inter-arrival time (milliseconds)
    pub inter_arrival_ms: u16,
    /// Burst probability
    pub burst_probability: f32,
    /// Allow silence periods
    pub silence_allowed: bool,
}

impl TrafficProfile {
    /// Zoom video call profile
    pub fn zoom_profile() -> Self {
        Self {
            id: 1,
            name: "zoom_video_call".to_string(),
            mimic_target: "zoom".to_string(),
            packet_size_mean: 1200,
            packet_size_std: 150,
            inter_arrival_ms: 20,
            burst_probability: 0.10,
            silence_allowed: false,
        }
    }
    
    /// Netflix streaming profile
    pub fn netflix_profile() -> Self {
        Self {
            id: 2,
            name: "netflix_streaming".to_string(),
            mimic_target: "netflix".to_string(),
            packet_size_mean: 1400,
            packet_size_std: 100,
            inter_arrival_ms: 16,
            burst_probability: 0.15,
            silence_allowed: true,
        }
    }
    
    /// Apple iCloud sync profile
    pub fn icloud_profile() -> Self {
        Self {
            id: 3,
            name: "icloud_sync".to_string(),
            mimic_target: "icloud".to_string(),
            packet_size_mean: 1300,
            packet_size_std: 200,
            inter_arrival_ms: 50,
            burst_probability: 0.05,
            silence_allowed: true,
        }
    }
}
