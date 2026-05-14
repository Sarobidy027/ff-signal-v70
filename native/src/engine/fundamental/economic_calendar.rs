/// Interface pour le calendrier économique
/// Dans le module natif, c'est un placeholder
/// Les vraies données seront fournies par le backend TypeScript

#[derive(Clone, Debug)]
pub struct EconomicEvent {
    pub time: i64,
    pub currency: String,
    pub event_name: String,
    pub impact: String, // "HIGH", "MEDIUM", "LOW"
    pub actual: Option<f64>,
    pub forecast: Option<f64>,
    pub previous: Option<f64>,
}

pub fn get_upcoming_events() -> Vec<EconomicEvent> {
    // Placeholder : sera rempli par les données de l'API
    Vec::new()
}

pub fn has_high_impact_news(instrument: &str) -> bool {
    // Vérifier les devises concernées par l'instrument
    let currencies = extract_currencies(instrument);
    
    let events = get_upcoming_events();
    
    events.iter().any(|event| {
        event.impact == "HIGH" && currencies.contains(&event.currency)
    })
}

fn extract_currencies(instrument: &str) -> Vec<String> {
    // Extraire les devises d'une paire (ex: "EUR/USD" -> ["EUR", "USD"])
    instrument.split('/').map(|s| s.to_string()).collect()
}