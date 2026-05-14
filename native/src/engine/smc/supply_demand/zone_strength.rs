use crate::types::Candle;
use super::super::models::SupplyDemandZone;

/// Évaluation de la force des zones Supply/Demand
pub fn evaluate(fresh_zones: &[SupplyDemandZone], candles: &[Candle]) -> Vec<SupplyDemandZone> {
    let mut evaluated = Vec::new();
    
    for zone in fresh_zones {
        let mut strength = zone.strength;
        
        // Force basée sur le type de retournement
        if let Some(origin_candle) = candles.get(zone.index) {
            let range = origin_candle.high - origin_candle.low;
            if range > 0.0 {
                let body = (origin_candle.close - origin_candle.open).abs();
                let body_ratio = body / range;
                
                // Un grand corps indique une conviction plus forte
                strength += body_ratio * 0.2;
                
                // Le prix de clôture par rapport à la zone
                match zone.zone_type.as_str() {
                    "DEMAND" => {
                        let close_position = (origin_candle.close - origin_candle.low) / range;
                        strength += close_position * 0.2;
                    },
                    "SUPPLY" => {
                        let close_position = (origin_candle.high - origin_candle.close) / range;
                        strength += close_position * 0.2;
                    },
                    _ => {}
                }
            }
        }
        
        // Bonus pour zone fraîche (jamais touchée)
        if zone.is_fresh && zone.touches == 0 {
            strength += 0.15;
        }
        
        // Bonus/Malus selon le nombre de touches
        if zone.touches == 1 {
            strength += 0.05;
        } else if zone.touches > 2 {
            strength -= 0.1;
        }
        
        let mut eval_zone = zone.clone();
        eval_zone.strength = strength.min(1.0).max(0.1);
        evaluated.push(eval_zone);
    }
    
    evaluated
}