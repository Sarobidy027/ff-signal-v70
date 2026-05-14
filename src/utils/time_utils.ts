/**
 * Utilitaires de gestion du temps
 */

/**
 * Heures des killzones ICT en UTC
 */
export const KILLZONES = {
  LONDON_START: 7,
  LONDON_END: 9,
  NEW_YORK_START: 12,
  NEW_YORK_END: 14,
};

/**
 * Retourne le timestamp actuel en secondes
 */
export function nowSeconds(): number {
  return Math.floor(Date.now() / 1000);
}

/**
 * Retourne le timestamp actuel en millisecondes
 */
export function nowMillis(): number {
  return Date.now();
}

/**
 * Formate une date ISO
 */
export function formatISO(date: Date = new Date()): string {
  return date.toISOString();
}

/**
 * Vérifie si l'heure actuelle est dans une killzone ICT
 */
export function isKillzoneActive(): boolean {
  const now = new Date();
  const hour = now.getUTCHours();
  
  const inLondon = hour >= KILLZONES.LONDON_START && hour < KILLZONES.LONDON_END;
  const inNewYork = hour >= KILLZONES.NEW_YORK_START && hour < KILLZONES.NEW_YORK_END;
  
  return inLondon || inNewYork;
}

/**
 * Retourne le nom de la killzone active
 */
export function getActiveKillzone(): string | null {
  const now = new Date();
  const hour = now.getUTCHours();
  
  if (hour >= KILLZONES.LONDON_START && hour < KILLZONES.LONDON_END) {
    return 'LONDON';
  }
  if (hour >= KILLZONES.NEW_YORK_START && hour < KILLZONES.NEW_YORK_END) {
    return 'NEW_YORK';
  }
  return null;
}

/**
 * Retourne la date du jour au format YYYY-MM-DD
 */
export function today(): string {
  return new Date().toISOString().split('T')[0];
}

/**
 * Convertit des secondes en durée lisible
 */
export function formatDuration(seconds: number): string {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = Math.floor(seconds % 60);
  
  const parts: string[] = [];
  if (hours > 0) parts.push(`${hours}h`);
  if (minutes > 0) parts.push(`${minutes}m`);
  if (secs > 0 || parts.length === 0) parts.push(`${secs}s`);
  
  return parts.join(' ');
}

/**
 * Ajoute des heures à une date
 */
export function addHours(date: Date, hours: number): Date {
  const result = new Date(date);
  result.setHours(result.getHours() + hours);
  return result;
}