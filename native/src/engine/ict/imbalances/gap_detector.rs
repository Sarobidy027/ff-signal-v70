use crate::types::Candle;
use super::Imbalance;

/// Détection des gaps de prix entre les sessions
pub fn find_gaps(candles: &[Candle]) -> Vec<Imbalance> {
    let mut gaps = Vec::new();
    if candles.len() < 2 { return gaps; }
    
    for i in 1..candles.len() {
        let prev = &candles[i - 1];
        let curr = &candles[i];
        
        // Gap haussier : le low actuel > le high précédent
        if curr.low > prev.high {
            let gap_size = curr.low - prev.high;
            let threshold = prev.high * 0.0005; // 0.05% minimum
            
            if gap_size > threshold {
                gaps.push(Imbalance {
                    index: i,
                    high: curr.low,
                    low: prev.high,
                    imbalance_type: "GAP".into(),
                    direction: "BULLISH".into(),
                });
            }
        }
        
        // Gap baissier : le high actuel < le low précédent
        if curr.high < prev.low {
            let gap_size = prev.low - curr.high;
            let threshold = prev.low * 0.0005;
            
            if gap_size > threshold {
                gaps.push(Imbalance {
                    index: i,
                    high: prev.low,
                    low: curr.high,
                    imbalance_type: "GAP".into(),
                    direction: "BEARISH".into(),
                });
            }
        }
    }
    
    gaps
}