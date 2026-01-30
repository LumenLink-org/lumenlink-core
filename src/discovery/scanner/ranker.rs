//! Gateway Ranking
//!
//! Ranks gateways by reliability, freshness, and channel diversity.

use crate::discovery::GatewayInfo;
use std::cmp::Ordering;

/// Gateway ranker
pub struct GatewayRanker {
    /// Ranking strategy
    strategy: RankingStrategy,
}

/// Ranking strategy
#[derive(Debug, Clone, Copy)]
pub enum RankingStrategy {
    /// Rank by number of discovery channels (more channels = higher rank)
    ByChannelCount,
    /// Rank by freshness (newer = higher rank)
    ByFreshness,
    /// Rank by combined score (channels + freshness)
    Combined,
}

impl GatewayRanker {
    /// Create new ranker
    pub fn new() -> Self {
        Self {
            strategy: RankingStrategy::Combined,
        }
    }
    
    /// Create with specific strategy
    pub fn with_strategy(strategy: RankingStrategy) -> Self {
        Self { strategy }
    }
    
    /// Rank gateways
    pub fn rank(&self, mut gateways: Vec<GatewayInfo>) -> Vec<GatewayInfo> {
        match self.strategy {
            RankingStrategy::ByChannelCount => {
                gateways.sort_by(|a, b| {
                    b.discovery_channels.len().cmp(&a.discovery_channels.len())
                });
                gateways
            }
            RankingStrategy::ByFreshness => {
                gateways.sort_by(|a, b| {
                    b.discovered_at.cmp(&a.discovered_at)
                });
                gateways
            }
            RankingStrategy::Combined => {
                gateways.sort_by(|a, b| {
                    self.compare_combined(a, b)
                });
                gateways
            }
        }
    }
    
    /// Compare gateways using combined scoring
    fn compare_combined(&self, a: &GatewayInfo, b: &GatewayInfo) -> Ordering {
        // Score = (channel_count * 10) + freshness_score
        let score_a = self.calculate_score(a);
        let score_b = self.calculate_score(b);
        
        score_b.cmp(&score_a) // Higher score = better
    }
    
    /// Calculate combined score for a gateway
    fn calculate_score(&self, gateway: &GatewayInfo) -> i64 {
        // Channel diversity score (more channels = better)
        let channel_score = gateway.discovery_channels.len() as i64 * 10;
        
        // Freshness score (newer = better, max 100 points)
        let age_seconds = chrono::Utc::now()
            .signed_duration_since(gateway.discovered_at)
            .num_seconds();
        let freshness_score = (100 - age_seconds.min(100)).max(0);
        
        // Transport diversity score (more transports = better)
        let transport_score = gateway.transport_types.len() as i64 * 5;
        
        channel_score + freshness_score + transport_score
    }
}

impl Default for GatewayRanker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_rank_by_channel_count() {
        let ranker = GatewayRanker::with_strategy(RankingStrategy::ByChannelCount);
        
        let mut gateway1 = GatewayInfo::new_test(
            "1.2.3.4".to_string(),
            443,
            vec!["masque".to_string()],
        );
        gateway1.discovery_channels = vec!["GPS".to_string()];
        
        let mut gateway2 = GatewayInfo::new_test(
            "5.6.7.8".to_string(),
            443,
            vec!["masque".to_string()],
        );
        gateway2.discovery_channels = vec!["GPS".to_string(), "FM RDS".to_string()];
        
        let gateways = vec![gateway1, gateway2];
        let ranked = ranker.rank(gateways);
        
        // Gateway with more channels should be first
        assert_eq!(ranked[0].discovery_channels.len(), 2);
    }
}
