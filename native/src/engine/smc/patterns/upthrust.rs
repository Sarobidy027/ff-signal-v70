use crate::types::Candle;
use super::super::models::PatternInfo;

/// Upthrust : fausse cassure au-dessus d'une résistance avec retour rapide
pub fn detect(candles: &[Candle]) -> Vec<PatternInfo> {
    let mut upthrusts = Vec::new();
    if candles.len() < 10 { return upthrusts; }
    
    for i in 5..candles.len() {
        let prev_candles = &candles[i - 5..i];
        let curr = &candles[i];
        
        let resistance = prev_candles.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        
        // Le prix casse au-dessus de la résistance
        if curr.high > resistance * 1.001 {
            let wick_size = curr.high - resistance;
            let body = (curr.close - curr.open).abs();
            let body_size = curr.open - curr.close;
            
            // Retour rapide : clôture en-dessous de la résistance avec un corps baissier
            if curr.close < resistance && body_size > 0.0 {
                let strength = calculate_upthrust_strength(wick_size, body, curr);
                
                if strength > 0.5 {
                    upthrusts.push(PatternInfo {
                        pattern_type: "UPTHRUST".into(),
                        index: i,
                        price: resistance,
                        strength,
                    });
                }
            }
        }
    }
    
    upthrusts
}

fn calculate_upthrust_strength(wick: f64, body: f64, candle: &Candle) -> f64 {
    let range = candle.high - candle.low;
    if range <= 0.0 { return 0.0; }
    
    let wick_ratio = wick / range;
    let body_ratio = body / range;
    let close_position = (candle.high - candle.close) / range;
    
    let strength = wick_ratio * 0.4 + body_ratio * 0.2 + close_position * 0.4;
    
    strength.min(1.0)
}