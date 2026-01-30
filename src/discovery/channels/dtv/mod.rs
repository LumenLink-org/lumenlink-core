//! Digital TV Discovery Channel Module
//!
//! Embeds gateway information in MPEG Transport Stream signals.

pub mod encoder;
pub mod decoder;
pub mod mpeg_ts;
pub mod adaptation_field;
pub mod descriptor;

pub use encoder::DtvEncoder;
pub use decoder::DtvDecoder;
pub use mpeg_ts::{TsPacket, Pid, pids};
pub use adaptation_field::AdaptationField;
pub use descriptor::{DtvCustomDescriptor, LUMENLINK_DESCRIPTOR_TAG, parse_descriptor_loop};
