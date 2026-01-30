//! DTV Custom Descriptor Support
//!
//! MPEG-TS private/custom descriptors for gateway discovery data.
//! Descriptor tag 0x80-0xFE are user-defined (DVB/ATSC).

use anyhow::{Context, Result};

/// LumenLink custom descriptor tag (private use)
pub const LUMENLINK_DESCRIPTOR_TAG: u8 = 0x80;

/// DTV custom descriptor for gateway data
#[derive(Debug, Clone)]
pub struct DtvCustomDescriptor {
    /// Descriptor tag (0x80 = LumenLink)
    pub tag: u8,
    /// Descriptor length
    pub length: u8,
    /// Descriptor data (gateway info, etc.)
    pub data: Vec<u8>,
}

impl DtvCustomDescriptor {
    /// Create LumenLink gateway descriptor
    pub fn lumenlink(data: Vec<u8>) -> Self {
        let length = data.len().min(254) as u8;
        Self {
            tag: LUMENLINK_DESCRIPTOR_TAG,
            length,
            data: data.into_iter().take(length as usize).collect(),
        }
    }

    /// Encode descriptor to bytes (tag + length + data)
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![self.tag, self.length];
        bytes.extend_from_slice(&self.data);
        bytes
    }

    /// Decode descriptor from bytes
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        if data.len() < 2 {
            return Err(anyhow::anyhow!("Descriptor too short"));
        }
        let tag = data[0];
        let length = data[1] as usize;
        if data.len() < 2 + length {
            return Err(anyhow::anyhow!("Descriptor length mismatch"));
        }
        Ok(Self {
            tag,
            length: length as u8,
            data: data[2..2 + length].to_vec(),
        })
    }

    /// Check if this is a LumenLink descriptor
    pub fn is_lumenlink(&self) -> bool {
        self.tag == LUMENLINK_DESCRIPTOR_TAG
    }
}

/// Parse descriptors from descriptor loop (tag-length-value format)
pub fn parse_descriptor_loop(data: &[u8]) -> Result<Vec<DtvCustomDescriptor>> {
    let mut descriptors = Vec::new();
    let mut offset = 0;

    while offset + 2 <= data.len() {
        let tag = data[offset];
        let length = data[offset + 1] as usize;
        offset += 2;

        if offset + length > data.len() {
            break;
        }

        if tag >= 0x80 {
            let desc = DtvCustomDescriptor::from_bytes(&data[offset - 2..offset + length])?;
            descriptors.push(desc);
        }

        offset += length;
    }

    Ok(descriptors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lumenlink_descriptor() {
        let data = b"gateway_info";
        let desc = DtvCustomDescriptor::lumenlink(data.to_vec());
        assert_eq!(desc.tag, LUMENLINK_DESCRIPTOR_TAG);
        assert!(desc.is_lumenlink());

        let bytes = desc.to_bytes();
        let decoded = DtvCustomDescriptor::from_bytes(&bytes).unwrap();
        assert_eq!(decoded.data, desc.data);
    }
}
