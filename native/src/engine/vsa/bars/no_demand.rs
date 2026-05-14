use crate::types::Candle;
use super::super::models::BarAnalysis;

/// No Demand bar : spread étroit, volume faible dans une tendance haussière
/// Signal baissier : personne ne veut acheter à ces prix
pub fn detect(candles: &[Candle]) -> Vec<BarAnalysis> {
    let mut no_demands = Vec::new();
    if candles.len() < 20 { return no_demands; }
    
    let avg_spread: f64 = candles.iter()
        .map(|c| c.high - c.low).sum::<f64>() / candles.len() as f64;
    let avg_volume: f64 = candles.iter()
        .map(|c| c.volume).sum::<f64>() / candles.len() as f64;
    
    if avg_spread <= 0.0 || avg_volume <= 0.0 { return no_demands; }
    
    for i in 5..candles.len() {
        let prev_candles = &candles[i - 5..i];
        let curr = &candles[i];
        
        let trend = prev_candles[4].close - prev_candles[0].close;
        
        // Contexte haussier
        if trend <= 0.0 { continue; }
        
        let spread = curr.high - curr.low;
        let relative_spread = spread / avg_spread;
        let relative_volume = curr.volume / avg_volume;
        
        // No Demand : spread étroit, volume faible
        if relative_spread < 0.6 && relative_volume < 0.7 {
            let strength = 1.0 - (relative_volume * 0.5 + relative_spread * 0.5);
            
            no_demands.push(BarAnalysis {
                bar_type: "NO_DEMAND".into(),
                index: i,
                price: curr.high,
                strength: strength.min(1.0).max(0.3),
            });
        }
    }
    
    no_demands
}