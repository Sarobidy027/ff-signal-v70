use crate::types::Candle;
use super::super::models::VolumeAnalysisVsa;

/// Calcul du volume relatif et classification
pub fn calculate_relative(candles: &[Candle]) -> VolumeAnalysisVsa {
    if candles.len() < 20 {
        return VolumeAnalysisVsa {
            relative_volume: 1.0,
            volume_type: "AVERAGE".into(),
            has_stopping_volume: false,
            stopping_direction: String::new(),
        };
    }
    
    let avg_volume_20: f64 = candles.iter()
        .rev().take(20).map(|c| c.volume).sum::<f64>() / 20.0;
    let avg_volume_50: f64 = candles.iter()
        .rev().take(50.min(candles.len())).map(|c| c.volume).sum::<f64>()
        / (50.min(candles.len())) as f64;
    
    let last_candle = candles.last().unwrap();
    let relative_volume = if avg_volume_50 > 0.0 {
        last_candle.volume / avg_volume_50
    } else {
        1.0
    };
    
    let volume_type = if relative_volume < 0.5 {
        "LOW"
    } else if relative_volume < 0.8 {
        "BELOW_AVERAGE"
    } else if relative_volume < 1.3 {
        "AVERAGE"
    } else if relative_volume < 2.0 {
        "HIGH"
    } else {
        "ULTRA_HIGH"
    };
    
    // Détection stopping volume
    let has_stopping_volume = detect_stopping_volume(candles, avg_volume_20);
    let stopping_direction = if has_stopping_volume {
        determine_stopping_direction(candles)
    } else {
        String::new()
    };
    
    VolumeAnalysisVsa {
        relative_volume,
        volume_type: volume_type.into(),
        has_stopping_volume,
        stopping_direction,
    }
}

fn detect_stopping_volume(candles: &[Candle], avg_volume: f64) -> bool {
    if candles.len() < 5 { return false; }
    
    // Stopping volume : volume très élevé suivi d'un arrêt du mouvement
    let last_3: Vec<&Candle> = candles.iter().rev().take(3).collect();
    
    for candle in &last_3 {
        if candle.volume > avg_volume * 2.0 {
            let body = (candle.close - candle.open).abs();
            let range = candle.high - candle.low;
            
            if range > 0.0 && body < range * 0.4 {
                return true; // Petit corps avec gros volume = stopping
            }
        }
    }
    
    false
}

fn determine_stopping_direction(candles: &[Candle]) -> String {
    if candles.len() < 3 { return String::new(); }
    
    let last = &candles[candles.len() - 1];
    let prev = &candles[candles.len() - 2];
    
    // Si le prix montait et qu'un stopping volume apparaît
    if prev.close > prev.open && last.volume > prev.volume * 1.5 {
        if last.close < last.open {
            return "BEARISH_STOPPING".into();
        }
    }
    
    // Si le prix descendait et qu'un stopping volume apparaît
    if prev.close < prev.open && last.volume > prev.volume * 1.5 {
        if last.close > last.open {
            return "BULLISH_STOPPING".into();
        }
    }
    
    String::new()
}