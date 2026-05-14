use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct StoppingVolume {
    pub index: usize,
    pub price: f64,
    pub volume_ratio: f64,
    pub direction: String, // "BULLISH_STOPPING", "BEARISH_STOPPING"
    pub confidence: f64,
}

/// Détection des stopping volumes : volume massif qui arrête le mouvement
pub fn detect_stopping(candles: &[Candle]) -> Vec<StoppingVolume> {
    let mut stoppings = Vec::new();
    if candles.len() < 20 { return stoppings; }
    
    let avg_volume: f64 = candles.iter()
        .map(|c| c.volume).sum::<f64>() / candles.len() as f64;
    
    if avg_volume <= 0.0 { return stoppings; }
    
    for i in 3..candles.len() {
        let prev_candles = &candles[i - 3..i];
        let curr = &candles[i];
        
        let prev_trend = prev_candles[2].close - prev_candles[0].close;
        let volume_ratio = curr.volume / avg_volume;
        
        // Volume au moins 2.5x la moyenne
        if volume_ratio < 2.5 { continue; }
        
        let body = (curr.close - curr.open).abs();
        let range = curr.high - curr.low;
        
        if range <= 0.0 { continue; }
        
        let lower_wick = curr.close.min(curr.open) - curr.low;
        let upper_wick = curr.high - curr.close.max(curr.open);
        
        // Stopping volume haussier : tendance baissière + volume massif + longue mèche basse
        if prev_trend < 0.0 && lower_wick > body * 1.5 && curr.close > curr.open {
            let confidence = calculate_stopping_confidence(curr, volume_ratio, "BULLISH");
            
            stoppings.push(StoppingVolume {
                index: i,
                price: curr.low,
                volume_ratio,
                direction: "BULLISH_STOPPING".into(),
                confidence,
            });
        }
        
        // Stopping volume baissier : tendance haussière + volume massif + longue mèche haute
        if prev_trend > 0.0 && upper_wick > body * 1.5 && curr.close < curr.open {
            let confidence = calculate_stopping_confidence(curr, volume_ratio, "BEARISH");
            
            stoppings.push(StoppingVolume {
                index: i,
                price: curr.high,
                volume_ratio,
                direction: "BEARISH_STOPPING".into(),
                confidence,
            });
        }
    }
    
    stoppings
}

fn calculate_stopping_confidence(candle: &Candle, volume_ratio: f64, direction: &str) -> f64 {
    let range = candle.high - candle.low;
    if range <= 0.0 { return 0.3; }
    
    let wick_ratio = match direction {
        "BULLISH" => (candle.close.min(candle.open) - candle.low) / range,
        "BEARISH" => (candle.high - candle.close.max(candle.open)) / range,
        _ => 0.0,
    };
    
    let volume_score = (volume_ratio / 5.0).min(1.0);
    
    (wick_ratio * 0.5 + volume_score * 0.3 + 0.2).min(1.0)
}