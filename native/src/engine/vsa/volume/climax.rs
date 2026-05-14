use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct ClimaxInfo {
    pub index: usize,
    pub climax_type: String, // "BUYING_CLIMAX", "SELLING_CLIMAX"
    pub price: f64,
    pub volume_ratio: f64,
    pub reversal_probability: f64,
}

/// Détection des climax de volume VSA
pub fn detect_climax(candles: &[Candle]) -> Vec<ClimaxInfo> {
    let mut climaxes = Vec::new();
    if candles.len() < 30 { return climaxes; }
    
    let avg_volume: f64 = candles.iter()
        .map(|c| c.volume).sum::<f64>() / candles.len() as f64;
    
    if avg_volume <= 0.0 { return climaxes; }
    
    for i in 10..candles.len() - 5 {
        let curr = &candles[i];
        let volume_ratio = curr.volume / avg_volume;
        
        // Volume extrême (4x la moyenne)
        if volume_ratio < 4.0 { continue; }
        
        let next_5 = &candles[i + 1..(i + 6).min(candles.len())];
        if next_5.len() < 3 { continue; }
        
        let range = curr.high - curr.low;
        if range <= 0.0 { continue; }
        
        let body = (curr.close - curr.open).abs();
        let upper_wick = curr.high - curr.close.max(curr.open);
        
        // Buying Climax : tendance haussière, volume extrême, clôture dans le bas
        if curr.close < curr.high * 0.9 && body < range * 0.5 {
            let reversal = next_5.iter().any(|c| c.close < curr.close * 0.99);
            
            if reversal {
                climaxes.push(ClimaxInfo {
                    index: i,
                    climax_type: "BUYING_CLIMAX".into(),
                    price: curr.high,
                    volume_ratio,
                    reversal_probability: 0.7 + (upper_wick / range).min(0.3),
                });
            }
        }
        
        // Selling Climax : tendance baissière, volume extrême, clôture dans le haut
        let lower_wick = curr.close.min(curr.open) - curr.low;
        
        if curr.close > curr.low * 1.1 && body < range * 0.5 {
            let reversal = next_5.iter().any(|c| c.close > curr.close * 1.01);
            
            if reversal {
                climaxes.push(ClimaxInfo {
                    index: i,
                    climax_type: "SELLING_CLIMAX".into(),
                    price: curr.low,
                    volume_ratio,
                    reversal_probability: 0.7 + (lower_wick / range).min(0.3),
                });
            }
        }
    }
    
    climaxes
}