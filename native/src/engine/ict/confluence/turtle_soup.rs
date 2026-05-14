use crate::types::Candle;
use super::super::market_structure::StructureInfo;

#[derive(Clone, Debug)]
pub struct TurtleSoupResult {
    pub direction: String,
    pub strength: f64,
}

pub fn detect(candles: &[Candle], structure: &StructureInfo) -> Option<TurtleSoupResult> {
    if candles.len() < 10 { return None; }
    if structure.swings.len() < 2 { return None; }

    let last_swing = structure.swings.last()?;
    let current_candle = candles.last()?;

    if !last_swing.is_high {
        let swing_low = last_swing.price;
        if current_candle.low < swing_low * 0.999 && current_candle.close > swing_low {
            let wick_size = swing_low - current_candle.low;
            let body_size = (current_candle.close - current_candle.open).abs();
            let strength = if body_size.max(wick_size) > 0.0 {
                let ratio = wick_size / body_size.max(wick_size);
                if ratio > 1.0 { 1.0 } else { ratio }
            } else {
                0.5
            };
            return Some(TurtleSoupResult {
                direction: "BULLISH".into(),
                strength: strength * 0.8,
            });
        }
    }

    if last_swing.is_high {
        let swing_high = last_swing.price;
        if current_candle.high > swing_high * 1.001 && current_candle.close < swing_high {
            let wick_size = current_candle.high - swing_high;
            let body_size = (current_candle.close - current_candle.open).abs();
            let strength = if body_size.max(wick_size) > 0.0 {
                let ratio = wick_size / body_size.max(wick_size);
                if ratio > 1.0 { 1.0 } else { ratio }
            } else {
                0.5
            };
            return Some(TurtleSoupResult {
                direction: "BEARISH".into(),
                strength: strength * 0.8,
            });
        }
    }

    None
}