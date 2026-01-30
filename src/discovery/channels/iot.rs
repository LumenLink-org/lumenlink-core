//! IoT Protocols Discovery Channels
//!
//! Discovers gateways by decoding information embedded in MQTT and CoAP messages.

mod iot;
pub use iot::*;

use crate::discovery::{GatewayInfo, DiscoveryChannel};

/// MQTT discovery channel (re-exported)
pub use iot::MqttDiscoveryChannel;

/// CoAP discovery channel (re-exported)
pub use iot::CoapDiscoveryChannel;
