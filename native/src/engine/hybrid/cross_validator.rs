use crate::types::*;

#[derive(Clone, Debug)]
pub struct CrossValidationResult {
    pub is_valid: bool,
    pub matching_signals: Vec<(String, StrategySignal)>,
    pub match_count: usize,
}

/// Validation croisée stricte :
/// 1. ICT obligatoire (déjà vérifié en amont)
/// 2. Au moins 2 autres stratégies doivent confirmer (confiance ≥ seuil)
/// 3. Tous les signaux doivent avoir la même direction
pub fn validate(
    ict_signal: &StrategySignal,
    smc_signals: &[StrategySignal],
    vsa_signals: &[StrategySignal],
    fundamental_signals: &[StrategySignal],
    config: &AnalysisConfig,
) -> CrossValidationResult {
    let mut matching_signals: Vec<(String, StrategySignal)> = Vec::new();

    for smc_signal in smc_signals {
        if smc_signal.confidence >= config.smc_confidence_threshold
            && smc_signal.direction == ict_signal.direction
        {
            matching_signals.push(("SMC".into(), smc_signal.clone()));
            break;
        }
    }

    for vsa_signal in vsa_signals {
        if vsa_signal.confidence >= config.vsa_confidence_threshold
            && vsa_signal.direction == ict_signal.direction
        {
            matching_signals.push(("VSA".into(), vsa_signal.clone()));
            break;
        }
    }

    for fund_signal in fundamental_signals {
        if fund_signal.confidence >= config.fundamental_confidence_threshold
            && fund_signal.direction == ict_signal.direction
        {
            matching_signals.push(("FUNDAMENTAL".into(), fund_signal.clone()));
            break;
        }
    }

    let match_count = matching_signals.len();
    let is_valid = match_count >= 2;

    CrossValidationResult {
        is_valid,
        matching_signals,
        match_count,
    }
}

/// Vérifie que tous les signaux ont la même direction (BUY ou SELL)
pub fn check_direction_alignment(
    ict_signal: &StrategySignal,
    matching_signals: &[(String, StrategySignal)],
) -> bool {
    let ict_dir = &ict_signal.direction;

    for (_, signal) in matching_signals {
        if signal.direction != *ict_dir {
            return false;
        }
    }

    true
}