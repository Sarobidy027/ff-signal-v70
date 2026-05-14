use crate::types::Candle;
use super::Inducement;

/// Détection des inductions : fausses cassures qui attirent les traders
/// avant un retournement
pub fn find_inducements(candles: &[Candle]) -> Vec<Inducement> {
    let mut inducements = Vec::new();
    if candles.len() < 10 { return inducements; }
    
    for i in 3..candles.len() - 3 {
        let prev_candles = &candles[i - 3..i];
        let curr_candle = &candles[i];
        let next_candles = &candles[i + 1..(i + 4).min(candles.len())];
        
        // Calculer les ranges précédentes
        let prev_high = prev_candles.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let prev_low = prev_candles.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        
        // Inducement haussier : le prix casse sous un support puis remonte fortement
        if curr_candle.low < prev_low && curr_candle.close > prev_low {
            let next_avg_close = next_candles.iter().map(|c| c.close).sum::<f64>() / next_candles.len() as f64;
            
            if next_avg_close > prev_low * 1.002 {
                inducements.push(Inducement {
                    index: i,
                    direction: "BULLISH".into(),
                    price: prev_low,
                });
            }
        }
        
        // Inducement baissier : le prix casse au-dessus d'une résistance puis redescend
        if curr_candle.high > prev_high && curr_candle.close < prev_high {
            let next_avg_close = next_candles.iter().map(|c| c.close).sum::<f64>() / next_candles.len() as f64;
            
            if next_avg_close < prev_high * 0.998 {
                inducements.push(Inducement {
                    index: i,
                    direction: "BEARISH".into(),
                    price: prev_high,
                });
            }
        }
    }
    
    inducements
}