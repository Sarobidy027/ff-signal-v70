use crate::types::Candle;
use super::OrderBlock;

pub fn find_vacuums(candles: &[Candle], base_obs: &[OrderBlock]) -> Vec<OrderBlock> {
    let mut vacuums = Vec::new();
    for ob in base_obs.iter().filter(|o| o.ob_type == "BASE") {
        let ob_high = ob.high;
        let ob_low = ob.low;
        let ob_mid = (ob_high + ob_low) / 2.0f64;
        let mut crossed = false;
        let mut cross_index: usize = 0;
        for i in (ob.index + 1)..candles.len() {
            if !crossed {
                if candles[i].close < ob_low || candles[i].close > ob_high {
                    crossed = true;
                    cross_index = i;
                }
            } else {
                if (i - cross_index) <= 5 {
                    let distance_to_mid = (candles[i].close - ob_mid).abs();
                    let ob_range = ob_high - ob_low;
                    if distance_to_mid < ob_range * 0.3f64 {
                        vacuums.push(OrderBlock {
                            index: i,
                            high: ob_high,
                            low: ob_low,
                            ob_type: "VACUUM".into(),
                            direction: if candles[i].close > ob_mid { "BULLISH".into() } else { "BEARISH".into() },
                        });
                        break;
                    }
                }
            }
        }
    }
    vacuums
}