use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct LiquidityGrab {
    pub index: usize,
    pub grab_type: String, // "BULLISH_TRAP", "BEARISH_TRAP"
    pub price: f64,
    pub confidence: f64,
}

/// Détection des liquidity grabs : le prix est poussé vers une zone
/// de liquidité avant un retournement rapide
pub fn detect(candles: &[Candle]) -> Vec<LiquidityGrab> {
    let mut grabs = Vec::new();
    if candles.len() < 10 { return grabs; }
    
    // Identifier les zones de liquidité (Equal Highs / Equal Lows)
    let liquidity_zones = find_liquidity_zones(candles);
    
    for zone in &liquidity_zones {
        // Chercher les touches de cette zone
        for i in 5..candles.len() - 3 {
            let curr = &candles[i];
            let next_3 = &candles[i + 1..(i + 4).min(candles.len())];
            
            if next_3.len() < 2 { continue; }
            
            match zone.grab_type.as_str() {
                "EQUAL_HIGHS" => {
                    // Prix touche la zone des equal highs
                    if (curr.high - zone.price).abs() / zone.price < 0.001 {
                        // Vérifier le retournement baissier
                        let reversal = next_3.iter()
                            .any(|c| c.close < zone.price * 0.998);
                        
                        if reversal {
                            grabs.push(LiquidityGrab {
                                index: i,
                                grab_type: "BEARISH_TRAP".into(),
                                price: zone.price,
                                confidence: 0.65 + zone.strength * 0.35,
                            });
                        }
                    }
                },
                "EQUAL_LOWS" => {
                    // Prix touche la zone des equal lows
                    if (curr.low - zone.price).abs() / zone.price < 0.001 {
                        // Vérifier le retournement haussier
                        let reversal = next_3.iter()
                            .any(|c| c.close > zone.price * 1.002);
                        
                        if reversal {
                            grabs.push(LiquidityGrab {
                                index: i,
                                grab_type: "BULLISH_TRAP".into(),
                                price: zone.price,
                                confidence: 0.65 + zone.strength * 0.35,
                            });
                        }
                    }
                },
                _ => {}
            }
        }
    }
    
    grabs
}

#[derive(Clone, Debug)]
struct LiquidityZone {
    price: f64,
    grab_type: String,
    strength: f64, // 0-1 basé sur le nombre de touches
}

fn find_liquidity_zones(candles: &[Candle]) -> Vec<LiquidityZone> {
    let mut zones = Vec::new();
    if candles.len() < 5 { return zones; }
    
    let tolerance = 0.00015;
    let window_size = 10.min(candles.len());
    
    for window_start in (0..=candles.len() - window_size).step_by(5) {
        let window = &candles[window_start..window_start + window_size];
        
        // Chercher Equal Highs
        let mut high_cluster: Vec<f64> = Vec::new();
        for candle in window {
            for other in window {
                if candle.high != other.high {
                    let diff = (candle.high - other.high).abs() / candle.high;
                    if diff < tolerance {
                        high_cluster.push(candle.high);
                    }
                }
            }
        }
        
        if !high_cluster.is_empty() {
            let avg_high = high_cluster.iter().sum::<f64>() / high_cluster.len() as f64;
            let strength = (high_cluster.len() as f64 / window_size as f64).min(1.0);
            
            zones.push(LiquidityZone {
                price: avg_high,
                grab_type: "EQUAL_HIGHS".into(),
                strength,
            });
        }
        
        // Chercher Equal Lows
        let mut low_cluster: Vec<f64> = Vec::new();
        for candle in window {
            for other in window {
                if candle.low != other.low {
                    let diff = (candle.low - other.low).abs() / candle.low;
                    if diff < tolerance {
                        low_cluster.push(candle.low);
                    }
                }
            }
        }
        
        if !low_cluster.is_empty() {
            let avg_low = low_cluster.iter().sum::<f64>() / low_cluster.len() as f64;
            let strength = (low_cluster.len() as f64 / window_size as f64).min(1.0);
            
            zones.push(LiquidityZone {
                price: avg_low,
                grab_type: "EQUAL_LOWS".into(),
                strength,
            });
        }
    }
    
    zones
}