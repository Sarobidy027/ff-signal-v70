use crate::types::Candle;
use super::super::models::EffortResultAnalysis;

/// Loi de Wyckoff : Effort vs Result
/// - Effort (volume) doit produire un résultat (mouvement du prix)
/// - Si effort sans résultat = faiblesse
/// - Si résultat sans effort = manipulation
pub fn evaluate(candles: &[Candle]) -> EffortResultAnalysis {
    if candles.len() < 10 {
        return EffortResultAnalysis {
            alignment: "NEUTRAL".into(),
            strength: 0.0,
            description: "Insufficient data".into(),
        };
    }
    
    // Analyser les 5 dernières bougies
    let last_5 = &candles[candles.len() - 5..];
    
    let price_change = (last_5[4].close - last_5[0].close).abs() / last_5[0].close;
    let avg_volume: f64 = last_5.iter().map(|c| c.volume).sum::<f64>() / 5.0;
    let volume_change = (last_5[4].volume - last_5[0].volume) / last_5[0].volume;
    
    let global_avg_volume: f64 = candles.iter()
        .map(|c| c.volume).sum::<f64>() / candles.len() as f64;
    
    let relative_volume = avg_volume / global_avg_volume.max(1.0);
    
    let (alignment, strength, description) = if price_change > 0.01 && relative_volume > 1.3 {
        ("EFFORT_RESULT".into(), 0.8, "Effort confirmé par le résultat : tendance valide".into())
    } else if price_change < 0.005 && relative_volume > 1.5 {
        ("NO_EFFORT_RESULT".into(), 0.7, "Volume élevé sans mouvement significatif : absorption".into())
    } else if price_change > 0.01 && relative_volume < 0.7 {
        ("REVERSE_EFFORT".into(), 0.6, "Mouvement sans volume : possible manipulation".into())
    } else {
        ("NEUTRAL".into(), 0.3, "Pas de signal clair".into())
    };
    
    EffortResultAnalysis {
        alignment,
        strength,
        description,
    }
}