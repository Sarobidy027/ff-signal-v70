use napi_derive::napi;

#[napi(object)]
#[derive(Clone, Debug)]
pub struct Candle {
    pub time: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

#[napi(object)]
#[derive(Clone, Debug)]
pub struct AnalysisConfig {
    pub instrument: String,
    pub timeframe_weights: Vec<f64>,
    pub killzone_windows: Vec<KillzoneWindow>,
    pub min_rr_ratio: f64,
    pub ict_confidence_threshold: f64,
    pub smc_confidence_threshold: f64,
    pub vsa_confidence_threshold: f64,
    pub fundamental_confidence_threshold: f64,
}

#[napi(object)]
#[derive(Clone, Debug)]
pub struct KillzoneWindow {
    pub start_hour: u32,
    pub start_min: u32,
    pub end_hour: u32,
    pub end_min: u32,
}

#[napi(object)]
#[derive(Clone, PartialEq)]
pub struct Signal {
    pub instrument: String,
    pub direction: String,
    pub entry: f64,
    pub stop_loss: f64,
    pub take_profit: f64,
    pub confidence: f64,
    pub signal_type: String,
    pub timestamp: i64,
    pub strategy: String,
}

#[napi(object)]
#[derive(Clone, Debug)]
pub struct StrategySignal {
    pub direction: String,
    pub entry: f64,
    pub stop_loss: f64,
    pub take_profit: f64,
    pub confidence: f64,
    pub signal_type: String,
    pub metadata: String,
}