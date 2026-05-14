use crate::types::AnalysisConfig;

/// Vérifie si des news majeures bloquent la génération de signaux
/// Logique métier : si une news majeure est détectée dans les 2 heures,
/// la confiance fondamentale = 0%
pub fn is_blocked_by_news(config: &AnalysisConfig) -> bool {
    // Dans l'implémentation réelle, on interrogerait une API (ForexFactory)
    // Pour le module natif, on délègue cette vérification au TypeScript
    // qui passera l'information via la config
    
    // Par défaut, pas de blocage
    false
}

/// Vérifie si l'impact des news est faible, moyen ou élevé
pub enum NewsImpact {
    None,
    Low,
    Medium,
    High,
}

pub fn get_news_impact(_config: &AnalysisConfig) -> NewsImpact {
    // Placeholder : sera enrichi par les données du backend TS
    NewsImpact::None
}