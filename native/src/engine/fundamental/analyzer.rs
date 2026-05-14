use crate::types::*;
use super::*;

pub fn analyze(candles: &[Candle], config: &AnalysisConfig) -> Vec<StrategySignal> {
    let mut signals = Vec::new();
    
    // 1. Vérifier l'impact des news
    let news_blocked = news_impact::is_blocked_by_news(config);
    
    // 2. Calculer le sentiment
    let sentiment_value = sentiment::calculate_sentiment(candles);
    
    // Si bloqué par les news, confiance = 0
    if news_blocked {
        return signals; // Aucun signal si news majeure
    }
    
    // Générer un signal basé sur le sentiment
    let direction = if sentiment_value > 0.1 {
        "BUY"
    } else if sentiment_value < -0.1 {
        "SELL"
    } else {
        return signals; // Sentiment neutre = pas de signal
    };
    
    let current_price = match candles.last() {
        Some(c) => c.close,
        None => return signals,
    };
    
    let atr = calculate_atr(candles, 14);
    
    let (entry, stop_loss, take_profit) = match direction {
        "BUY" => {
            let entry = current_price;
            let sl = entry - atr * 2.0;
            let tp = entry + atr * 3.0; // R:R 1:1.5 minimum
            (entry, sl, tp)
        },
        "SELL" => {
            let entry = current_price;
            let sl = entry + atr * 2.0;
            let tp = entry - atr * 3.0;
            (entry, sl, tp)
        },
        _ => unreachable!(),
    };
    
    let signal_type = if atr / current_price < 0.001 {
        "SCALP"
    } else if atr / current_price < 0.005 {
        "DAY"
    } else {
        "SWING"
    };
    
    signals.push(StrategySignal {
        direction: direction.into(),
        entry,
        stop_loss,
        take_profit,
        confidence: 1.0, // 100% si pas de news (logique métier)
        signal_type: signal_type.into(),
        metadata: format!("{{\"sentiment\":{}}}", sentiment_value),
    });
    
    signals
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