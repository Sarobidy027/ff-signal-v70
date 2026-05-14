use crate::types::Candle;
use super::super::models::VolumeAnalysis;

/// Analyse du volume relatif et détection des anomalies
pub fn analyze_volume(candles: &[Candle]) -> VolumeAnalysis {
    if candles.len() < 20 {
        return VolumeAnalysis {
            relative_volume: 1.0,
            has_climax: false,
            climax_type: String::new(),
            has_divergence: false,
        };
    }
    
    let avg_volume_20: f64 = candles.iter()
        .rev().take(20).map(|c| c.volume).sum::<f64>() / 20.0;
    let avg_volume_50: f64 = candles.iter()
        .rev().take(50.min(candles.len())).map(|c| c.volume).sum::<f64>() 
        / (50.min(candles.len())) as f64;
    
    let relative_volume = if avg_volume_50 > 0.0 {
        avg_volume_20 / avg_volume_50
    } else {
        1.0
    };
    
    // Détection de volume climax (volume 2x supérieur à la moyenne)
    let last_candle = candles.last().unwrap();
    let has_climax = last_candle.volume > avg_volume_20 * 2.0;
    let climax_type = if has_climax {
        if last_candle.close > last_candle.open { "BUYING".into() } else { "SELLING".into() }
    } else {
        String::new()
    };
    
    // Détection de divergence volume/prix
    let has_divergence = detect_volume_price_divergence(candles);
    
    VolumeAnalysis {
        relative_volume,
        has_climax,
        climax_type,
        has_divergence,
    }
}

fn detect_volume_price_divergence(candles: &[Candle]) -> bool {
    if candles.len() < 5 { return false; }
    
    let last_5_price: Vec<f64> = candles.iter().rev().take(5).map(|c| c.close).collect();
    let last_5_volume: Vec<f64> = candles.iter().rev().take(5).map(|c| c.volume).collect();
    
    // Divergence : prix en hausse, volume en baisse (ou inversement)
    let price_trend = last_5_price[0] - last_5_price[4];
    let volume_trend = last_5_volume[0] - last_5_volume[4];
    
    // Signes opposés = divergence
    (price_trend > 0.0 && volume_trend < 0.0) || (price_trend < 0.0 && volume_trend > 0.0)
}