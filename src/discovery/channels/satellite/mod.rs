//! Satellite API Discovery Channel Module
//!
//! Discovers gateways by decoding information embedded in satellite API responses.

pub mod starlink;
pub mod iridium;
pub mod inmarsat;
pub mod decoder;

pub use decoder::SatelliteDecoder;
pub use starlink::StarlinkDiscoveryChannel;
pub use iridium::IridiumDiscoveryChannel;
pub use inmarsat::InmarsatDiscoveryChannel;
