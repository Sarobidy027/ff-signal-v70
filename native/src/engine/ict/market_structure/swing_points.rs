use crate::types::Candle;
use super::SwingPoint;

pub fn detect_swings(candles: &[Candle]) -> Vec<SwingPoint> {
    let mut swings = Vec::new();
    if candles.len() < 3 { return swings; }
    for i in 1..candles.len()-1 {
        if candles[i].high > candles[i-1].high && candles[i].high > candles[i+1].high {
            swings.push(SwingPoint { index: i, price: candles[i].high, is_high: true });
        }
        if candles[i].low < candles[i-1].low && candles[i].low < candles[i+1].low {
            swings.push(SwingPoint { index: i, price: candles[i].low, is_high: false });
        }
    }
    swings
}