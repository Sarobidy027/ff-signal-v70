use crate::types::Candle;

/// Schémas Wyckoff : structures de prix typiques
/// - Spring : cassure sous support + retour rapide
/// - Upthrust : cassure au-dessus résistance + retour rapide
/// - Secondary Test : retest d'un niveau clé
/// - Sign of Strength (SOS) / Sign of Weakness (SOW)

#[derive(Clone, Debug)]
pub struct Schematic {
    pub schematic_type: String,
    pub index: usize,
    pub price: f64,
    pub confidence: f64,
}

pub fn detect_schematics(candles: &[Candle]) -> Vec<Schematic> {
    let mut schematics = Vec::new();
    if candles.len() < 20 { return schematics; }
    
    let recent_high = candles.iter().map(|c| c.high).fold(f64::MIN, f64::max);
    let recent_low = candles.iter().map(|c| c.low).fold(f64::MAX, f64::min);
    let range = recent_high - recent_low;
    
    if range <= 0.0 { return schematics; }
    
    // Détection Spring / Upthrust dans les 5 dernières bougies
    for i in (candles.len() - 5).max(5)..candles.len() {
        let prev_5 = &candles[i - 5..i];
        let curr = &candles[i];
        
        let prev_high = prev_5.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let prev_low = prev_5.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        
        // Spring : le prix passe sous le support puis clôture au-dessus
        if curr.low < prev_low * 0.999 && curr.close > prev_low {
            let wick = prev_low - curr.low;
            let body = (curr.close - curr.open).abs();
            let strength = if body > 0.0 { (wick / body).min(1.0) } else { 0.5 };
            
            schematics.push(Schematic {
                schematic_type: "SPRING".into(),
                index: i,
                price: prev_low,
                confidence: 0.7 + strength * 0.3,
            });
        }
        
        // Upthrust : le prix passe au-dessus de la résistance puis clôture en-dessous
        if curr.high > prev_high * 1.001 && curr.close < prev_high {
            let wick = curr.high - prev_high;
            let body = (curr.close - curr.open).abs();
            let strength = if body > 0.0 { (wick / body).min(1.0) } else { 0.5 };
            
            schematics.push(Schematic {
                schematic_type: "UPTHRUST".into(),
                index: i,
                price: prev_high,
                confidence: 0.7 + strength * 0.3,
            });
        }
    }
    
    // Détection Sign of Strength / Weakness
    detect_sos_sow(candles, &mut schematics);
    
    schematics
}

fn detect_sos_sow(candles: &[Candle], schematics: &mut Vec<Schematic>) {
    if candles.len() < 10 { return; }
    
    // Fenêtre glissante de 5 bougies
    for i in 5..candles.len() {
        let window = &candles[i - 5..i];
        let avg_volume = window.iter().map(|c| c.volume).sum::<f64>() / 5.0;
        let price_change = (window[4].close - window[0].close) / window[0].close;
        
        // SOS : forte hausse avec volume élevé
        if price_change > 0.01 && avg_volume > get_avg_volume(candles) * 1.5 {
            schematics.push(Schematic {
                schematic_type: "SOS".into(),
                index: i,
                price: window[4].close,
                confidence: 0.8,
            });
        }
        
        // SOW : forte baisse avec volume élevé
        if price_change < -0.01 && avg_volume > get_avg_volume(candles) * 1.5 {
            schematics.push(Schematic {
                schematic_type: "SOW".into(),
                index: i,
                price: window[4].close,
                confidence: 0.8,
            });
        }
    }
}

fn get_avg_volume(candles: &[Candle]) -> f64 {
    if candles.is_empty() { return 0.0; }
    candles.iter().map(|c| c.volume).sum::<f64>() / candles.len() as f64
}