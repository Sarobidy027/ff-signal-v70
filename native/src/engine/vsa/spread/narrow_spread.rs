use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct NarrowSpreadInfo {
    pub index: usize,
    pub spread_value: f64,
    pub volume: f64,
    pub significance: f64, // 0-1 importance du signal
}

/// Détection des spreads étroits (Narrow Spread)
/// Un spread étroit avec volume élevé = accumulation/distribution
/// Un spread étroit avec volume faible = manque d'intérêt
pub fn detect_narrow(candles: &[Candle]) -> Vec<NarrowSpreadInfo> {
    let mut narrows = Vec::new();
    if candles.len() < 20 { return narrows; }
    
    let avg_spread: f64 = candles.iter()
        .map(|c| c.high - c.low)
        .sum::<f64>() / candles.len() as f64;
    
    let avg_volume: f64 = candles.iter()
        .map(|c| c.volume)
        .sum::<f64>() / candles.len() as f64;
    
    if avg_spread <= 0.0 || avg_volume <= 0.0 { return narrows; }
    
    for i in 1..candles.len() {
        let candle = &candles[i];
        let spread = candle.high - candle.low;
        let relative_spread = spread / avg_spread;
        let relative_volume = candle.volume / avg_volume;
        
        // Spread étroit : moins de 60% de la moyenne
        if relative_spread < 0.6 {
            let mut significance = 0.3;
            
            // Volume élevé + spread étroit = significatif (accumulation/distribution)
            if relative_volume > 1.5 {
                significance = 0.8;
            } else if relative_volume < 0.5 {
                // Volume faible + spread étroit = No Demand/No Supply
                significance = 0.6;
            }
            
            narrows.push(NarrowSpreadInfo {
                index: i,
                spread_value: spread,
                volume: candle.volume,
                significance,
            });
        }
    }
    
    narrows
}