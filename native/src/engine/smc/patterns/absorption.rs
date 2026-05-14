use crate::types::Candle;
use super::super::models::PatternInfo;

/// Absorption : une bougie absorbe complètement le mouvement de la précédente
/// signalant un changement de contrôle
pub fn detect(candles: &[Candle]) -> Vec<PatternInfo> {
    let mut absorptions = Vec::new();
    if candles.len() < 3 { return absorptions; }
    
    for i in 2..candles.len() {
        let prev = &candles[i - 1];
        let curr = &candles[i];
        
        // Absorption haussière : bougie haussière englobe complètement la bougie baissière précédente
        if curr.close > curr.open && prev.close < prev.open {
            if curr.high > prev.high && curr.low < prev.low {
                let prev_body = (prev.open - prev.close).abs();
                let curr_body = (curr.close - curr.open).abs();
                let strength = if prev_body > 0.0 {
                    (curr_body / prev_body).min(2.0) / 2.0
                } else {
                    0.5
                };
                
                absorptions.push(PatternInfo {
                    pattern_type: "ABSORPTION_BULLISH".into(),
                    index: i,
                    price: curr.close,
                    strength,
                });
            }
        }
        
        // Absorption baissière : bougie baissière englobe complètement la bougie haussière précédente
        if curr.close < curr.open && prev.close > prev.open {
            if curr.high > prev.high && curr.low < prev.low {
                let prev_body = (prev.close - prev.open).abs();
                let curr_body = (curr.open - curr.close).abs();
                let strength = if prev_body > 0.0 {
                    (curr_body / prev_body).min(2.0) / 2.0
                } else {
                    0.5
                };
                
                absorptions.push(PatternInfo {
                    pattern_type: "ABSORPTION_BEARISH".into(),
                    index: i,
                    price: curr.close,
                    strength,
                });
            }
        }
    }
    
    absorptions
}