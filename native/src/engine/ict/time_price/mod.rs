pub mod killzone;
pub mod premium_discount;
pub mod fib_tools;

use crate::types::*;
use killzone::evaluate_killzone;
use premium_discount::evaluate_premium_discount;
use fib_tools::calculate_fib_levels;

pub fn is_killzone_active(config: &AnalysisConfig) -> bool {
    evaluate_killzone(config)
}

pub fn premium_discount(candles: &[Candle]) -> f64 {
    evaluate_premium_discount(candles)
}