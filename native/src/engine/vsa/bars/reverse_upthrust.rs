use crate::types::Candle;
use super::super::models::BarAnalysis;

/// Reverse Upthrust : bougie avec longue mèche basse dans une tendance baissière
/// Signal haussier indiquant une absorption de la pression vendeuse
pub fn detect(candles: &[Candle]) -> Vec<BarAnalysis> {
    let mut reverse_upthrusts = Vec::new();
    if candles.len() < 10 { return reverse_upthrusts; }
    
    for i in 3..candles.len() {
        let curr = &candles[i];
        let prev_candles = &candles[i - 3..i];
        
        let trend = prev_candles[2].close - prev_candles[0].close;
        
        // Contexte baissier
        if trend >= 0.0 { continue; }
        
        let range = curr.high - curr.low;
        if range <= 0.0 { continue; }
        
        let body = (curr.close - curr.open).abs();
        let lower_wick = curr.close.min(curr.open) - curr.low;
        
        // Reverse Upthrust : longue mèche basse, clôture haute
        if lower_wick > body * 2.0 && lower_wick > range * 0.5 {
            if curr.close > curr.open {
                let strength = calculate_reverse_upthrust_strength(curr);
                
                reverse_upthrusts.push(BarAnalysis {
                    bar_type: "REVERSE_UPTHRUST".into(),
                    index: i,
                    price: curr.low,
                    strength,
                });
            }
        }
    }
    
    reverse_upthrusts
}

fn calculate_reverse_upthrust_strength(candle: &Candle) -> f64 {
    let range = candle.high - candle.low;
    if range <= 0.0 { return 0.0; }
    
    let lower_wick = candle.close.min(candle.open) - candle.low;
    let close_position = (candle.close - candle.low) / range;
    
    (lower_wick / range * 0.5 + close_position * 0.3 + 0.2).min(1.0)
}