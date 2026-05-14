use crate::types::Candle;
use super::Imbalance;

/// Fair Value Gap : écart entre le prix d'une bougie et la bougie suivante
/// qui n'est pas comblé immédiatement
pub fn find_fvgs(candles: &[Candle]) -> Vec<Imbalance> {
    let mut fvgs = Vec::new();
    if candles.len() < 3 { return fvgs; }
    
    for i in 1..candles.len() - 1 {
        let prev = &candles[i - 1];
        let curr = &candles[i];
        let next = &candles[i + 1];
        
        // FVG haussier : le low de la bougie i+1 > le high de la bougie i-1
        if next.low > prev.high {
            let gap_high = next.low;
            let gap_low = prev.high;
            let gap_size = gap_high - gap_low;
            
            // Le gap doit être significatif (> 0.1% du prix)
            if gap_size > prev.high * 0.001 {
                fvgs.push(Imbalance {
                    index: i,
                    high: gap_high,
                    low: gap_low,
                    imbalance_type: "FVG".into(),
                    direction: "BULLISH".into(),
                });
            }
        }
        
        // FVG baissier : le high de la bougie i+1 < le low de la bougie i-1
        if next.high < prev.low {
            let gap_high = prev.low;
            let gap_low = next.high;
            let gap_size = gap_high - gap_low;
            
            if gap_size > prev.low * 0.001 {
                fvgs.push(Imbalance {
                    index: i,
                    high: gap_high,
                    low: gap_low,
                    imbalance_type: "FVG".into(),
                    direction: "BEARISH".into(),
                });
            }
        }
    }
    
    fvgs
}