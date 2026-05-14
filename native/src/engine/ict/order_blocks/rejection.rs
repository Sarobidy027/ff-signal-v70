use crate::types::Candle;
use super::OrderBlock;

pub fn find_rejections(candles: &[Candle], base_obs: &[OrderBlock]) -> Vec<OrderBlock> {
    let mut rejections = Vec::new();
    for ob in base_obs.iter().filter(|o| o.ob_type == "BASE") {
        for i in (ob.index + 1)..candles.len() {
            let candle = &candles[i];
            let body = (candle.close - candle.open).abs();
            let upper_wick = candle.high - candle.close.max(candle.open);
            let lower_wick = candle.close.min(candle.open) - candle.low;
            let total_range = candle.high - candle.low;
            if total_range <= 0.0 { continue; }
            let ob_high = ob.high;
            let ob_low = ob.low;
            if candle.low <= ob_low && candle.close > ob_low && lower_wick > body * 1.5 {
                rejections.push(OrderBlock {
                    index: i,
                    high: ob_high,
                    low: ob_low,
                    ob_type: "REJECTION".into(),
                    direction: "BULLISH".into(),
                });
            }
            if candle.high >= ob_high && candle.close < ob_high && upper_wick > body * 1.5 {
                rejections.push(OrderBlock {
                    index: i,
                    high: ob_high,
                    low: ob_low,
                    ob_type: "REJECTION".into(),
                    direction: "BEARISH".into(),
                });
            }
            if candle.close > ob_high * 1.1 || candle.close < ob_low * 0.9 {
                break;
            }
        }
    }
    rejections
}