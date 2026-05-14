use crate::types::Candle;
use super::super::models::SpreadAnalysis;

/// Analyse du spread (range) des bougies
pub fn analyze_spread(candles: &[Candle]) -> SpreadAnalysis {
    if candles.is_empty() {
        return SpreadAnalysis {
            spread_type: "NORMAL".into(),
            spread_value: 0.0,
            relative_spread: 1.0,
        };
    }
    
    // Calculer la moyenne des spreads sur les 20 dernières bougies
    let lookback = 20.min(candles.len());
    let recent_candles = &candles[candles.len() - lookback..];
    
    let avg_spread: f64 = recent_candles.iter()
        .map(|c| c.high - c.low)
        .sum::<f64>() / lookback as f64;
    
    let last_spread = candles.last().unwrap().high - candles.last().unwrap().low;
    
    let relative_spread = if avg_spread > 0.0 {
        last_spread / avg_spread
    } else {
        1.0
    };
    
    let spread_type = if relative_spread < 0.5 {
        "NARROW"
    } else if relative_spread < 0.8 {
        "NORMAL_NARROW"
    } else if relative_spread < 1.3 {
        "NORMAL"
    } else if relative_spread < 2.0 {
        "WIDE"
    } else {
        "ULTRA_WIDE"
    };
    
    SpreadAnalysis {
        spread_type: spread_type.into(),
        spread_value: last_spread,
        relative_spread,
    }
}