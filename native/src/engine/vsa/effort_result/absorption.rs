use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct AbsorptionInfo {
    pub index: usize,
    pub price: f64,
    pub direction: String, // "BULLISH_ABSORPTION", "BEARISH_ABSORPTION"
    pub volume_ratio: f64,
    pub strength: f64,
}

/// Détection de l'absorption : volume massif mais le prix ne bouge pas
/// Indique qu'un acteur majeur absorbe les ordres
pub fn detect(candles: &[Candle]) -> Vec<AbsorptionInfo> {
    let mut absorptions = Vec::new();
    if candles.len() < 20 { return absorptions; }
    
    let avg_volume: f64 = candles.iter()
        .map(|c| c.volume).sum::<f64>() / candles.len() as f64;
    let avg_spread: f64 = candles.iter()
        .map(|c| c.high - c.low).sum::<f64>() / candles.len() as f64;
    
    if avg_volume <= 0.0 || avg_spread <= 0.0 { return absorptions; }
    
    for i in 5..candles.len() {
        let window = &candles[i - 5..i];
        let curr = &candles[i];
        
        let window_avg_vol: f64 = window.iter()
            .map(|c| c.volume).sum::<f64>() / 5.0;
        let volume_ratio = curr.volume / window_avg_vol.max(1.0);
        
        let spread = curr.high - curr.low;
        let spread_ratio = spread / avg_spread;
        
        // Absorption : volume très élevé mais spread contenu
        if volume_ratio > 2.0 && spread_ratio < 0.7 {
            let body = curr.close - curr.open;
            
            let (direction, strength) = if body > 0.0 {
                ("BULLISH_ABSORPTION".into(), 0.75)
            } else {
                ("BEARISH_ABSORPTION".into(), 0.75)
            };
            
            absorptions.push(AbsorptionInfo {
                index: i,
                price: curr.close,
                direction,
                volume_ratio,
                strength,
            });
        }
    }
    
    absorptions
}