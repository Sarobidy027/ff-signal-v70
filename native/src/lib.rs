#![allow(unused_variables)]
#![allow(unused_imports)]
#![allow(dead_code)]
#![allow(unused_mut)]

#[macro_use]
extern crate napi_derive;

mod types;
pub mod engine;

pub use types::*;

#[napi]
pub fn analyze_instrument(_candles: Vec<Candle>, _config: AnalysisConfig) -> Vec<Signal> {
    Vec::new()
}