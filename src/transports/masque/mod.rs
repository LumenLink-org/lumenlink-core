//! MASQUE Transport Module (RFC 9298)
//!
//! Implements HTTP/3 UDP tunneling to mimic Apple iCloud Private Relay.

pub mod client;
pub mod connection;
pub mod config;

pub use client::MasqueClient;
pub use connection::MasqueConnection;
pub use config::MasqueConfig;
