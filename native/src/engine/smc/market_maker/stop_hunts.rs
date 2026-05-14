use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct StopHunt {
    pub index: usize,
    pub direction: String, // "ABOVE_HIGH", "BELOW_LOW"
    pub price: f64,
    pub volume_spike: bool,
    pub confidence: f64,
}

/// Détection des stop hunts : le market maker pousse le prix
/// au-delà d'un niveau clé pour déclencher les stops
pub fn detect(candles: &[Candle]) -> Vec<StopHunt> {
    let mut hunts = Vec::new();
    if candles.len() < 20 { return hunts; }
    
    let avg_volume = candles.iter()
        .map(|c| c.volume)
        .sum::<f64>() / candles.len() as f64;
    
    // Identifier les niveaux clés (hauts et bas significatifs)
    let key_levels = find_key_levels(candles);
    
    for i in 5..candles.len() - 3 {
        let curr = &candles[i];
        let prev_3 = &candles[i - 3..i];
        let next_3 = &candles[i + 1..(i + 4).min(candles.len())];
        
        if next_3.len() < 2 { continue; }
        
        let volume_spike = curr.volume > avg_volume * 1.8;
        
        // Chercher si le prix traverse un niveau clé
        for level in &key_levels {
            // Stop hunt au-dessus d'une résistance
            if level.is_high && curr.high > level.price * 1.001 {
                let prev_below = prev_3.iter().all(|c| c.high < level.price);
                
                if prev_below {
                    // Vérifier le retournement : le prix redescend sous le niveau
                    let reversal = next_3.iter().any(|c| c.low < level.price);
                    
                    if reversal {
                        let confidence = calculate_hunt_confidence(
                            curr, volume_spike, "ABOVE"
                        );
                        
                        hunts.push(StopHunt {
                            index: i,
                            direction: "ABOVE_HIGH".into(),
                            price: level.price,
                            volume_spike,
                            confidence,
                        });
                    }
                }
            }
            
            // Stop hunt en-dessous d'un support
            if !level.is_high && curr.low < level.price * 0.999 {
                let prev_above = prev_3.iter().all(|c| c.low > level.price);
                
                if prev_above {
                    // Vérifier le retournement : le prix remonte au-dessus du niveau
                    let reversal = next_3.iter().any(|c| c.high > level.price);
                    
                    if reversal {
                        let confidence = calculate_hunt_confidence(
                            curr, volume_spike, "BELOW"
                        );
                        
                        hunts.push(StopHunt {
                            index: i,
                            direction: "BELOW_LOW".into(),
                            price: level.price,
                            volume_spike,
                            confidence,
                        });
                    }
                }
            }
        }
    }
    
    hunts
}

#[derive(Clone, Debug)]
struct KeyLevel {
    price: f64,
    is_high: bool,
    touches: usize,
}

fn find_key_levels(candles: &[Candle]) -> Vec<KeyLevel> {
    let mut levels = Vec::new();
    if candles.len() < 3 { return levels; }
    
    let tolerance = 0.0002; // 0.02% tolérance
    
    for i in 1..candles.len() - 1 {
        // Swing High
        if candles[i].high > candles[i - 1].high && candles[i].high > candles[i + 1].high {
            let mut touches = 1;
            for j in 0..candles.len() {
                if j != i {
                    let diff = (candles[j].high - candles[i].high).abs() / candles[i].high;
                    if diff < tolerance {
                        touches += 1;
                    }
                }
            }
            
            if touches >= 2 {
                levels.push(KeyLevel {
                    price: candles[i].high,
                    is_high: true,
                    touches,
                });
            }
        }
        
        // Swing Low
        if candles[i].low < candles[i - 1].low && candles[i].low < candles[i + 1].low {
            let mut touches = 1;
            for j in 0..candles.len() {
                if j != i {
                    let diff = (candles[j].low - candles[i].low).abs() / candles[i].low;
                    if diff < tolerance {
                        touches += 1;
                    }
                }
            }
            
            if touches >= 2 {
                levels.push(KeyLevel {
                    price: candles[i].low,
                    is_high: false,
                    touches,
                });
            }
        }
    }
    
    levels.sort_by(|a, b| b.touches.cmp(&a.touches));
    levels.truncate(10); // Garder les 10 niveaux les plus touchés
    
    levels
}

fn calculate_hunt_confidence(candle: &Candle, volume_spike: bool, direction: &str) -> f64 {
    let range = candle.high - candle.low;
    if range <= 0.0 { return 0.3; }
    
    let body = (candle.close - candle.open).abs();
    let wick_ratio = match direction {
        "ABOVE" => (candle.high - candle.close.max(candle.open)) / range,
        "BELOW" => (candle.close.min(candle.open) - candle.low) / range,
        _ => 0.0,
    };
    
    let mut confidence = 0.4;
    confidence += wick_ratio * 0.3;
    
    if volume_spike {
        confidence += 0.2;
    }
    
    // Le corps doit être opposé à la direction du hunt
    match direction {
        "ABOVE" => {
            if candle.close < candle.open {
                confidence += 0.1;
            }
        },
        "BELOW" => {
            if candle.close > candle.open {
                confidence += 0.1;
            }
        },
        _ => {}
    }
    
    confidence.min(1.0)
}