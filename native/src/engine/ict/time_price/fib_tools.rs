use crate::types::Candle;

/// Calcule les niveaux de Fibonacci (retracement et extension)
pub fn calculate_fib_levels(candles: &[Candle]) -> Vec<(String, f64)> {
    if candles.len() < 20 { return Vec::new(); }
    
    let recent_high = candles.iter()
        .map(|c| c.high)
        .fold(f64::MIN, f64::max);
    let recent_low = candles.iter()
        .map(|c| c.low)
        .fold(f64::MAX, f64::min);
    
    let range = recent_high - recent_low;
    if range <= 0.0 { return Vec::new(); }
    
    let mut levels = Vec::new();
    
    // Niveaux de retracement
    levels.push(("0.0%".into(), recent_low));
    levels.push(("23.6%".into(), recent_low + range * 0.236));
    levels.push(("38.2%".into(), recent_low + range * 0.382));
    levels.push(("50.0%".into(), recent_low + range * 0.5));
    levels.push(("61.8%".into(), recent_low + range * 0.618));
    levels.push(("70.0%".into(), recent_low + range * 0.7));
    levels.push(("79.0%".into(), recent_low + range * 0.79));
    levels.push(("88.6%".into(), recent_low + range * 0.886));
    levels.push(("100.0%".into(), recent_high));
    
    // Niveaux d'extension
    levels.push(("127.2%".into(), recent_low + range * 1.272));
    levels.push(("161.8%".into(), recent_low + range * 1.618));
    levels.push(("261.8%".into(), recent_low + range * 2.618));
    
    levels
}