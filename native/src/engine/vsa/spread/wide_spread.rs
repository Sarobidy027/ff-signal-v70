use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct WideSpreadInfo {
    pub index: usize,
    pub spread_value: f64,
    pub volume: f64,
    pub direction: String,   // "UP", "DOWN"
    pub significance: f64,
}

/// Détection des spreads larges (Wide Spread)
/// Un spread large avec volume élevé = mouvement directionnel fort
/// Un spread large avec volume faible = mouvement faible (piège)
pub fn detect_wide(candles: &[Candle]) -> Vec<WideSpreadInfo> {
    let mut wides = Vec::new();
    if candles.len() < 20 { return wides; }
    
    let avg_spread: f64 = candles.iter()
        .map(|c| c.high - c.low)
        .sum::<f64>() / candles.len() as f64;
    
    let avg_volume: f64 = candles.iter()
        .map(|c| c.volume)
        .sum::<f64>() / candles.len() as f64;
    
    if avg_spread <= 0.0 || avg_volume <= 0.0 { return wides; }
    
    for i in 1..candles.len() {
        let candle = &candles[i];
        let spread = candle.high - candle.low;
        let relative_spread = spread / avg_spread;
        let relative_volume = candle.volume / avg_volume;
        
        // Spread large : plus de 150% de la moyenne
        if relative_spread > 1.5 {
            let direction = if candle.close > candle.open { "UP" } else { "DOWN" };
            let mut significance = 0.4;
            
            // Volume élevé + spread large = mouvement fort
            if relative_volume > 1.5 {
                significance = 0.9;
            } else if relative_volume < 0.7 {
                // Volume faible + spread large = manipulation possible
                significance = 0.5;
            }
            
            wides.push(WideSpreadInfo {
                index: i,
                spread_value: spread,
                volume: candle.volume,
                direction: direction.into(),
                significance,
            });
        }
    }
    
    wides
}