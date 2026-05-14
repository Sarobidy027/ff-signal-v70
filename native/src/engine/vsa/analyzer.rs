use crate::types::*;
use super::*;

pub fn analyze(candles: &[Candle], config: &AnalysisConfig) -> Vec<StrategySignal> {
    let mut signals = Vec::new();

    let spread_analysis = spread::analysis::analyze_spread(candles);
    let _narrow_spreads = spread::narrow_spread::detect_narrow(candles);
    let _wide_spreads = spread::wide_spread::detect_wide(candles);

    let vol_relative = volume::relative::calculate_relative(candles);
    let _stopping_volumes = volume::stopping::detect_stopping(candles);
    let _climaxes = volume::climax::detect_climax(candles);

    let upthrusts = bars::upthrust::detect(candles);
    let reverse_upthrusts = bars::reverse_upthrust::detect(candles);
    let no_demands = bars::no_demand::detect(candles);
    let no_supplies = bars::no_supply::detect(candles);

    let wyckoff_law = effort_result::wyckoff_law::evaluate(candles);
    let _absorptions = effort_result::absorption::detect(candles);

    let mut all_bars = Vec::new();
    all_bars.extend(upthrusts);
    all_bars.extend(reverse_upthrusts);
    all_bars.extend(no_demands);
    all_bars.extend(no_supplies);

    for bar in &all_bars {
        let conf = confidence::calculate(
            &spread_analysis,
            &vol_relative,
            bar,
            &wyckoff_law,
        );

        if conf >= config.vsa_confidence_threshold {
            if let Some(signal) = signal_builder::build(
                candles, bar, &spread_analysis, &vol_relative
            ) {
                signals.push(StrategySignal {
                    direction: signal.direction.clone(),
                    entry: signal.entry,
                    stop_loss: signal.stop_loss,
                    take_profit: signal.take_profit,
                    confidence: conf,
                    signal_type: signal.signal_type,
                    metadata: format!("{{\"bar_type\":\"{}\"}}", bar.bar_type),
                });
            }
        }
    }

    signals
}