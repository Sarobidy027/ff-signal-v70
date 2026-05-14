pub mod pools;
pub mod inducement;
pub mod stop_hunt_detector;

use crate::types::Candle;
use pools::find_liquidity_pools;
use inducement::find_inducements;
use stop_hunt_detector::find_stop_hunts;

#[derive(Clone, Debug)]
pub struct LiquidityInfo {
    pub pools: Vec<LiquidityPool>,
    pub inducements: Vec<Inducement>,
    pub stop_hunts: Vec<StopHunt>,
}

#[derive(Clone, Debug)]
pub struct LiquidityPool {
    pub index: usize,
    pub price: f64,
    pub pool_type: String,
    pub count: usize,
}

#[derive(Clone, Debug)]
pub struct Inducement {
    pub index: usize,
    pub direction: String,
    pub price: f64,
}

#[derive(Clone, Debug)]
pub struct StopHunt {
    pub index: usize,
    pub direction: String,
    pub price: f64,
}

pub fn detect(candles: &[Candle]) -> LiquidityInfo {
    let pools = find_liquidity_pools(candles);
    let inducements = find_inducements(candles);
    let stop_hunts = find_stop_hunts(candles);

    LiquidityInfo {
        pools,
        inducements,
        stop_hunts,
    }
}