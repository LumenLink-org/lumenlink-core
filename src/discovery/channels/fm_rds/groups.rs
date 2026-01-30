//! RDS Group Structures
//!
//! Represents RDS groups (0A, 2A, 4A) for embedding gateway information.

use anyhow::Result;

/// RDS Group Type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupType {
    /// Group 0A: Basic tuning and switching information
    Type0A,
    /// Group 2A: Radio Text (64 characters)
    Type2A,
    /// Group 4A: Clock Time and date
    Type4A,
}

/// RDS Group structure
pub struct RdsGroup {
    /// Group type
    pub group_type: GroupType,
    /// Program ID (PI) - 16 bits
    pub program_id: u16,
    /// Program Type (PTY) - 5 bits
    pub program_type: u8,
    /// Group data (varies by type)
    pub data: Vec<u8>,
}

impl RdsGroup {
    /// Create Group 0A (Basic tuning)
    pub fn type0a(program_id: u16, program_type: u8) -> Self {
        Self {
            group_type: GroupType::Type0A,
            program_id,
            program_type,
            data: Vec::new(),
        }
    }
    
    /// Create Group 2A (Radio Text)
    pub fn type2a(text: &str) -> Self {
        // RDS Radio Text is 64 characters max
        let mut text_bytes = text.as_bytes().to_vec();
        text_bytes.truncate(64);
        
        Self {
            group_type: GroupType::Type2A,
            program_id: 0,
            program_type: 0,
            data: text_bytes,
        }
    }
    
    /// Create Group 4A (Clock Time)
    pub fn type4a(program_id: u16, minutes: u16, hours: u8, day: u8, month: u8, year: u8) -> Self {
        // Encode time data
        let mut data = Vec::new();
        data.push(minutes as u8);
        data.push((minutes >> 8) as u8);
        data.push(hours);
        data.push(day);
        data.push(month);
        data.push(year);
        
        Self {
            group_type: GroupType::Type4A,
            program_id,
            program_type: 0,
            data,
        }
    }
    
    /// Encode group to RDS block format
    pub fn to_blocks(&self) -> Vec<u16> {
        let mut blocks = Vec::new();
        
        // Block 1: PI code
        blocks.push(self.program_id);
        
        // Block 2: Group type and PTY
        let block2 = ((self.group_type as u16) << 11) | ((self.program_type as u16) << 6);
        blocks.push(block2);
        
        // Block 3 & 4: Group-specific data
        match self.group_type {
            GroupType::Type0A => {
                // Program Service name (PS) - 8 characters
                let ps_data = if self.data.len() >= 8 {
                    &self.data[0..8]
                } else {
                    &self.data
                };
                let block3 = u16::from_be_bytes([ps_data[0], ps_data[1]]);
                let block4 = u16::from_be_bytes([ps_data[2], ps_data[3]]);
                blocks.push(block3);
                blocks.push(block4);
            }
            GroupType::Type2A => {
                // Radio Text - split across multiple groups
                // Each group carries 4 characters
                if self.data.len() >= 4 {
                    let block3 = u16::from_be_bytes([self.data[0], self.data[1]]);
                    let block4 = u16::from_be_bytes([self.data[2], self.data[3]]);
                    blocks.push(block3);
                    blocks.push(block4);
                } else {
                    blocks.push(0);
                    blocks.push(0);
                }
            }
            GroupType::Type4A => {
                // Clock Time data
                if self.data.len() >= 4 {
                    let block3 = u16::from_be_bytes([self.data[0], self.data[1]]);
                    let block4 = u16::from_be_bytes([self.data[2], self.data[3]]);
                    blocks.push(block3);
                    blocks.push(block4);
                } else {
                    blocks.push(0);
                    blocks.push(0);
                }
            }
        }
        
        blocks
    }
    
    /// Decode RDS blocks to group
    pub fn from_blocks(blocks: &[u16]) -> Result<Self> {
        if blocks.len() < 4 {
            return Err(anyhow::anyhow!("Invalid RDS block count"));
        }
        
        let program_id = blocks[0];
        let block2 = blocks[1];
        let group_type_code = (block2 >> 11) & 0x1F;
        let program_type = ((block2 >> 6) & 0x1F) as u8;
        
        let group_type = match group_type_code {
            0 => GroupType::Type0A,
            2 => GroupType::Type2A,
            4 => GroupType::Type4A,
            _ => return Err(anyhow::anyhow!("Unsupported group type")),
        };
        
        let mut data = Vec::new();
        data.extend_from_slice(&blocks[2].to_be_bytes());
        data.extend_from_slice(&blocks[3].to_be_bytes());
        
        Ok(Self {
            group_type,
            program_id,
            program_type,
            data,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_rds_group_type0a() {
        let group = RdsGroup::type0a(0x1234, 5);
        assert_eq!(group.group_type, GroupType::Type0A);
        assert_eq!(group.program_id, 0x1234);
    }
    
    #[test]
    fn test_rds_group_type2a() {
        let group = RdsGroup::type2a("Test Radio Text");
        assert_eq!(group.group_type, GroupType::Type2A);
        assert!(!group.data.is_empty());
    }
    
    #[test]
    fn test_rds_group_encoding() {
        let group = RdsGroup::type0a(0x1234, 5);
        let blocks = group.to_blocks();
        assert_eq!(blocks.len(), 4);
        assert_eq!(blocks[0], 0x1234);
    }
    
    #[test]
    fn test_rds_group_decoding() {
        let original = RdsGroup::type0a(0x1234, 5);
        let blocks = original.to_blocks();
        let decoded = RdsGroup::from_blocks(&blocks).unwrap();
        
        assert_eq!(decoded.program_id, original.program_id);
        assert_eq!(decoded.group_type, original.group_type);
    }
}
