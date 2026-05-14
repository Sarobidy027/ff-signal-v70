use crate::types::*;
use super::*;

pub fn analyze(candles: &[Candle], config: &AnalysisConfig) -> Vec<StrategySignal> {
    let mut signals = Vec::new();

    let wyckoff_phases = wyckoff::phases::detect_phases(candles);
    let _wyckoff_schematics = wyckoff::schematics::detect_schematics(candles);
    let _wyckoff_vol = wyckoff::volume_confirmation::confirm(candles);

    let vol_analysis = volume::analysis::analyze_volume(candles);
    let _vol_climax = volume::climax::detect_climax(candles);
    let _vol_div = volume::divergence::detect_divergence(candles);

    let springs = patterns::spring::detect(candles);
    let upthrusts = patterns::upthrust::detect(candles);
    let shakeouts = patterns::terminal_shakeout::detect(candles);
    let absorptions = patterns::absorption::detect(candles);

    let _delta = order_flow::delta::calculate(candles);
    let _footprint = order_flow::footprint::analyze(candles);
    let _poc = order_flow::poc::find(candles);

    let mm_models = market_maker::models::detect(candles);
    let _stop_hunts = market_maker::stop_hunts::detect(candles);
    let _liquidity_grabs = market_maker::liquidity_grabs::detect(candles);

    let sd_zones = supply_demand::zones::find_zones(candles);
    let fresh_zones = supply_demand::fresh_zones::identify(&sd_zones, candles);
    let _zone_strengths = supply_demand::zone_strength::evaluate(&fresh_zones, candles);

    let mut all_patterns = Vec::new();
    all_patterns.extend(springs);
    all_patterns.extend(upthrusts);
    all_patterns.extend(shakeouts);
    all_patterns.extend(absorptions);

    // Convertir Vec<MMModel> en Vec<MarketMakerModel>
    let mm_models_converted: Vec<super::models::MarketMakerModel> = mm_models
        .iter()
        .map(|m| super::models::MarketMakerModel {
            model_type: m.model_type.clone(),
            index: m.index,
            price: m.price,
            confidence: m.confidence,
        })
        .collect();

    for pattern in &all_patterns {
        let conf = confidence::calculate(
            &wyckoff_phases,
            &vol_analysis,
            pattern,
            &mm_models_converted,
            &fresh_zones,
        );

        if conf >= config.smc_confidence_threshold {
            if let Some(signal) = signal_builder::build(
                candles, pattern, &fresh_zones, &vol_analysis, &wyckoff_phases
            ) {
                signals.push(StrategySignal {
                    direction: signal.direction.clone(),
                    entry: signal.entry,
                    stop_loss: signal.stop_loss,
                    take_profit: signal.take_profit,
                    confidence: conf,
                    signal_type: signal.signal_type,
                    metadata: format!("{{\"pattern\":\"{}\"}}", pattern.pattern_type),
                });
            }
        }
    }

    signals
}