use crate::types::Candle;
use super::LiquidityPool;

/// Détection des Equal Highs et Equal Lows (pools de liquidité)
pub fn find_liquidity_pools(candles: &[Candle]) -> Vec<LiquidityPool> {
    let mut pools = Vec::new();
    if candles.len() < 5 { return pools; }
    
    // Fenêtre glissante pour détecter des niveaux égaux
    let tolerance = 0.0001; // tolérance pour considérer deux prix comme égaux
    
    for i in 0..candles.len() - 3 {
        let window = &candles[i..(i + 4).min(candles.len())];
        
        // Chercher Equal Highs
        let mut high_count = 0;
        let ref_high = window[0].high;
        for candle in window.iter() {
            if (candle.high - ref_high).abs() < tolerance {
                high_count += 1;
            }
        }
        
        if high_count >= 2 {
            pools.push(LiquidityPool {
                index: i,
                price: ref_high,
                pool_type: "EQUAL_HIGHS".into(),
                count: high_count,
            });
        }
        
        // Chercher Equal Lows
        let mut low_count = 0;
        let ref_low = window[0].low;
        for candle in window.iter() {
            if (candle.low - ref_low).abs() < tolerance {
                low_count += 1;
            }
        }
        
        if low_count >= 2 {
            pools.push(LiquidityPool {
                index: i,
                price: ref_low,
                pool_type: "EQUAL_LOWS".into(),
                count: low_count,
            });
        }
    }
    
    pools
}