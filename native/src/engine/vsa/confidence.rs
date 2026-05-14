use super::models::*;

pub fn calculate(
    spread: &SpreadAnalysis,
    volume: &VolumeAnalysisVsa,
    bar: &BarAnalysis,
    effort: &EffortResultAnalysis,
) -> f64 {
    let mut score = 0.0f64;

    let spread_score = evaluate_spread_score(spread, bar);
    score += spread_score * 0.15f64;

    let volume_score = evaluate_volume_score(volume, bar);
    score += volume_score * 0.25f64;

    let bar_score = bar.strength;
    score += bar_score * 0.25f64;

    let effort_score = effort.strength;
    score += effort_score * 0.15f64;

    if score > 1.0f64 { 1.0f64 } else { score }
}

fn evaluate_spread_score(spread: &SpreadAnalysis, bar: &BarAnalysis) -> f64 {
    match bar.bar_type.as_str() {
        "UPTHRUST" | "REVERSE_UPTHRUST" => {
            if spread.spread_type.contains("WIDE") { 0.8f64 } else { 0.5f64 }
        },
        "NO_DEMAND" | "NO_SUPPLY" => {
            if spread.spread_type.contains("NARROW") { 0.9f64 } else { 0.4f64 }
        },
        _ => 0.4f64,
    }
}

fn evaluate_volume_score(volume: &VolumeAnalysisVsa, bar: &BarAnalysis) -> f64 {
    match bar.bar_type.as_str() {
        "UPTHRUST" => {
            if volume.volume_type == "ULTRA_HIGH" { 0.9f64 }
            else if volume.volume_type == "HIGH" { 0.7f64 }
            else { 0.4f64 }
        },
        "NO_DEMAND" | "NO_SUPPLY" => {
            if volume.volume_type == "LOW" || volume.volume_type == "BELOW_AVERAGE" { 0.8f64 }
            else { 0.5f64 }
        },
        "REVERSE_UPTHRUST" => {
            if volume.volume_type == "ULTRA_HIGH" { 0.85f64 }
            else if volume.volume_type == "HIGH" { 0.7f64 }
            else { 0.4f64 }
        },
        _ => 0.4f64,
    }
}