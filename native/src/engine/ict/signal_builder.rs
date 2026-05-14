use crate::types::Candle;
use super::market_structure::StructureInfo;
use super::order_blocks::OrderBlock;
use super::imbalances::Imbalance;
use super::confluence::ConfluenceInfo;

#[derive(Clone, Debug)]
pub struct BuiltSignal {
    pub direction: String,
    pub entry: f64,
    pub stop_loss: f64,
    pub take_profit: f64,
    pub signal_type: String,
}

/// Construit un signal ICT à partir des éléments détectés
pub fn build(
    candles: &[Candle],
    confluence: &ConfluenceInfo,
    structure: &StructureInfo,
    obs: &[OrderBlock],
    fvgs: &[Imbalance],
) -> Option<BuiltSignal> {
    if candles.is_empty() { return None; }
    
    let current_price = candles.last()?.close;
    let atr = calculate_atr(candles, 14);
    
    let direction = determine_direction(confluence, structure);
    if direction.is_empty() { return None; }
    
    // Déterminer l'entrée basée sur les OB et FVG
    let entry = calculate_entry(current_price, &direction, obs, fvgs, &atr);
    
    // Calculer SL et TP avec ratio R:R minimum 1:1.5
    let (stop_loss, take_profit, signal_type) = calculate_levels(
        entry, &direction, &atr, current_price, candles
    );
    
    Some(BuiltSignal {
        direction,
        entry,
        stop_loss,
        take_profit,
        signal_type,
    })
}

fn determine_direction(confluence: &ConfluenceInfo, structure: &StructureInfo) -> String {
    if confluence.direction == "BULLISH" || confluence.direction == "BEARISH" {
        return confluence.direction.clone();
    }
    
    // Fallback sur la structure
    if let Some(last_mss) = structure.mss.last() {
        return last_mss.direction.clone();
    }
    
    String::new()
}

fn calculate_entry(
    current_price: f64,
    direction: &str,
    obs: &[OrderBlock],
    fvgs: &[Imbalance],
    atr: &f64,
) -> f64 {
    // Chercher le meilleur point d'entrée dans les OB ou FVG
    let mut entry_zones: Vec<f64> = Vec::new();
    
    // Ajouter les zones OB
    for ob in obs.iter().filter(|o| o.ob_type == "BASE" || o.ob_type == "BREAKER") {
        entry_zones.push(ob.low);
        entry_zones.push(ob.high);
    }
    
    // Ajouter les zones FVG
    for fvg in fvgs.iter().filter(|f| f.imbalance_type == "FVG") {
        entry_zones.push(fvg.low);
        entry_zones.push(fvg.high);
    }
    
    if entry_zones.is_empty() {
        return match direction {
            "BUY" | "BULLISH" => current_price - atr * 0.3,
            _ => current_price + atr * 0.3,
        };
    }
    
    // Prendre la zone la plus proche du prix actuel dans la direction du trade
    match direction {
        "BUY" | "BULLISH" => {
            entry_zones.sort_by(|a, b| b.partial_cmp(a).unwrap());
            for zone in &entry_zones {
                if *zone < current_price {
                    return *zone;
                }
            }
            entry_zones.last().copied().unwrap_or(current_price)
        },
        _ => {
            entry_zones.sort_by(|a, b| a.partial_cmp(b).unwrap());
            for zone in &entry_zones {
                if *zone > current_price {
                    return *zone;
                }
            }
            entry_zones.first().copied().unwrap_or(current_price)
        }
    }
}

fn calculate_levels(
    entry: f64,
    direction: &str,
    atr: &f64,
    current_price: f64,
    candles: &[Candle],
) -> (f64, f64, String) {
    let min_rr = 1.5;
    
    match direction {
        "BUY" | "BULLISH" => {
            let sl_distance = atr * 1.5;
            let stop_loss = entry - sl_distance;
            
            // TP basé sur le ratio R:R minimum
            let tp_distance = sl_distance * min_rr;
            let take_profit = entry + tp_distance;
            
            // Déterminer le type de signal
            let signal_type = determine_signal_type(atr, &current_price, candles);
            
            (stop_loss, take_profit, signal_type)
        },
        _ => {
            let sl_distance = atr * 1.5;
            let stop_loss = entry + sl_distance;
            
            let tp_distance = sl_distance * min_rr;
            let take_profit = entry - tp_distance;
            
            let signal_type = determine_signal_type(atr, &current_price, candles);
            
            (stop_loss, take_profit, signal_type)
        }
    }
}

fn determine_signal_type(atr: &f64, current_price: &f64, candles: &[Candle]) -> String {
    let atr_percent = atr / current_price;
    
    if atr_percent < 0.001 {
        "SCALP".into()
    } else if atr_percent < 0.005 {
        "DAY".into()
    } else {
        "SWING".into()
    }
}

fn calculate_atr(candles: &[Candle], period: usize) -> f64 {
    if candles.len() < 2 { return 0.0; }
    
    let mut tr_values = Vec::new();
    for i in 1..candles.len() {
        let prev = &candles[i - 1];
        let curr = &candles[i];
        
        let tr1 = curr.high - curr.low;
        let tr2 = (curr.high - prev.close).abs();
        let tr3 = (curr.low - prev.close).abs();
        
        tr_values.push(tr1.max(tr2).max(tr3));
    }
    
    let lookback = period.min(tr_values.len());
    if lookback == 0 { return 0.0; }
    
    tr_values.iter().rev().take(lookback).sum::<f64>() / lookback as f64
}