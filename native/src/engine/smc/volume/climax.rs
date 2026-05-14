use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct ClimaxInfo {
    pub index: usize,
    pub climax_type: String, // "BUYING_CLIMAX", "SELLING_CLIMAX"
    pub volume_ratio: f64,
    pub price: f64,
}

/// Détection des climax de volume : volume extrême suivi d'un retournement
pub fn detect_climax(candles: &[Candle]) -> Vec<ClimaxInfo> {
    let mut climaxes = Vec::new();
    if candles.len() < 30 { return climaxes; }
    
    let avg_volume: f64 = candles.iter()
        .map(|c| c.volume).sum::<f64>() / candles.len() as f64;
    
    if avg_volume <= 0.0 { return climaxes; }
    
    for i in 10..candles.len() - 5 {
        let curr = &candles[i];
        let volume_ratio = curr.volume / avg_volume;
        
        // Volume 3x supérieur à la moyenne = climax potentiel
        if volume_ratio > 3.0 {
            let body = (curr.close - curr.open).abs();
            let range = curr.high - curr.low;
            let upper_wick = curr.high - curr.close.max(curr.open);
            let lower_wick = curr.close.min(curr.open) - curr.low;
            
            // Vérifier si retournement dans les 3 bougies suivantes
            let next_3 = &candles[i + 1..(i + 4).min(candles.len())];
            
            if curr.close > curr.open {
                // Potentiel Buying Climax : vérifier retournement baissier
                let reversal = next_3.iter().any(|c| c.close < c.open && c.close < curr.close * 0.99);
                if reversal && upper_wick > body {
                    climaxes.push(ClimaxInfo {
                        index: i,
                        climax_type: "BUYING_CLIMAX".into(),
                        volume_ratio,
                        price: curr.close,
                    });
                }
            } else {
                // Potentiel Selling Climax : vérifier retournement haussier
                let reversal = next_3.iter().any(|c| c.close > c.open && c.close > curr.close * 1.01);
                if reversal && lower_wick > body {
                    climaxes.push(ClimaxInfo {
                        index: i,
                        climax_type: "SELLING_CLIMAX".into(),
                        volume_ratio,
                        price: curr.close,
                    });
                }
            }
        }
    }
    
    climaxes
}