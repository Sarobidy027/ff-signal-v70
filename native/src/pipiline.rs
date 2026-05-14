use crate::engine::{ict, smc, vsa, fundamental, hybrid};
use crate::types::*;

pub fn analyze_instrument(candles: &[Candle], config: &AnalysisConfig) -> Vec<Signal> {
    let ict_signals = ict::analyze(candles, config);
    let smc_signals = smc::analyze(candles, config);
    let vsa_signals = vsa::analyze(candles, config);
    let fundamental_signals = fundamental::analyze(candles, config);

    hybrid::cross_validate_and_filter(ict_signals, smc_signals, vsa_signals, fundamental_signals, config)
}