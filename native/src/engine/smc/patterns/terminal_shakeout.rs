use crate::types::Candle;
use super::super::models::PatternInfo;

/// Terminal Shakeout : dernier piège avant un retournement majeur
/// Caractérisé par un mouvement violent suivi d'un retournement immédiat
pub fn detect(candles: &[Candle]) -> Vec<PatternInfo> {
    let mut shakeouts = Vec::new();
    if candles.len() < 15 { return shakeouts; }
    
    for i in 5..candles.len() - 5 {
        let prev_5 = &candles[i - 5..i];
        let curr = &candles[i];
        let next_5 = &candles[i + 1..(i + 6).min(candles.len())];
        
        if next_5.len() < 3 { continue; }
        
        let prev_avg_range = prev_5.iter()
            .map(|c| c.high - c.low).sum::<f64>() / 5.0;
        let curr_range = curr.high - curr.low;
        
        // Mouvement violent : range 2x supérieure à la moyenne
        if curr_range > prev_avg_range * 2.0 {
            let body = curr.close - curr.open;
            let avg_volume_prev = prev_5.iter().map(|c| c.volume).sum::<f64>() / 5.0;
            
            // Volume élevé
            if curr.volume > avg_volume_prev * 1.5 {
                // Vérifier le retournement dans les bougies suivantes
                let first_next = &next_5[0];
                let last_next = next_5.last().unwrap();
                
                let shakeout_type;
                let direction_change;
                
                if body < 0.0 {
                    // Grosse bougie baissière → shakeout haussier ?
                    shakeout_type = "TERMINAL_SHAKEOUT_BULLISH";
                    direction_change = last_next.close > curr.close * 1.01;
                } else {
                    // Grosse bougie haussière → shakeout baissier ?
                    shakeout_type = "TERMINAL_SHAKEOUT_BEARISH";
                    direction_change = last_next.close < curr.close * 0.99;
                }
                
                if direction_change {
                    let strength = calculate_shakeout_strength(curr, curr_range, prev_avg_range);
                    shakeouts.push(PatternInfo {
                        pattern_type: shakeout_type.into(),
                        index: i,
                        price: curr.close,
                        strength,
                    });
                }
            }
        }
    }
    
    shakeouts
}

fn calculate_shakeout_strength(candle: &Candle, range: f64, avg_range: f64) -> f64 {
    let range_ratio = (range / avg_range).min(3.0) / 3.0;
    let wick_ratio = if candle.close > candle.open {
        (candle.high - candle.close) / range
    } else {
        (candle.close - candle.low) / range
    };
    
    (range_ratio * 0.6 + wick_ratio * 0.4).min(1.0)
}