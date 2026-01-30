//! Parasite Protocol Module
//!
//! HTTP header smuggling to hide encrypted data in CDN requests.

pub mod client;
pub mod connection;
pub mod encoder;
pub mod config;

pub use client::ParasiteClient;
pub use connection::ParasiteConnection;
pub use encoder::HeaderEncoder;
pub use config::ParasiteConfig;
