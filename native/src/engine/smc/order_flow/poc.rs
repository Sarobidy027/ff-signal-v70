use crate::types::Candle;

/// Point of Control : niveau de prix le plus tradé
/// Approximation basée sur les zones de prix avec le plus de volume
pub fn find(candles: &[Candle]) -> f64 {
    if candles.is_empty() { return 0.0; }
    
    // Créer des bins de prix
    let all_prices: Vec<f64> = candles.iter()
        .flat_map(|c| vec![c.high, c.low, c.close])
        .collect();
    
    let min_price = all_prices.iter().fold(f64::MAX, |a, &b| a.min(b));
    let max_price = all_prices.iter().fold(f64::MIN, |a, &b| a.max(b));
    let price_range = max_price - min_price;
    
    if price_range <= 0.0 { return candles.last().unwrap().close; }
    
    let bin_count = 20;
    let bin_size = price_range / bin_count as f64;
    let mut bins = vec![0.0; bin_count];
    let mut bin_centers = vec![0.0; bin_count];
    
    for i in 0..bin_count {
        bin_centers[i] = min_price + (i as f64 + 0.5) * bin_size;
    }
    
    // Remplir les bins avec le volume
    for candle in candles {
        let avg_price = (candle.high + candle.low + candle.close) / 3.0;
        let bin_index = ((avg_price - min_price) / bin_size).min(bin_count as f64 - 1.0).max(0.0) as usize;
        bins[bin_index] += candle.volume;
    }
    
    // Trouver le bin avec le plus de volume (POC)
    let mut max_vol_index = 0;
    for i in 1..bin_count {
        if bins[i] > bins[max_vol_index] {
            max_vol_index = i;
        }
    }
    
    bin_centers[max_vol_index]
}