use crate::types::Candle;
use super::OrderBlock;

pub fn find_mitigations(candles: &[Candle], base_obs: &[OrderBlock]) -> Vec<OrderBlock> {
    let mut mitigations = Vec::new();
    for ob in base_obs.iter().filter(|o| o.ob_type == "BASE") {
        let ob_high = ob.high;
        let ob_low = ob.low;
        let ob_range = ob_high - ob_low;
        if ob_range <= 0.0 { continue; }
        for i in (ob.index + 1)..candles.len() {
            let candle = &candles[i];
            let penetration = if ob_low < ob_high {
                if candle.low <= ob_high && candle.low > ob_low && candle.close > ob_low {
                    Some("PARTIAL_UPPER")
                } else if candle.high >= ob_low && candle.high < ob_high && candle.close < ob_high {
                    Some("PARTIAL_LOWER")
                } else {
                    None
                }
            } else {
                None
            };
            if let Some(mit_type) = penetration {
                let depth = if mit_type == "PARTIAL_UPPER" {
                    (ob_high - candle.low) / ob_range
                } else {
                    (candle.high - ob_low) / ob_range
                };
                if depth >= 0.5 {
                    mitigations.push(OrderBlock {
                        index: i,
                        high: ob_high,
                        low: ob_low,
                        ob_type: "MITIGATION".into(),
                        direction: if mit_type == "PARTIAL_UPPER" { "BULLISH".into() } else { "BEARISH".into() },
                    });
                }
            }
            if candle.low < ob_low || candle.high > ob_high {
                break;
            }
        }
    }
    mitigations
}