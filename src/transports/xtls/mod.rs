//! XTLS-Reality Transport Module
//!
//! Implements XTLS with Reality protocol to mimic Apple/Microsoft TLS fingerprints.

pub mod client;
pub mod connection;
pub mod reality;
pub mod fingerprint;
pub mod config;

pub use client::XtlsClient;
pub use connection::XtlsConnection;
pub use reality::RealityProtocol;
pub use fingerprint::{TlsFingerprint, FingerprintTarget};
pub use config::XtlsConfig;
