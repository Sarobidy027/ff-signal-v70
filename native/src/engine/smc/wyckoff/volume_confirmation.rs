use crate::types::Candle;

/// Confirmation des phases Wyckoff par le volume
#[derive(Clone, Debug)]
pub struct VolumeConfirmation {
    pub phase_type: String,
    pub volume_trend: String, // "INCREASING", "DECREASING", "STABLE"
    pub confirmed: bool,
    pub confidence: f64,
}

pub fn confirm(candles: &[Candle]) -> Vec<VolumeConfirmation> {
    let mut confirmations = Vec::new();
    if candles.len() < 30 { return confirmations; }
    
    // Analyser l'évolution du volume sur 3 fenêtres de 10 bougies
    for i in (0..candles.len() - 30).step_by(10) {
        let vol_window1: f64 = candles[i..i + 10].iter().map(|c| c.volume).sum();
        let vol_window2: f64 = candles[i + 10..i + 20].iter().map(|c| c.volume).sum();
        let vol_window3: f64 = candles[i + 20..i + 30].iter().map(|c| c.volume).sum();
        
        let price_start = candles[i].close;
        let price_end = candles[i + 29].close;
        let price_change = (price_end - price_start) / price_start;
        
        let vol_change1 = if vol_window1 > 0.0 { vol_window2 / vol_window1 } else { 1.0 };
        let vol_change2 = if vol_window2 > 0.0 { vol_window3 / vol_window2 } else { 1.0 };
        
        let vol_trend = if vol_change2 > 1.1 {
            "INCREASING"
        } else if vol_change2 < 0.9 {
            "DECREASING"
        } else {
            "STABLE"
        };
        
        // Accumulation : prix stable/baisse avec volume décroissant puis croissant
        let confirmed = match vol_trend {
            "DECREASING" => price_change.abs() < 0.02,
            "INCREASING" => price_change > 0.02,
            "STABLE" => price_change.abs() < 0.01,
            _ => false,
        };
        
        confirmations.push(VolumeConfirmation {
            phase_type: if price_change > 0.0 { "MARKUP".into() } else { "MARKDOWN".into() },
            volume_trend: vol_trend.into(),
            confirmed,
            confidence: if confirmed { 0.8 } else { 0.3 },
        });
    }
    
    confirmations
}