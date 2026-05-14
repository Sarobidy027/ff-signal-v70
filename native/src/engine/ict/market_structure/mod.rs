pub mod swing_points;
pub mod bos_choch;
pub mod mss;

use crate::types::Candle;
use swing_points::detect_swings;
use bos_choch::detect_bos_choch;
use mss::detect_mss;

#[derive(Clone, Debug)]
pub struct StructureInfo {
    pub swings: Vec<SwingPoint>,
    pub bos: Vec<BreakOfStructure>,
    pub choch: Vec<ChangeOfCharacter>,
    pub mss: Vec<MarketStructureShift>,
}

#[derive(Clone, Debug)]
pub struct SwingPoint {
    pub index: usize,
    pub price: f64,
    pub is_high: bool,
}

#[derive(Clone, Debug)]
pub struct BreakOfStructure {
    pub index: usize,
    pub direction: String,
}

#[derive(Clone, Debug)]
pub struct ChangeOfCharacter {
    pub index: usize,
    pub from: String,
    pub to: String,
}

#[derive(Clone, Debug)]
pub struct MarketStructureShift {
    pub index: usize,
    pub direction: String,
}

pub fn detect(candles: &[Candle]) -> StructureInfo {
    let swings = detect_swings(candles);
    let (bos, choch) = detect_bos_choch(candles, &swings);
    let mss = detect_mss(&swings, &bos);
    StructureInfo {
        swings,
        bos,
        choch,
        mss,
    }
}