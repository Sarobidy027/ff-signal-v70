use crate::types::Candle;
use super::super::models::PatternInfo;

/// Spring : fausse cassure sous un support avec retour rapide
pub fn detect(candles: &[Candle]) -> Vec<PatternInfo> {
    let mut springs = Vec::new();
    if candles.len() < 10 { return springs; }
    
    for i in 5..candles.len() {
        let prev_candles = &candles[i - 5..i];
        let curr = &candles[i];
        
        let support = prev_candles.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        
        // Le prix casse sous le support
        if curr.low < support * 0.999 {
            let wick_size = support - curr.low;
            let body = (curr.close - curr.open).abs();
            let body_size = curr.close - curr.open;
            
            // Retour rapide : clôture au-dessus du support avec un corps haussier
            if curr.close > support && body_size > 0.0 {
                let strength = calculate_spring_strength(wick_size, body, curr, &prev_candles);
                
                if strength > 0.5 {
                    springs.push(PatternInfo {
                        pattern_type: "SPRING".into(),
                        index: i,
                        price: support,
                        strength,
                    });
                }
            }
        }
    }
    
    springs
}

fn calculate_spring_strength(wick: f64, body: f64, candle: &Candle, prev: &[Candle]) -> f64 {
    let range = candle.high - candle.low;
    if range <= 0.0 { return 0.0; }
    
    let wick_ratio = wick / range;
    let body_ratio = body / range;
    let close_position = (candle.close - candle.low) / range;
    
    // Plus la mèche est longue et le corps proche du haut, plus le spring est fort
    let strength = wick_ratio * 0.4 + body_ratio * 0.2 + close_position * 0.4;
    
    strength.min(1.0)
}