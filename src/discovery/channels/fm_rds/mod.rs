//! FM RDS Discovery Channel Module
//!
//! Embeds gateway information in FM RDS (Radio Data System) signals.

pub mod encoder;
pub mod decoder;
pub mod groups;

pub use encoder::FmRdsEncoder;
pub use decoder::FmRdsDecoder;
pub use groups::{RdsGroup, GroupType};
