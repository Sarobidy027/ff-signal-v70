use crate::types::Candle;
use super::super::models::WyckoffPhase;

/// Détecte les phases Wyckoff : Accumulation, Distribution, Markup, Markdown
pub fn detect_phases(candles: &[Candle]) -> Vec<WyckoffPhase> {
    let mut phases = Vec::new();
    if candles.len() < 40 { return phases; }
    
    // Analyse par fenêtres de 20 bougies
    for window_start in (0..candles.len() - 20).step_by(10) {
        let window = &candles[window_start..window_start + 20];
        
        let high = window.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        let low = window.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        let range = high - low;
        let avg_volume = window.iter().map(|c| c.volume).sum::<f64>() / 20.0;
        
        let first_price = window[0].close;
        let last_price = window[19].close;
        let price_change = (last_price - first_price) / first_price;
        
        // Accumulation : range étroite, volume bas, prix stable
        if range < high * 0.02 && price_change.abs() < 0.01 && avg_volume < get_global_avg_volume(candles) {
            phases.push(WyckoffPhase {
                phase_type: "ACCUMULATION".into(),
                start_index: window_start,
                end_index: window_start + 20,
                confidence: 0.6,
            });
        }
        // Distribution : range étroite après hausse, volume élevé
        else if range < high * 0.02 && price_change > 0.05 && avg_volume > get_global_avg_volume(candles) * 1.2 {
            phases.push(WyckoffPhase {
                phase_type: "DISTRIBUTION".into(),
                start_index: window_start,
                end_index: window_start + 20,
                confidence: 0.7,
            });
        }
        // Markup : hausse continue avec volume croissant
        else if price_change > 0.03 && avg_volume > get_global_avg_volume(candles) {
            phases.push(WyckoffPhase {
                phase_type: "MARKUP".into(),
                start_index: window_start,
                end_index: window_start + 20,
                confidence: 0.75,
            });
        }
        // Markdown : baisse continue avec volume élevé
        else if price_change < -0.03 && avg_volume > get_global_avg_volume(candles) {
            phases.push(WyckoffPhase {
                phase_type: "MARKDOWN".into(),
                start_index: window_start,
                end_index: window_start + 20,
                confidence: 0.75,
            });
        }
    }
    
    phases
}

fn get_global_avg_volume(candles: &[Candle]) -> f64 {
    if candles.is_empty() { return 0.0; }
    candles.iter().map(|c| c.volume).sum::<f64>() / candles.len() as f64
}