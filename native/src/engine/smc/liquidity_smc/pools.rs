use crate::types::Candle;

#[derive(Clone, Debug)]
pub struct LiquidityPool {
    pub pool_type: String, // "BUYSIDE", "SELLSIDE", "DOUBLE_TOP", "DOUBLE_BOTTOM"
    pub price: f64,
    pub index: usize,
    pub strength: f64,
    pub touches: usize,
}

/// Détection des pools de liquidité SMC
/// - Buyside : ensemble de stops au-dessus des hauts
/// - Sellside : ensemble de stops en-dessous des bas
pub fn find_pools(candles: &[Candle]) -> Vec<LiquidityPool> {
    let mut pools = Vec::new();
    if candles.len() < 10 { return pools; }
    
    let tolerance = 0.0002;
    
    // Fenêtre glissante pour trouver des clusters de prix
    for window_start in (0..=candles.len() - 10).step_by(5) {
        let window = &candles[window_start..window_start + 10];
        
        // Buyside liquidity (au-dessus des hauts)
        let highs: Vec<f64> = window.iter().map(|c| c.high).collect();
        let clustered_highs = cluster_prices(&highs, tolerance);
        
        for (price, count) in &clustered_highs {
            if *count >= 2 {
                pools.push(LiquidityPool {
                    pool_type: "BUYSIDE".into(),
                    price: *price,
                    index: window_start,
                    strength: (*count as f64 / 5.0).min(1.0),
                    touches: *count,
                });
            }
        }
        
        // Sellside liquidity (en-dessous des bas)
        let lows: Vec<f64> = window.iter().map(|c| c.low).collect();
        let clustered_lows = cluster_prices(&lows, tolerance);
        
        for (price, count) in &clustered_lows {
            if *count >= 2 {
                pools.push(LiquidityPool {
                    pool_type: "SELLSIDE".into(),
                    price: *price,
                    index: window_start,
                    strength: (*count as f64 / 5.0).min(1.0),
                    touches: *count,
                });
            }
        }
    }
    
    pools
}

fn cluster_prices(prices: &[f64], tolerance: f64) -> Vec<(f64, usize)> {
    if prices.is_empty() { return Vec::new(); }
    
    let mut sorted: Vec<f64> = prices.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    
    let mut clusters: Vec<(f64, usize)> = Vec::new();
    let mut current_cluster: Vec<f64> = vec![sorted[0]];
    
    for i in 1..sorted.len() {
        let last_avg = current_cluster.iter().sum::<f64>() / current_cluster.len() as f64;
        let diff = (sorted[i] - last_avg).abs() / last_avg;
        
        if diff < tolerance {
            current_cluster.push(sorted[i]);
        } else {
            let avg = current_cluster.iter().sum::<f64>() / current_cluster.len() as f64;
            clusters.push((avg, current_cluster.len()));
            current_cluster = vec![sorted[i]];
        }
    }
    
    // Dernier cluster
    if !current_cluster.is_empty() {
        let avg = current_cluster.iter().sum::<f64>() / current_cluster.len() as f64;
        clusters.push((avg, current_cluster.len()));
    }
    
    clusters
}