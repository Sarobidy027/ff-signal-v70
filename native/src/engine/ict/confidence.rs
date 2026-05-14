use crate::types::Candle;
use super::market_structure::StructureInfo;
use super::order_blocks::OrderBlock;
use super::imbalances::Imbalance;
use super::liquidity::LiquidityInfo;
use super::confluence::ConfluenceInfo;

/// Calcule le score de confiance ICT
/// Pondérations : HTF 20%, OB 25%, FVG 15%, Liquidité 15%, Killzone 10%, Fondamental 15%
pub fn calculate(
    confluence: &ConfluenceInfo,
    structure: &StructureInfo,
    obs: &[OrderBlock],
    fvgs: &[Imbalance],
    liquidity: &LiquidityInfo,
    killzone_active: bool,
    premium_discount: &f64,
) -> f64 {
    let mut score = 0.0;

    // 1. HTF / Structure (20%)
    let structure_score = evaluate_structure_score(structure);
    score += structure_score * 0.20;

    // 2. Order Blocks (25%)
    let ob_score = evaluate_ob_score(obs);
    score += ob_score * 0.25;

    // 3. Fair Value Gaps (15%)
    let fvg_score = evaluate_fvg_score(fvgs);
    score += fvg_score * 0.15;

    // 4. Liquidité (15%)
    let liquidity_score = evaluate_liquidity_score(liquidity);
    score += liquidity_score * 0.15;

    // 5. Killzone (10%)
    let killzone_score = if killzone_active { 1.0 } else { 0.3 };
    score += killzone_score * 0.10;

    // 6. Confluence / Fondamental (15%)
    let fundamental_score = evaluate_fundamental_score(confluence, premium_discount);
    score += fundamental_score * 0.15;

    if score > 1.0 { 1.0 } else { score }
}

fn evaluate_structure_score(structure: &StructureInfo) -> f64 {
    let mut score = 0.0;

    if !structure.swings.is_empty() {
        score += 0.4;
    }

    if !structure.bos.is_empty() {
        score += 0.3;
    }

    if !structure.mss.is_empty() {
        score += 0.3;
    }

    if score > 1.0 { 1.0 } else { score }
}

fn evaluate_ob_score(obs: &[OrderBlock]) -> f64 {
    if obs.is_empty() { return 0.0; }

    let mut score = 0.0f64;
    for ob in obs {
        match ob.ob_type.as_str() {
            "BREAKER" => score += 0.4,
            "MITIGATION" => score += 0.35,
            "REJECTION" => score += 0.3,
            "BASE" => score += 0.25,
            "VACUUM" => score += 0.2,
            _ => score += 0.1,
        }
    }

    let result = score / (3.0f64 * 0.4f64);
    if result > 1.0 { 1.0 } else { result }
}

fn evaluate_fvg_score(fvgs: &[Imbalance]) -> f64 {
    if fvgs.is_empty() { return 0.0; }

    let mut score = 0.0f64;
    for fvg in fvgs {
        match fvg.imbalance_type.as_str() {
            "FVG" => score += 0.3,
            "IFVG" => score += 0.35,
            "VOLUME_IMBALANCE" => score += 0.25,
            "GAP" => score += 0.2,
            _ => score += 0.1,
        }
    }

    let result = score / (3.0f64 * 0.35f64);
    if result > 1.0 { 1.0 } else { result }
}

fn evaluate_liquidity_score(liquidity: &LiquidityInfo) -> f64 {
    let mut score = 0.0f64;

    if !liquidity.pools.is_empty() {
        let max_count = liquidity.pools.iter().map(|p| p.count).max().unwrap_or(0);
        let pool_score = (max_count as f64 / 5.0f64).min(1.0) * 0.5;
        score += pool_score;
    }

    if !liquidity.stop_hunts.is_empty() {
        score += 0.3;
    }

    if !liquidity.inducements.is_empty() {
        score += 0.2;
    }

    if score > 1.0 { 1.0 } else { score }
}

fn evaluate_fundamental_score(confluence: &ConfluenceInfo, premium_discount: &f64) -> f64 {
    let mut score = confluence.strength * 0.5;

    let pd = *premium_discount;
    if pd < 0.21 || pd > 0.79 {
        score += 0.3;
    } else if pd < 0.38 || pd > 0.62 {
        score += 0.15;
    }

    if confluence.multi_tf_aligned {
        score += 0.2;
    }

    if score > 1.0 { 1.0 } else { score }
}