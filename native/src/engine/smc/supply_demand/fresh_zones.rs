use crate::types::Candle;
use super::super::models::SupplyDemandZone;

/// Identification des zones "fraîches" (non touchées depuis leur création)
pub fn identify(all_zones: &[SupplyDemandZone], candles: &[Candle]) -> Vec<SupplyDemandZone> {
    let mut fresh_zones = Vec::new();
    
    for zone in all_zones {
        let mut is_fresh = true;
        let mut touches = 0;
        
        // Vérifier si le prix a touché la zone après sa création
        for i in zone.index + 1..candles.len() {
            let candle = &candles[i];
            
            match zone.zone_type.as_str() {
                "DEMAND" => {
                    if candle.low <= zone.high && candle.high >= zone.low {
                        touches += 1;
                        
                        // Si le prix traverse complètement la zone, elle n'est plus fraîche
                        if candle.close < zone.low {
                            is_fresh = false;
                            break;
                        }
                    }
                },
                "SUPPLY" => {
                    if candle.high >= zone.low && candle.low <= zone.high {
                        touches += 1;
                        
                        if candle.close > zone.high {
                            is_fresh = false;
                            break;
                        }
                    }
                },
                _ => {}
            }
        }
        
        if is_fresh || touches <= 1 {
            let mut fresh_zone = zone.clone();
            fresh_zone.is_fresh = is_fresh;
            fresh_zone.touches = touches;
            fresh_zones.push(fresh_zone);
        }
    }
    
    fresh_zones
}