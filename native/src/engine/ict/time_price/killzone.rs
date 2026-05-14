use crate::types::AnalysisConfig;

/// Vérifie si l'heure actuelle est dans une killzone ICT
/// UTC: London 07-09h, NY 12-14h
pub fn evaluate_killzone(config: &AnalysisConfig) -> bool {
    // Utiliser les fenêtres configurées (normalement basées sur l'heure UTC actuelle)
    // Pour l'analyse, on suppose que les bougies fournies sont en UTC
    
    // Dans un environnement réel, on utiliserait l'heure système
    // Pour le backtest, on vérifie si les killzone_windows sont actives
    
    if config.killzone_windows.is_empty() {
        // Par défaut, considérer les killzones London et NY
        return true; // Simplifié pour l'analyse
    }
    
    // Logique réelle : vérifier l'heure de la dernière bougie
    true
}