/// Structures de données partagées pour SMC
#[derive(Clone, Debug)]
pub struct WyckoffPhase {
    pub phase_type: String, // "ACCUMULATION", "DISTRIBUTION", "MARKUP", "MARKDOWN"
    pub start_index: usize,
    pub end_index: usize,
    pub confidence: f64,
}

#[derive(Clone, Debug)]
pub struct VolumeAnalysis {
    pub relative_volume: f64,
    pub has_climax: bool,
    pub climax_type: String, // "BUYING", "SELLING"
    pub has_divergence: bool,
}

#[derive(Clone, Debug)]
pub struct PatternInfo {
    pub pattern_type: String, // "SPRING", "UPTHRUST", "SHAKEOUT", "ABSORPTION"
    pub index: usize,
    pub price: f64,
    pub strength: f64,
}

#[derive(Clone, Debug)]
pub struct OrderFlowInfo {
    pub delta: f64,
    pub poc: f64,         // Point of Control
    pub footprint: String, // résumé du footprint
}

#[derive(Clone, Debug)]
pub struct MarketMakerModel {
    pub model_type: String, // "MMM_BUY", "MMM_SELL"
    pub index: usize,
    pub price: f64,
    pub confidence: f64,
}

#[derive(Clone, Debug)]
pub struct SupplyDemandZone {
    pub zone_type: String, // "SUPPLY", "DEMAND"
    pub high: f64,
    pub low: f64,
    pub is_fresh: bool,
    pub strength: f64,
    pub touches: usize,
    pub index: usize,
}