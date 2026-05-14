use crate::types::*;
use super::{
    confidence, signal_builder,
    market_structure,
    order_blocks,
    imbalances,
    liquidity,
    time_price,
    confluence,
};

pub fn analyze(candles: &[Candle], config: &AnalysisConfig) -> Vec<StrategySignal> {
    let mut signals = Vec::new();

    let structure = market_structure::detect(candles);
    let obs = order_blocks::find(candles);
    let fvgs = imbalances::detect_fvg(candles);
    let liquidity_pools = liquidity::detect(candles);
    let killzone_active = time_price::is_killzone_active(config);
    let premium_discount = time_price::premium_discount(candles);
    let confluences = confluence::evaluate(candles, &structure);

    for conf in &confluences {
        let conf_score = confidence::calculate(
            conf,
            &structure,
            &obs,
            &fvgs,
            &liquidity_pools,
            killzone_active,
            &premium_discount,
        );
        if conf_score >= config.ict_confidence_threshold {
            if let Some(signal) = signal_builder::build(candles, conf, &structure, &obs, &fvgs) {
                signals.push(StrategySignal {
                    direction: signal.direction.clone(),
                    entry: signal.entry,
                    stop_loss: signal.stop_loss,
                    take_profit: signal.take_profit,
                    confidence: conf_score,
                    signal_type: signal.signal_type,
                    metadata: "{}".into(),
                });
            }
        }
    }

    signals
}