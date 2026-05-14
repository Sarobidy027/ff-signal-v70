use crate::types::Candle;

/// Delta : différence entre le volume d'achat et de vente
/// Approximation basée sur la position de clôture dans la bougie
pub fn calculate(candles: &[Candle]) -> f64 {
    if candles.is_empty() { return 0.0; }
    
    let mut total_delta = 0.0;
    
    for candle in candles.iter() {
        let range = candle.high - candle.low;
        if range <= 0.0 { continue; }
        
        // Approximation du delta par la position de clôture
        let close_position = (candle.close - candle.low) / range;
        
        // Volume attribué à l'achat si clôture proche du haut, vente si proche du bas
        let buy_volume = candle.volume * close_position;
        let sell_volume = candle.volume * (1.0 - close_position);
        
        total_delta += buy_volume - sell_volume;
    }
    
    total_delta
}