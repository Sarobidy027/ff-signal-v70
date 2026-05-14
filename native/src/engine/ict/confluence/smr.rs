use crate::types::Candle;
use super::super::market_structure::StructureInfo;

#[derive(Clone, Debug)]
pub struct SmrResult {
    pub direction: String,
    pub strength: f64,
}

pub fn detect(candles: &[Candle], structure: &StructureInfo) -> Option<SmrResult> {
    if structure.swings.len() < 3 { return None; }
    if candles.len() < 10 { return None; }

    let last_swings = &structure.swings[structure.swings.len() - 3..];

    if last_swings.len() >= 3 {
        let s1 = &last_swings[0];
        let s2 = &last_swings[1];
        let s3 = &last_swings[2];

        if s2.price < s1.price && s3.price > s2.price && s3.is_high {
            let strength = calculate_smr_strength(candles, "BEARISH");
            return Some(SmrResult {
                direction: "BEARISH".into(),
                strength,
            });
        }

        if s2.price > s1.price && s3.price < s2.price && !s3.is_high {
            let strength = calculate_smr_strength(candles, "BULLISH");
            return Some(SmrResult {
                direction: "BULLISH".into(),
                strength,
            });
        }
    }

    None
}

fn calculate_smr_strength(candles: &[Candle], direction: &str) -> f64 {
    if candles.len() < 5 { return 0.5; }

    let last_candle = &candles[candles.len() - 1];
    let range = last_candle.high - last_candle.low;
    if range <= 0.0 { return 0.5; }

    let body = (last_candle.close - last_candle.open).abs();
    let body_ratio = body / range;

    match direction {
        "BULLISH" => {
            if last_candle.close > last_candle.open {
                if body_ratio > 1.0 { 1.0 } else { body_ratio }
            } else {
                let score = body_ratio * 0.7;
                if score > 1.0 { 1.0 } else { score }
            }
        },
        "BEARISH" => {
            if last_candle.close < last_candle.open {
                if body_ratio > 1.0 { 1.0 } else { body_ratio }
            } else {
                let score = body_ratio * 0.7;
                if score > 1.0 { 1.0 } else { score }
            }
        },
        _ => 0.5,
    }
}