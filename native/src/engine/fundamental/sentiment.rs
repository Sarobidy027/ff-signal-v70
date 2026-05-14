use crate::types::Candle;

/// Calcule le sentiment basé sur la tendance récente (SMA)
/// Un sentiment > 0 indique une tendance haussière
/// Un sentiment < 0 indique une tendance baissière
pub fn calculate_sentiment(candles: &[Candle]) -> f64 {
    if candles.len() < 20 {
        return 0.0;
    }
    
    let short_period = 5;
    let long_period = 20;
    
    let short_sma = calculate_sma(candles, short_period);
    let long_sma = calculate_sma(candles, long_period);
    
    if long_sma <= 0.0 {
        return 0.0;
    }
    
    // Différence relative entre SMA courte et longue
    let sentiment = (short_sma - long_sma) / long_sma;
    
    // Normaliser entre -1 et 1
    sentiment.max(-1.0).min(1.0)
}

fn calculate_sma(candles: &[Candle], period: usize) -> f64 {
    let len = candles.len();
    if len < period {
        return candles.last().map(|c| c.close).unwrap_or(0.0);
    }
    
    let sum: f64 = candles[len - period..].iter().map(|c| c.close).sum();
    sum / period as f64
}