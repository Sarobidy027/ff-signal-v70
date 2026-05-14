use crate::types::Candle;
use super::Imbalance;

/// Inversion Fair Value Gap : un FVG qui est ensuite comblé puis inversé
pub fn find_ifvgs(candles: &[Candle]) -> Vec<Imbalance> {
    let mut ifvgs = Vec::new();
    if candles.len() < 5 { return ifvgs; }
    
    // D'abord trouver les FVG normaux
    for i in 1..candles.len() - 3 {
        let prev = &candles[i - 1];
        let next = &candles[i + 1];
        
        // FVG haussier potentiel
        if next.low > prev.high {
            let gap_high = next.low;
            let gap_low = prev.high;
            
            // Vérifier si le prix comble puis inverse ce FVG
            for j in (i + 2)..candles.len().min(i + 10) {
                // Le prix entre dans le gap
                if candles[j].low <= gap_high && candles[j].high >= gap_low {
                    // Si le prix clôture sous le gap (inversion baissière)
                    if candles[j].close < gap_low {
                        ifvgs.push(Imbalance {
                            index: j,
                            high: gap_high,
                            low: gap_low,
                            imbalance_type: "IFVG".into(),
                            direction: "BEARISH".into(),
                        });
                        break;
                    }
                }
            }
        }
        
        // FVG baissier potentiel
        if next.high < prev.low {
            let gap_high = prev.low;
            let gap_low = next.high;
            
            for j in (i + 2)..candles.len().min(i + 10) {
                if candles[j].low <= gap_high && candles[j].high >= gap_low {
                    // Si le prix clôture au-dessus du gap (inversion haussière)
                    if candles[j].close > gap_high {
                        ifvgs.push(Imbalance {
                            index: j,
                            high: gap_high,
                            low: gap_low,
                            imbalance_type: "IFVG".into(),
                            direction: "BULLISH".into(),
                        });
                        break;
                    }
                }
            }
        }
    }
    
    ifvgs
}