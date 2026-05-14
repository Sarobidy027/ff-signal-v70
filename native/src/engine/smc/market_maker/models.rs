use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct MMModel {
    pub model_type: String, // "MMM_BUY", "MMM_SELL"
    pub index: usize,
    pub price: f64,
    pub confidence: f64,
}

/// Détection des Market Maker Models (Buy/Sell)
pub fn detect(candles: &[Candle]) -> Vec<MMModel> {
    let mut models = Vec::new();
    if candles.len() < 15 { return models; }
    
    for i in 5..candles.len() - 5 {
        let prev_5 = &candles[i - 5..i];
        let curr = &candles[i];
        let next_5 = &candles[i + 1..(i + 6).min(candles.len())];
        
        if next_5.len() < 3 { continue; }
        
        // MMM Buy : accumulation, stop hunt sous un low, retournement haussier
        let prev_low = prev_5.iter().map(|c| c.low).fold(f64::MAX, f64::min);
        
        if curr.low < prev_low * 0.998 && next_5[0].close > curr.high {
            models.push(MMModel {
                model_type: "MMM_BUY".into(),
                index: i,
                price: curr.low,
                confidence: 0.7,
            });
        }
        
        // MMM Sell : distribution, stop hunt au-dessus d'un high, retournement baissier
        let prev_high = prev_5.iter().map(|c| c.high).fold(f64::MIN, f64::max);
        
        if curr.high > prev_high * 1.002 && next_5[0].close < curr.low {
            models.push(MMModel {
                model_type: "MMM_SELL".into(),
                index: i,
                price: curr.high,
                confidence: 0.7,
            });
        }
    }
    
    models
}