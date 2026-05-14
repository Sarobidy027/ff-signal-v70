pub mod fvg;
pub mod ifvg;
pub mod volume_imbalance;
pub mod gap_detector;

use crate::types::Candle;
use fvg::find_fvgs;
use ifvg::find_ifvgs;
use volume_imbalance::find_volume_imbalances;
use gap_detector::find_gaps;

#[derive(Clone, Debug)]
pub struct Imbalance {
    pub index: usize,
    pub high: f64,
    pub low: f64,
    pub imbalance_type: String,
    pub direction: String,
}

pub fn detect_fvg(candles: &[Candle]) -> Vec<Imbalance> {
    let mut all_imbalances = Vec::new();
    all_imbalances.extend(find_fvgs(candles));
    all_imbalances.extend(find_ifvgs(candles));
    all_imbalances.extend(find_volume_imbalances(candles));
    all_imbalances.extend(find_gaps(candles));
    all_imbalances
}