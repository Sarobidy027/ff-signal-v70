use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct StopHunt {
    pub index: usize,
    pub hunt_type: String, // "LIQUIDITY_GRAB_HIGH", "LIQUIDITY_GRAB_LOW"
    pub price: f64,
    pub wick_percentage: f64,
    pub confidence: f64,
}

/// Détection des stop hunts par analyse des mèches
pub fn find_stop_hunts(candles: &[Candle]) -> Vec<StopHunt> {
    let mut hunts = Vec::new();
    if candles.len() < 10 { return hunts; }
    
    let avg_range = candles.iter()
        .map(|c| c.high - c.low)
        .sum::<f64>() / candles.len() as f64;
    
    for i in 3..candles.len() - 3 {
        let prev_3 = &candles[i - 3..i];
        let curr = &candles[i];
        let next_3 = &candles[i + 1..(i + 4).min(candles.len())];
        
        if next_3.len() < 2 { continue; }
        
        let range = curr.high - curr.low;
        if range <= 0.0 { continue; }
        
        let upper_wick = curr.high - curr.close.max(curr.open);
        let lower_wick = curr.close.min(curr.open) - curr.low;
        let body = (curr.close - curr.open).abs();
        
        let prev_high = prev_3.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let prev_low = prev_3.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        
        // Stop hunt au-dessus : longue mèche supérieure au-delà des hauts précédents
        if upper_wick > body * 1.5 && curr.high > prev_high * 1.001 {
            let wick_pct = upper_wick / range;
            let reversal = next_3.iter().any(|c| c.close < prev_high);
            
            if reversal && wick_pct > 0.4 {
                hunts.push(StopHunt {
                    index: i,
                    hunt_type: "LIQUIDITY_GRAB_HIGH".into(),
                    price: curr.high,
                    wick_percentage: wick_pct,
                    confidence: (wick_pct + 0.4).min(1.0),
                });
            }
        }
        
        // Stop hunt en-dessous : longue mèche inférieure en-dessous des bas précédents
        if lower_wick > body * 1.5 && curr.low < prev_low * 0.999 {
            let wick_pct = lower_wick / range;
            let reversal = next_3.iter().any(|c| c.close > prev_low);
            
            if reversal && wick_pct > 0.4 {
                hunts.push(StopHunt {
                    index: i,
                    hunt_type: "LIQUIDITY_GRAB_LOW".into(),
                    price: curr.low,
                    wick_percentage: wick_pct,
                    confidence: (wick_pct + 0.4).min(1.0),
                });
            }
        }
    }
    
    hunts
}