//! Power Line Communication Discovery Channel Module
//!
//! Embeds gateway information in PLC signals as fake smart meter readings.

pub mod encoder;
pub mod decoder;
pub mod g3_plc;
pub mod frame;

pub use encoder::PlcEncoder;
pub use decoder::PlcDecoder;
pub use g3_plc::{G3Plc, CenelecBand};
pub use frame::{PlcFrame, FrameControl, PlcAddressing};
