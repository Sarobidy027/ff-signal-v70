use crate::types::Candle;
use super::super::models::BarAnalysis;

/// No Supply bar : spread étroit, volume faible dans une tendance baissière
/// Signal haussier : personne ne veut vendre à ces prix
pub fn detect(candles: &[Candle]) -> Vec<BarAnalysis> {
    let mut no_supplies = Vec::new();
    if candles.len() < 20 { return no_supplies; }
    
    let avg_spread: f64 = candles.iter()
        .map(|c| c.high - c.low).sum::<f64>() / candles.len() as f64;
    let avg_volume: f64 = candles.iter()
        .map(|c| c.volume).sum::<f64>() / candles.len() as f64;
    
    if avg_spread <= 0.0 || avg_volume <= 0.0 { return no_supplies; }
    
    for i in 5..candles.len() {
        let prev_candles = &candles[i - 5..i];
        let curr = &candles[i];
        
        let trend = prev_candles[4].close - prev_candles[0].close;
        
        // Contexte baissier
        if trend >= 0.0 { continue; }
        
        let spread = curr.high - curr.low;
        let relative_spread = spread / avg_spread;
        let relative_volume = curr.volume / avg_volume;
        
        // No Supply : spread étroit, volume faible
        if relative_spread < 0.6 && relative_volume < 0.7 {
            let strength = 1.0 - (relative_volume * 0.5 + relative_spread * 0.5);
            
            no_supplies.push(BarAnalysis {
                bar_type: "NO_SUPPLY".into(),
                index: i,
                price: curr.low,
                strength: strength.min(1.0).max(0.3),
            });
        }
    }
    
    no_supplies
}