//! Transport Layer
//!
//! Implements multiple transport protocols for censorship resistance:
//! - MASQUE (HTTP/3) - Mimics Apple iCloud Private Relay
//! - XTLS-Reality - Mimics Apple/Microsoft TLS
//! - Parasite Protocol - HTTP header smuggling
//! - SSH/Obfuscated-SSH - Standard VPN fallback
//! - Transport Selector - Race-to-connect logic

pub mod masque;
pub mod xtls;
pub mod parasite;
pub mod ssh;
pub mod selector;

pub use selector::{TransportSelector, TransportPriority, Transport};
pub use masque::{MasqueTransport, MasqueConnection};
pub use xtls::{XtlsTransport, XtlsConnection};
pub use parasite::{ParasiteTransport, ParasiteConnection};
pub use ssh::{SshTransport, SshConnection};

use std::net::SocketAddr;
use anyhow::Result;

/// Transport connection trait
#[async_trait::async_trait]
pub trait Connection: Send + Sync {
    /// Send data through the connection
    async fn send(&mut self, data: &[u8]) -> Result<()>;
    
    /// Receive data from the connection
    async fn recv(&mut self) -> Result<Vec<u8>>;
    
    /// Close the connection
    async fn close(self) -> Result<()>;
}
