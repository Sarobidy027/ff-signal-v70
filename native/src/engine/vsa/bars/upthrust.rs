use crate::types::Candle;
use super::super::models::BarAnalysis;

/// Upthrust bar : bougie avec mèche haute longue, clôture en bas
/// Signal baissier indiquant une distribution
pub fn detect(candles: &[Candle]) -> Vec<BarAnalysis> {
    let mut upthrusts = Vec::new();
    if candles.len() < 10 { return upthrusts; }
    
    for i in 3..candles.len() {
        let curr = &candles[i];
        let prev = &candles[i - 1];
        
        let range = curr.high - curr.low;
        if range <= 0.0 { continue; }
        
        let body = (curr.close - curr.open).abs();
        let upper_wick = curr.high - curr.close.max(curr.open);
        let lower_wick = curr.close.min(curr.open) - curr.low;
        
        // Upthrust : longue mèche haute, petit corps, clôture basse
        if upper_wick > body * 2.0 && upper_wick > range * 0.5 {
            // Le prix doit avoir monté avant (contexte haussier)
            if prev.close > prev.open && curr.close < curr.open {
                let strength = calculate_upthrust_strength(curr);
                
                upthrusts.push(BarAnalysis {
                    bar_type: "UPTHRUST".into(),
                    index: i,
                    price: curr.high,
                    strength,
                });
            }
        }
    }
    
    upthrusts
}

fn calculate_upthrust_strength(candle: &Candle) -> f64 {
    let range = candle.high - candle.low;
    if range <= 0.0 { return 0.0; }
    
    let upper_wick = candle.high - candle.close.max(candle.open);
    let close_position = (candle.high - candle.close) / range;
    
    (upper_wick / range * 0.5 + close_position * 0.3 + 0.2).min(1.0)
}