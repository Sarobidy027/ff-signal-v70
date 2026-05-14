use crate::types::Candle;

/// Évalue si le prix est en zone Premium ou Discount
/// Basé sur les niveaux OTE (Optimal Trade Entry) 61.8% - 79%
pub fn evaluate_premium_discount(candles: &[Candle]) -> f64 {
    if candles.len() < 20 { return 0.5; }
    
    let recent_high = candles.iter()
        .map(|c| c.high)
        .fold(f64::MIN, f64::max);
    let recent_low = candles.iter()
        .map(|c| c.low)
        .fold(f64::MAX, f64::min);
    
    let range = recent_high - recent_low;
    if range <= 0.0 { return 0.5; }
    
    let current_price = candles.last().unwrap().close;
    
    // Position relative dans la range (0 = low, 1 = high)
    let position = (current_price - recent_low) / range;
    
    position
}