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

/// Construit un signal SMC à partir des éléments détectés
pub fn build(
    candles: &[Candle],
    pattern: &PatternInfo,
    sd_zones: &[SupplyDemandZone],
    volume: &VolumeAnalysis,
    wyckoff_phases: &[WyckoffPhase],
) -> Option<BuiltSignal> {
    if candles.is_empty() { return None; }

    let current_price = candles.last()?.close;
    let atr = calculate_atr(candles, 14);

    let direction = determine_direction(pattern, wyckoff_phases);
    if direction.is_empty() { return None; }

    let entry = calculate_entry(current_price, &direction, sd_zones, pattern, &atr);

    let (stop_loss, take_profit, signal_type) = calculate_levels(
        entry, &direction, &atr, current_price, candles
    );

    Some(BuiltSignal {
        direction,
        entry,
        stop_loss,
        take_profit,
        signal_type,
    })
}

fn determine_direction(pattern: &PatternInfo, wyckoff_phases: &[WyckoffPhase]) -> String {
    match pattern.pattern_type.as_str() {
        "SPRING" | "TERMINAL_SHAKEOUT_BULLISH" | "ABSORPTION_BULLISH" => "BUY".into(),
        "UPTHRUST" | "TERMINAL_SHAKEOUT_BEARISH" | "ABSORPTION_BEARISH" => "SELL".into(),
        _ => {
            if let Some(last_phase) = wyckoff_phases.last() {
                match last_phase.phase_type.as_str() {
                    "ACCUMULATION" | "MARKUP" => "BUY".into(),
                    "DISTRIBUTION" | "MARKDOWN" => "SELL".into(),
                    _ => String::new(),
                }
            } else {
                String::new()
            }
        }
    }
}

fn calculate_entry(
    current_price: f64,
    direction: &str,
    sd_zones: &[SupplyDemandZone],
    pattern: &PatternInfo,
    atr: &f64,
) -> f64 {
    let relevant_zones: Vec<&SupplyDemandZone> = sd_zones.iter()
        .filter(|z| match direction {
            "BUY" => z.zone_type == "DEMAND",
            "SELL" => z.zone_type == "SUPPLY",
            _ => false,
        })
        .collect();

    if relevant_zones.is_empty() {
        return pattern.price;
    }

    let nearest_zone = relevant_zones.iter()
        .min_by(|a, b| {
            let dist_a = (a.low - current_price).abs();
            let dist_b = (b.low - current_price).abs();
            if dist_a < dist_b { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater }
        });

    if let Some(zone) = nearest_zone {
        match direction {
            "BUY" => {
                let candidate = current_price - atr * 0.5;
                if zone.low > candidate { zone.low } else { candidate }
            },
            "SELL" => {
                let candidate = current_price + atr * 0.5;
                if zone.high < candidate { zone.high } else { candidate }
            },
            _ => current_price,
        }
    } else {
        pattern.price
    }
}

fn calculate_levels(
    entry: f64,
    direction: &str,
    atr: &f64,
    current_price: f64,
    candles: &[Candle],
) -> (f64, f64, String) {
    let min_rr = 1.5;
    let sl_multiplier = 1.5;
    let tp_multiplier = sl_multiplier * min_rr;

    match direction {
        "BUY" => {
            let stop_loss = entry - atr * sl_multiplier;
            let take_profit = entry + atr * tp_multiplier;
            let signal_type = determine_signal_type(atr, &current_price, candles);
            (stop_loss, take_profit, signal_type)
        },
        "SELL" => {
            let stop_loss = entry + atr * sl_multiplier;
            let take_profit = entry - atr * tp_multiplier;
            let signal_type = determine_signal_type(atr, &current_price, candles);
            (stop_loss, take_profit, signal_type)
        },
        _ => (0.0, 0.0, "UNKNOWN".into()),
    }
}

fn determine_signal_type(atr: &f64, current_price: &f64, _candles: &[Candle]) -> String {
    let atr_percent = atr / current_price;

    if atr_percent < 0.001 {
        "SCALP".into()
    } else if atr_percent < 0.005 {
        "DAY".into()
    } else {
        "SWING".into()
    }
}

fn calculate_atr(candles: &[Candle], period: usize) -> f64 {
    if candles.len() < 2 { return 0.0; }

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
    if lookback == 0 { return 0.0; }

    let sum: f64 = tr_values.iter().rev().take(lookback).sum();
    sum / lookback as f64
}