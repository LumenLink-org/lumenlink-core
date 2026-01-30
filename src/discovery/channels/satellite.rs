//! Satellite API Discovery Channels
//!
//! Discovers gateways by decoding information embedded in satellite API responses.

mod satellite;
pub use satellite::*;

use crate::discovery::{GatewayInfo, DiscoveryChannel};

/// Starlink discovery channel (re-exported)
pub use satellite::StarlinkDiscoveryChannel;

/// Iridium discovery channel (re-exported)
pub use satellite::IridiumDiscoveryChannel;

/// Inmarsat discovery channel (re-exported)
pub use satellite::InmarsatDiscoveryChannel;
