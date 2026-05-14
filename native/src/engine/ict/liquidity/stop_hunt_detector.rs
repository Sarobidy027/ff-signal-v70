use crate::types::Candle;
use super::StopHunt;

/// Détection des Stop Hunts : le prix traverse un niveau de liquidité
/// pour déclencher les stops avant de repartir dans l'autre sens
pub fn find_stop_hunts(candles: &[Candle]) -> Vec<StopHunt> {
    let mut stop_hunts = Vec::new();
    if candles.len() < 8 { return stop_hunts; }
    
    for i in 4..candles.len() - 3 {
        let lookback = &candles[i - 4..i];
        let lookforward = &candles[i + 1..(i + 4).min(candles.len())];
        
        let prev_high = lookback.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let prev_low = lookback.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        
        let curr = &candles[i];
        
        // Stop hunt au-dessus : le prix dépasse un high précédent puis redescend rapidement
        if curr.high > prev_high * 1.001 && curr.close < prev_high {
            let forward_low = lookforward.iter().map(|c| c.low).fold(f64::MAX, f64::min);
            if forward_low < curr.close * 0.995 {
                stop_hunts.push(StopHunt {
                    index: i,
                    direction: "BEARISH_REVERSAL".into(),
                    price: prev_high,
                });
            }
        }
        
        // Stop hunt en-dessous : le prix passe sous un low précédent puis remonte
        if curr.low < prev_low * 0.999 && curr.close > prev_low {
            let forward_high = lookforward.iter().map(|c| c.high).fold(f64::MIN, f64::max);
            if forward_high > curr.close * 1.005 {
                stop_hunts.push(StopHunt {
                    index: i,
                    direction: "BULLISH_REVERSAL".into(),
                    price: prev_low,
                });
            }
        }
    }
    
    stop_hunts
}