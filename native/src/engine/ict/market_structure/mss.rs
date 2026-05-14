use super::{SwingPoint, BreakOfStructure, MarketStructureShift};

pub fn detect_mss(_swings: &[SwingPoint], bos: &[BreakOfStructure]) -> Vec<MarketStructureShift> {
    let mut mss_list = Vec::new();
    for b in bos {
        mss_list.push(MarketStructureShift {
            index: b.index,
            direction: b.direction.clone(),
        });
    }
    mss_list
}