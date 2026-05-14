use crate::types::Candle;
use super::Imbalance;

/// Volume Imbalance : déséquilibre entre le volume et le mouvement du prix
pub fn find_volume_imbalances(candles: &[Candle]) -> Vec<Imbalance> {
    let mut imbalances = Vec::new();
    if candles.len() < 5 { return imbalances; }
    
    // Calculer le volume moyen sur les 20 dernières bougies
    let lookback = 20.min(candles.len());
    let avg_volume: f64 = candles.iter()
        .take(lookback)
        .map(|c| c.volume)
        .sum::<f64>() / lookback as f64;
    
    if avg_volume <= 0.0 { return imbalances; }
    
    for i in 1..candles.len() {
        let candle = &candles[i];
        let volume_ratio = candle.volume / avg_volume;
        let body = (candle.close - candle.open).abs();
        let range = candle.high - candle.low;
        
        if range <= 0.0 { continue; }
        
        // Volume anormalement élevé avec un petit corps = imbalance
        if volume_ratio > 2.0 && body < range * 0.3 {
            let direction = if candle.close > candle.open {
                "BULLISH"
            } else {
                "BEARISH"
            };
            
            imbalances.push(Imbalance {
                index: i,
                high: candle.high,
                low: candle.low,
                imbalance_type: "VOLUME_IMBALANCE".into(),
                direction: direction.into(),
            });
        }
    }
    
    imbalances
}