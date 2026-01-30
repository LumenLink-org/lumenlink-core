//! GPS/GNSS Discovery Channel Module
//!
//! Embeds gateway information in GPS L1 C/A signals without affecting navigation accuracy.

pub mod encoder;
pub mod decoder;
pub mod frame;
pub mod parity;

pub use encoder::GpsEncoder;
pub use decoder::GpsDecoder;
pub use frame::GnssFrame;
