//! Security Module
//!
//! Security features:
//! - Burner identity rotation
//! - Compromise detection
//! - Auto-wipe functionality

pub mod burner;
pub mod compromise;

pub use burner::BurnerIdentity;
pub use compromise::CompromiseDetector;
