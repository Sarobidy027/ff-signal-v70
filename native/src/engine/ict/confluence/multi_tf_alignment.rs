use crate::types::Candle;
use super::ConfluenceInfo;

pub fn check(candles: &[Candle]) -> Option<ConfluenceInfo> {
    if candles.len() < 50 {
        return None;
    }

    let sma_short = calculate_sma(candles, 10);
    let sma_medium = calculate_sma(candles, 20);
    let sma_long = calculate_sma(candles, 50);

    let current_price = candles.last()?.close;

    if current_price > sma_short && sma_short > sma_medium && sma_medium > sma_long {
        let strength = calculate_alignment_strength(
            current_price, sma_short, sma_medium, sma_long, "BULLISH"
        );
        return Some(ConfluenceInfo {
            multi_tf_aligned: true,
            smr_detected: false,
            turtle_soup_detected: false,
            direction: "BULLISH".into(),
            strength,
        });
    }

    if current_price < sma_short && sma_short < sma_medium && sma_medium < sma_long {
        let strength = calculate_alignment_strength(
            current_price, sma_short, sma_medium, sma_long, "BEARISH"
        );
        return Some(ConfluenceInfo {
            multi_tf_aligned: true,
            smr_detected: false,
            turtle_soup_detected: false,
            direction: "BEARISH".into(),
            strength,
        });
    }

    None
}

fn calculate_sma(candles: &[Candle], period: usize) -> f64 {
    let len = candles.len();
    if len < period {
        return candles.last().map(|c| c.close).unwrap_or(0.0);
    }
    let sum: f64 = candles[len - period..].iter().map(|c| c.close).sum();
    sum / period as f64
}

fn calculate_alignment_strength(
    price: f64,
    sma_short: f64,
    sma_medium: f64,
    sma_long: f64,
    direction: &str,
) -> f64 {
    let total_range = (price - sma_long).abs();
    if total_range <= 0.0 {
        return 0.5;
    }

    match direction {
        "BULLISH" => {
            let separation = (sma_short - sma_long) / total_range;
            if separation > 1.0 { 1.0 } else if separation < 0.0 { 0.0 } else { separation }
        }
        "BEARISH" => {
            let separation = (sma_long - sma_short) / total_range;
            if separation > 1.0 { 1.0 } else if separation < 0.0 { 0.0 } else { separation }
        }
        _ => 0.0,
    }
}