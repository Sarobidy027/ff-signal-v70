use super::models::*;

pub fn calculate(
    wyckoff_phases: &[WyckoffPhase],
    volume_analysis: &VolumeAnalysis,
    pattern: &PatternInfo,
    _mm_models: &[MarketMakerModel],
    sd_zones: &[SupplyDemandZone],
) -> f64 {
    let mut score = 0.0f64;

    let wyckoff_score = evaluate_wyckoff_score(wyckoff_phases);
    score += wyckoff_score * 0.30f64;

    let pattern_score = evaluate_pattern_score(pattern, volume_analysis);
    score += pattern_score * 0.40f64;

    let sd_score = evaluate_sd_score(sd_zones, pattern);
    score += sd_score * 0.30f64;

    if score > 1.0f64 { 1.0f64 } else { score }
}

fn evaluate_wyckoff_score(phases: &[WyckoffPhase]) -> f64 {
    if phases.is_empty() { return 0.3f64; }
    let last_phase = phases.last().unwrap();
    match last_phase.phase_type.as_str() {
        "ACCUMULATION" => 0.7f64,
        "MARKUP" => 0.8f64,
        "DISTRIBUTION" => 0.5f64,
        "MARKDOWN" => 0.3f64,
        _ => 0.4f64,
    }
}

fn evaluate_pattern_score(pattern: &PatternInfo, volume: &VolumeAnalysis) -> f64 {
    let mut score = pattern.strength;
    if volume.has_climax {
        match volume.climax_type.as_str() {
            "BUYING" => {
                if pattern.pattern_type.contains("BULLISH") || pattern.pattern_type == "SPRING" {
                    score += 0.1f64;
                }
            },
            "SELLING" => {
                if pattern.pattern_type.contains("BEARISH") || pattern.pattern_type == "UPTHRUST" {
                    score += 0.1f64;
                }
            },
            _ => {}
        }
    }
    if volume.has_divergence {
        score += 0.1f64;
    }
    match pattern.pattern_type.as_str() {
        "SPRING" => score += 0.05f64,
        "UPTHRUST" => score += 0.05f64,
        "TERMINAL_SHAKEOUT_BULLISH" | "TERMINAL_SHAKEOUT_BEARISH" => score += 0.1f64,
        _ => {}
    }
    if score > 1.0f64 { 1.0f64 } else { score }
}

fn evaluate_sd_score(sd_zones: &[SupplyDemandZone], pattern: &PatternInfo) -> f64 {
    if sd_zones.is_empty() { return 0.4f64; }
    let relevant_zones: Vec<&SupplyDemandZone> = sd_zones.iter()
        .filter(|z| {
            match pattern.pattern_type.as_str() {
                "SPRING" | "TERMINAL_SHAKEOUT_BULLISH" => z.zone_type == "DEMAND",
                "UPTHRUST" | "TERMINAL_SHAKEOUT_BEARISH" => z.zone_type == "SUPPLY",
                _ => true,
            }
        })
        .collect();
    if relevant_zones.is_empty() { return 0.4f64; }
    let total_strength: f64 = relevant_zones.iter().map(|z| z.strength).sum();
    let avg_strength = total_strength / relevant_zones.len() as f64;
    let has_fresh = relevant_zones.iter().any(|z| z.is_fresh);
    let fresh_bonus = if has_fresh { 0.15f64 } else { 0.0f64 };
    let result = avg_strength + fresh_bonus;
    if result > 1.0f64 { 1.0f64 } else { result }
}