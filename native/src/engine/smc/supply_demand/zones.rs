use crate::types::Candle;
use super::super::models::SupplyDemandZone;

/// Identification des zones Supply/Demand basées sur les retournements
pub fn find_zones(candles: &[Candle]) -> Vec<SupplyDemandZone> {
    let mut zones = Vec::new();
    if candles.len() < 5 { return zones; }

    for i in 2..candles.len() - 2 {
        let prev = &candles[i - 1];
        let curr = &candles[i];
        let next = &candles[i + 1];

        // Zone de demande (Demand) : creux avec retournement haussier
        if curr.low < prev.low && curr.low < next.low {
            if curr.close > curr.open || next.close > next.open {
                zones.push(SupplyDemandZone {
                    zone_type: "DEMAND".into(),
                    high: curr.high,
                    low: curr.low,
                    index: i,
                    is_fresh: true,
                    strength: 0.5,
                    touches: 1,
                });
            }
        }

        // Zone d'offre (Supply) : sommet avec retournement baissier
        if curr.high > prev.high && curr.high > next.high {
            if curr.close < curr.open || next.close < next.open {
                zones.push(SupplyDemandZone {
                    zone_type: "SUPPLY".into(),
                    high: curr.high,
                    low: curr.low,
                    index: i,
                    is_fresh: true,
                    strength: 0.5,
                    touches: 1,
                });
            }
        }
    }

    zones
}