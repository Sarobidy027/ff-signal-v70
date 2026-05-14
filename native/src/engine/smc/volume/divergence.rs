use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct DivergenceInfo {
    pub index: usize,
    pub divergence_type: String, // "BULLISH", "BEARISH", "HIDDEN_BULLISH", "HIDDEN_BEARISH"
    pub price: f64,
    pub strength: f64,
}

/// Détection des divergences prix/volume et prix/RSI-like
pub fn detect_divergence(candles: &[Candle]) -> Vec<DivergenceInfo> {
    let mut divergences = Vec::new();
    if candles.len() < 20 { return divergences; }
    
    // Points hauts et bas pour comparer
    let swings = find_swing_points(candles);
    if swings.len() < 4 { return divergences; }
    
    // Comparer deux swings successifs
    for i in 1..swings.len() {
        let prev = &swings[i - 1];
        let curr = &swings[i];
        
        if prev.is_high && curr.is_high {
            // Deux sommets successifs
            let prev_vol = avg_volume_around(&candles, prev.index, 3);
            let curr_vol = avg_volume_around(&candles, curr.index, 3);
            
            // Divergence baissière : prix plus haut, volume plus bas
            if curr.price > prev.price && curr_vol < prev_vol * 0.9 {
                divergences.push(DivergenceInfo {
                    index: curr.index,
                    divergence_type: "BEARISH".into(),
                    price: curr.price,
                    strength: 0.7,
                });
            }
            
            // Hidden divergence haussière : prix plus bas, volume plus haut
            if curr.price < prev.price && curr_vol > prev_vol * 1.1 {
                divergences.push(DivergenceInfo {
                    index: curr.index,
                    divergence_type: "HIDDEN_BULLISH".into(),
                    price: curr.price,
                    strength: 0.5,
                });
            }
        }
        
        if !prev.is_high && !curr.is_high {
            // Deux creux successifs
            let prev_vol = avg_volume_around(&candles, prev.index, 3);
            let curr_vol = avg_volume_around(&candles, curr.index, 3);
            
            // Divergence haussière : prix plus bas, volume plus bas
            if curr.price < prev.price && curr_vol < prev_vol * 0.9 {
                divergences.push(DivergenceInfo {
                    index: curr.index,
                    divergence_type: "BULLISH".into(),
                    price: curr.price,
                    strength: 0.7,
                });
            }
            
            // Hidden divergence baissière : prix plus haut, volume plus haut
            if curr.price > prev.price && curr_vol > prev_vol * 1.1 {
                divergences.push(DivergenceInfo {
                    index: curr.index,
                    divergence_type: "HIDDEN_BEARISH".into(),
                    price: curr.price,
                    strength: 0.5,
                });
            }
        }
    }
    
    divergences
}

#[derive(Clone, Debug)]
struct SwingPoint {
    index: usize,
    price: f64,
    is_high: bool,
}

fn find_swing_points(candles: &[Candle]) -> Vec<SwingPoint> {
    let mut swings = Vec::new();
    if candles.len() < 3 { return swings; }
    
    for i in 1..candles.len() - 1 {
        if candles[i].high > candles[i - 1].high && candles[i].high > candles[i + 1].high {
            swings.push(SwingPoint { index: i, price: candles[i].high, is_high: true });
        }
        if candles[i].low < candles[i - 1].low && candles[i].low < candles[i + 1].low {
            swings.push(SwingPoint { index: i, price: candles[i].low, is_high: false });
        }
    }
    
    swings
}

fn avg_volume_around(candles: &[Candle], center: usize, radius: usize) -> f64 {
    let start = if center >= radius { center - radius } else { 0 };
    let end = (center + radius + 1).min(candles.len());
    
    let count = end - start;
    if count == 0 { return 0.0; }
    
    candles[start..end].iter().map(|c| c.volume).sum::<f64>() / count as f64
}