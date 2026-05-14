use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct FootprintInfo {
    pub imbalance_ratio: f64,
    pub dominant_side: String,
    pub strength: f64,
}

/// Analyse du footprint : déséquilibre entre acheteurs et vendeurs
pub fn analyze(candles: &[Candle]) -> FootprintInfo {
    if candles.len() < 10 {
        return FootprintInfo {
            imbalance_ratio: 0.0,
            dominant_side: "NEUTRAL".into(),
            strength: 0.0,
        };
    }
    
    let last_10 = &candles[candles.len() - 10..];
    
    let mut bullish_pressure = 0.0;
    let mut bearish_pressure = 0.0;
    
    for candle in last_10 {
        let range = candle.high - candle.low;
        if range <= 0.0 { continue; }
        
        let close_position = (candle.close - candle.low) / range;
        
        bullish_pressure += candle.volume * close_position;
        bearish_pressure += candle.volume * (1.0 - close_position);
    }
    
    let total = bullish_pressure + bearish_pressure;
    if total <= 0.0 {
        return FootprintInfo {
            imbalance_ratio: 0.0,
            dominant_side: "NEUTRAL".into(),
            strength: 0.0,
        };
    }
    
    let imbalance_ratio = (bullish_pressure - bearish_pressure) / total;
    
    let (dominant_side, strength) = if imbalance_ratio > 0.2 {
        ("BULLISH".into(), (imbalance_ratio * 2.0).min(1.0))
    } else if imbalance_ratio < -0.2 {
        ("BEARISH".into(), (-imbalance_ratio * 2.0).min(1.0))
    } else {
        ("NEUTRAL".into(), 0.1)
    };
    
    FootprintInfo {
        imbalance_ratio,
        dominant_side,
        strength,
    }
}