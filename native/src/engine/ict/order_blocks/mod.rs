pub mod base_ob;
pub mod breaker;
pub mod mitigation;
pub mod rejection;
pub mod vacuum;

use crate::types::Candle;
use base_ob::find_base_obs;
use breaker::find_breakers;
use mitigation::find_mitigations;
use rejection::find_rejections;
use vacuum::find_vacuums;

#[derive(Clone, Debug)]
pub struct OrderBlock {
    pub index: usize,
    pub high: f64,
    pub low: f64,
    pub ob_type: String,
    pub direction: String,
}

pub fn find(candles: &[Candle]) -> Vec<OrderBlock> {
    let base_obs = find_base_obs(candles);
    let mut all_obs = Vec::new();

    all_obs.extend(base_obs.clone());
    all_obs.extend(find_breakers(candles, &base_obs));
    all_obs.extend(find_mitigations(candles, &base_obs));
    all_obs.extend(find_rejections(candles, &base_obs));
    all_obs.extend(find_vacuums(candles, &base_obs));

    all_obs
}