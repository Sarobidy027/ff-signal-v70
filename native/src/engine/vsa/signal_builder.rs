use crate::types::Candle;
use super::models::*;

#[derive(Clone, Debug)]
pub struct BuiltSignal {
    pub direction: String,
    pub entry: f64,
    pub stop_loss: f64,
    pub take_profit: f64,
    pub signal_type: String,
}

pub fn build(
    candles: &[Candle],
    bar: &BarAnalysis,
    _spread: &SpreadAnalysis,
    _volume: &VolumeAnalysisVsa,
) -> Option<BuiltSignal> {
    if candles.is_empty() { return None; }

    let current_price = candles.last()?.close;
    let atr = calculate_atr(candles, 14);

    let direction = match bar.bar_type.as_str() {
        "UPTHRUST" | "NO_DEMAND" => "SELL".to_string(),
        "REVERSE_UPTHRUST" | "NO_SUPPLY" => "BUY".to_string(),
        _ => return None,
    };

    let entry = match bar.bar_type.as_str() {
        "UPTHRUST" => bar.price.min(current_price),
        "NO_DEMAND" => bar.price,
        "REVERSE_UPTHRUST" => bar.price.max(current_price),
        "NO_SUPPLY" => bar.price,
        _ => current_price,
    };

    let (stop_loss, take_profit, signal_type) = calculate_levels(
        entry, &direction, &atr, current_price
    );

    Some(BuiltSignal {
        direction,
        entry,
        stop_loss,
        take_profit,
        signal_type,
    })
}

fn calculate_levels(
    entry: f64,
    direction: &str,
    atr: &f64,
    current_price: f64,
) -> (f64, f64, String) {
    let min_rr = 1.5f64;
    let sl_multiplier = 1.5f64;
    let tp_multiplier = sl_multiplier * min_rr;

    match direction {
        "BUY" => {
            let stop_loss = entry - atr * sl_multiplier;
            let take_profit = entry + atr * tp_multiplier;
            let signal_type = determine_signal_type(atr, &current_price);
            (stop_loss, take_profit, signal_type)
        },
        "SELL" => {
            let stop_loss = entry + atr * sl_multiplier;
            let take_profit = entry - atr * tp_multiplier;
            let signal_type = determine_signal_type(atr, &current_price);
            (stop_loss, take_profit, signal_type)
        },
        _ => (0.0f64, 0.0f64, "UNKNOWN".into()),
    }
}

fn determine_signal_type(atr: &f64, current_price: &f64) -> String {
    let atr_percent = atr / current_price;
    if atr_percent < 0.001f64 {
        "SCALP".into()
    } else if atr_percent < 0.005f64 {
        "DAY".into()
    } else {
        "SWING".into()
    }
}

fn calculate_atr(candles: &[Candle], period: usize) -> f64 {
    if candles.len() < 2 { return 0.0f64; }
    let mut tr_values = Vec::new();
    for i in 1..candles.len() {
        let prev = &candles[i - 1];
        let curr = &candles[i];
        let tr1 = curr.high - curr.low;
        let tr2 = (curr.high - prev.close).abs();
        let tr3 = (curr.low - prev.close).abs();
        tr_values.push(tr1.max(tr2).max(tr3));
    }
    let lookback = if period < tr_values.len() { period } else { tr_values.len() };
    if lookback == 0 { return 0.0f64; }
    let sum: f64 = tr_values.iter().rev().take(lookback).sum();
    sum / lookback as f64
}