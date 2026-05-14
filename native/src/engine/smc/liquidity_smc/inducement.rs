use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct Inducement {
    pub index: usize,
    pub direction: String, // "BULLISH_INDUCEMENT", "BEARISH_INDUCEMENT"
    pub price: f64,
    pub confidence: f64,
}

/// Détection des inductions : le market maker crée un faux mouvement
/// pour attirer les traders avant d'inverser
pub fn find_inducements(candles: &[Candle]) -> Vec<Inducement> {
    let mut inducements = Vec::new();
    if candles.len() < 12 { return inducements; }
    
    for i in 5..candles.len() - 5 {
        let prev_5 = &candles[i - 5..i];
        let curr = &candles[i];
        let next_5 = &candles[i + 1..(i + 6).min(candles.len())];
        
        if next_5.len() < 3 { continue; }
        
        let prev_high = prev_5.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let prev_low = prev_5.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        let prev_range = prev_high - prev_low;
        
        if prev_range <= 0.0 { continue; }
        
        let body = (curr.close - curr.open).abs();
        let total_range = curr.high - curr.low;
        
        if total_range <= 0.0 { continue; }
        
        // Inducement baissier : cassure haussière piégée
        if curr.high > prev_high && curr.close < curr.open {
            let next_direction = next_5.last().unwrap().close - next_5[0].close;
            
            if next_direction < 0.0 {
                let confidence = calculate_inducement_confidence(
                    curr, "BEARISH", &next_5
                );
                
                inducements.push(Inducement {
                    index: i,
                    direction: "BEARISH_INDUCEMENT".into(),
                    price: prev_high,
                    confidence,
                });
            }
        }
        
        // Inducement haussier : cassure baissière piégée
        if curr.low < prev_low && curr.close > curr.open {
            let next_direction = next_5.last().unwrap().close - next_5[0].close;
            
            if next_direction > 0.0 {
                let confidence = calculate_inducement_confidence(
                    curr, "BULLISH", &next_5
                );
                
                inducements.push(Inducement {
                    index: i,
                    direction: "BULLISH_INDUCEMENT".into(),
                    price: prev_low,
                    confidence,
                });
            }
        }
    }
    
    inducements
}

fn calculate_inducement_confidence(
    candle: &Candle, direction: &str, next_candles: &[Candle]
) -> f64 {
    let range = candle.high - candle.low;
    if range <= 0.0 { return 0.3; }
    
    let wick_ratio = match direction {
        "BULLISH" => (candle.close.min(candle.open) - candle.low) / range,
        "BEARISH" => (candle.high - candle.close.max(candle.open)) / range,
        _ => 0.0,
    };
    
    let follow_through = next_candles.iter()
        .map(|c| c.close - c.open)
        .sum::<f64>();
    
    let follow_strength = match direction {
        "BULLISH" => if follow_through > 0.0 { 0.3 } else { 0.0 },
        "BEARISH" => if follow_through < 0.0 { 0.3 } else { 0.0 },
        _ => 0.0,
    };
    
    (0.4 + wick_ratio * 0.3 + follow_strength).min(1.0)
}