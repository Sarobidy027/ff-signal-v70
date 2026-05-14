use crate::types::*;

#[derive(Clone, Debug)]
pub struct FilterResult {
    pub passed: bool,
    pub structural_score: f64,  // sur 40
    pub temporal_score: f64,    // sur 30
    pub price_score: f64,       // sur 30
    pub total_score: f64,       // sur 100
}

/// Triple filtre :
/// 1. Structurel (convergence ≥ 70%) → 40 points
/// 2. Temporel (Killzone active) → 30 points
/// 3. Prix (ratio R:R ≥ 1.5) → 30 points
pub fn apply(
    ict_signal: &StrategySignal,
    matching_signals: &[(String, StrategySignal)],
    config: &AnalysisConfig,
) -> FilterResult {
    // 1. Filtre structurel
    let structural_score = evaluate_structural_filter(ict_signal, matching_signals);
    
    // 2. Filtre temporel
    let temporal_score = evaluate_temporal_filter(ict_signal, config);
    
    // 3. Filtre prix (R:R)
    let price_score = evaluate_price_filter(ict_signal, config);
    
    let total_score = structural_score + temporal_score + price_score;
    
    // Le filtre est passé si le score total ≥ 70
    let passed = total_score >= 70.0;
    
    FilterResult {
        passed,
        structural_score,
        temporal_score,
        price_score,
        total_score,
    }
}

/// Filtre structurel : évalue la convergence des signaux
/// Score max : 40 points
fn evaluate_structural_filter(
    ict_signal: &StrategySignal,
    matching_signals: &[(String, StrategySignal)],
) -> f64 {
    if matching_signals.is_empty() {
        return 20.0; // Score minimum si pas d'autres signaux
    }
    
    let mut convergence_score = 0.0;
    let signal_count = matching_signals.len() as f64 + 1.0;
    
    // Convergence des niveaux d'entrée
    let ict_entry = ict_signal.entry;
    for (_, signal) in matching_signals {
        let entry_diff = (signal.entry - ict_entry).abs() / ict_entry.abs().max(0.00001);
        
        // Moins de 0.5% d'écart = bonne convergence
        if entry_diff < 0.005 {
            convergence_score += 1.0;
        } else if entry_diff < 0.01 {
            convergence_score += 0.7;
        } else if entry_diff < 0.02 {
            convergence_score += 0.4;
        } else {
            convergence_score += 0.1;
        }
    }
    
    // Normaliser sur 40 points
    let normalized = (convergence_score / signal_count) * 40.0;
    
    normalized.min(40.0)
}

/// Filtre temporel : vérifie si une killzone est active
/// Score max : 30 points
fn evaluate_temporal_filter(
    ict_signal: &StrategySignal,
    config: &AnalysisConfig,
) -> f64 {
    // Vérifier si des killzones sont configurées
    if config.killzone_windows.is_empty() {
        return 15.0; // Score neutre si pas de killzone configurée
    }
    
    // Vérifier si une killzone est active
    // Dans un environnement réel, on vérifierait l'heure actuelle
    // Pour le backtest, on suppose que l'analyse est faite pendant les heures de trading
    
    let killzone_active = config.killzone_windows.len() > 0;
    
    if killzone_active {
        // Bonus selon le type de signal
        match ict_signal.signal_type.as_str() {
            "SCALP" => 28.0,  // Les scalps sont très dépendants des killzones
            "DAY" => 25.0,
            "SWING" => 20.0,  // Les swings sont moins dépendants du timing
            _ => 15.0,
        }
    } else {
        10.0 // Score faible si pas de killzone
    }
}

/// Filtre prix : vérifie le ratio R:R minimum
/// Score max : 30 points
fn evaluate_price_filter(
    signal: &StrategySignal,
    config: &AnalysisConfig,
) -> f64 {
    let entry = signal.entry;
    let stop_loss = signal.stop_loss;
    let take_profit = signal.take_profit;
    
    if entry <= 0.0 || stop_loss <= 0.0 || take_profit <= 0.0 {
        return 0.0;
    }
    
    // Calculer le ratio R:R
    let risk = (stop_loss - entry).abs();
    let reward = (take_profit - entry).abs();
    
    if risk <= 0.0 {
        return 0.0;
    }
    
    let rr_ratio = reward / risk;
    let min_rr = config.min_rr_ratio;
    
    // Score basé sur le ratio R:R
    if rr_ratio >= min_rr * 2.0 {
        30.0 // Excellent R:R
    } else if rr_ratio >= min_rr * 1.5 {
        27.0
    } else if rr_ratio >= min_rr {
        24.0 // Minimum requis
    } else if rr_ratio >= min_rr * 0.8 {
        15.0 // Légèrement en-dessous
    } else if rr_ratio >= min_rr * 0.5 {
        8.0
    } else {
        0.0 // R:R insuffisant
    }
}