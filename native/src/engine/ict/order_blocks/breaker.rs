use crate::types::Candle;
use super::OrderBlock;

pub fn find_breakers(candles: &[Candle], base_obs: &[OrderBlock]) -> Vec<OrderBlock> {
    let mut breakers = Vec::new();
    if candles.len() < 5 { return breakers; }
    for ob in base_obs.iter().filter(|o| o.ob_type == "BASE") {
        let ob_high = ob.high;
        let ob_low = ob.low;
        for i in (ob.index + 1)..candles.len() {
            let curr_candle = &candles[i];
            let prev_candle = &candles[i - 1];
            if curr_candle.close < ob_low && prev_candle.close >= ob_low {
                for j in (i + 1)..candles.len() {
                    if candles[j].high >= ob_low && candles[j].low <= ob_low {
                        breakers.push(OrderBlock {
                            index: j,
                            high: ob_high,
                            low: ob_low,
                            ob_type: "BREAKER".into(),
                            direction: "BEARISH".into(),
                        });
                        break;
                    }
                }
                break;
            }
            if curr_candle.close > ob_high && prev_candle.close <= ob_high {
                for j in (i + 1)..candles.len() {
                    if candles[j].high >= ob_high && candles[j].low <= ob_high {
                        breakers.push(OrderBlock {
                            index: j,
                            high: ob_high,
                            low: ob_low,
                            ob_type: "BREAKER".into(),
                            direction: "BULLISH".into(),
                        });
                        break;
                    }
                }
                break;
            }
        }
    }
    breakers
}