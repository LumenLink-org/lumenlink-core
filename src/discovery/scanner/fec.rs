//! Forward Error Correction (FEC) Decoding
//!
//! Reed-Solomon error correction for corrupted gateway discovery data.

use anyhow::{Context, Result};

/// Reed-Solomon decoder for error correction
pub struct ReedSolomonDecoder {
    /// Number of data shards
    data_shards: usize,
    /// Number of parity shards
    parity_shards: usize,
}

impl ReedSolomonDecoder {
    /// Create new Reed-Solomon decoder
    pub fn new(data_shards: usize, parity_shards: usize) -> Self {
        Self {
            data_shards,
            parity_shards,
        }
    }

    /// Create with standard parameters (10 data, 4 parity) - can recover 4 missing shards
    pub fn standard() -> Self {
        Self::new(10, 4)
    }

    /// Decode data with error correction using Reed-Solomon erasure
    #[cfg(feature = "fec")]
    pub fn decode(&self, encoded_data: &[u8]) -> Result<Vec<u8>> {
        use reed_solomon_erasure::galois_8::ReedSolomon;

        let total_shards = self.data_shards + self.parity_shards;
        let shard_size = (encoded_data.len() + total_shards - 1) / total_shards;

        if shard_size == 0 {
            return Err(anyhow::anyhow!("Encoded data too short"));
        }

        let rs = ReedSolomon::new(self.data_shards, self.parity_shards)
            .map_err(|e| anyhow::anyhow!("Reed-Solomon init: {:?}", e))?;

        let mut shards: Vec<Option<Vec<u8>>> = (0..total_shards)
            .map(|i| {
                let start = i * shard_size;
                let end = (start + shard_size).min(encoded_data.len());
                if start < encoded_data.len() {
                    let mut shard = encoded_data[start..end].to_vec();
                    shard.resize(shard_size, 0);
                    Some(shard)
                } else {
                    None
                }
            })
            .collect();

        let present = shards.iter().filter(|s| s.is_some()).count();
        if present < self.data_shards {
            return Err(anyhow::anyhow!(
                "Not enough shards to reconstruct (have {}, need {})",
                present,
                self.data_shards
            ));
        }

        rs.reconstruct(&mut shards)
            .map_err(|e| anyhow::anyhow!("Reed-Solomon reconstruct: {:?}", e))?;

        let data_len = self.data_shards * shard_size;
        let mut result: Vec<u8> = shards
            .into_iter()
            .take(self.data_shards)
            .filter_map(|s| s)
            .flat_map(|v| v)
            .collect();
        result.truncate(data_len.min(encoded_data.len()));
        Ok(result)
    }

    /// Decode data (fallback when FEC feature disabled)
    #[cfg(not(feature = "fec"))]
    pub fn decode(&self, encoded_data: &[u8]) -> Result<Vec<u8>> {
        if encoded_data.len() < self.data_shards {
            return Err(anyhow::anyhow!("Encoded data too short"));
        }
        let total_shards = self.data_shards + self.parity_shards;
        let shard_size = (encoded_data.len() + total_shards - 1) / total_shards;
        let data_len = self.data_shards * shard_size;
        Ok(encoded_data[..data_len.min(encoded_data.len())].to_vec())
    }

    /// Check if data can be corrected (enough shards present)
    pub fn can_correct(&self, encoded_data: &[u8]) -> bool {
        let total_shards = self.data_shards + self.parity_shards;
        let shard_size = (encoded_data.len() + total_shards - 1) / total_shards;
        shard_size > 0 && encoded_data.len() >= self.data_shards * shard_size
    }
}

impl Default for ReedSolomonDecoder {
    fn default() -> Self {
        Self::standard()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reed_solomon_decoder_creation() {
        let decoder = ReedSolomonDecoder::standard();
        assert_eq!(decoder.data_shards, 10);
        assert_eq!(decoder.parity_shards, 4);
    }

    #[test]
    fn test_decode() {
        let decoder = ReedSolomonDecoder::standard();
        let data = vec![1u8; 140];
        let decoded = decoder.decode(&data).unwrap();
        assert!(!decoded.is_empty());
    }
}
