/// Structures de données pour VSA (Volume Spread Analysis)

#[derive(Clone, Debug)]
pub struct SpreadAnalysis {
    pub spread_type: String,    // "NARROW", "NORMAL", "WIDE", "ULTRA_WIDE"
    pub spread_value: f64,
    pub relative_spread: f64,   // comparé à la moyenne
}

#[derive(Clone, Debug)]
pub struct VolumeAnalysisVsa {
    pub relative_volume: f64,
    pub volume_type: String,    // "LOW", "AVERAGE", "HIGH", "ULTRA_HIGH"
    pub has_stopping_volume: bool,
    pub stopping_direction: String,
}

#[derive(Clone, Debug)]
pub struct BarAnalysis {
    pub bar_type: String,       // "UPTHRUST", "REVERSE_UPTHRUST", "NO_DEMAND", "NO_SUPPLY", "NORMAL"
    pub index: usize,
    pub price: f64,
    pub strength: f64,
}

#[derive(Clone, Debug)]
pub struct EffortResultAnalysis {
    pub alignment: String,      // "EFFORT_RESULT", "NO_EFFORT_RESULT", "REVERSE_EFFORT"
    pub strength: f64,
    pub description: String,
}

#[derive(Clone, Debug)]
pub struct ConfirmationAnalysis {
    pub trend_confirmed: bool,
    pub reversal_detected: bool,
    pub reversal_direction: String,
    pub strength: f64,
}

#[derive(Clone, Debug)]
pub struct ReversalSignal {
    pub index: usize,
    pub reversal_direction: String, // "BULLISH_REVERSAL", "BEARISH_REVERSAL"
    pub price: f64,
    pub strength: f64,
}