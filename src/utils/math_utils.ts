/**
 * Utilitaires mathématiques pour les calculs de trading
 */

/**
 * Calcule la moyenne simple d'un tableau de nombres
 */
export function average(values: number[]): number {
  if (values.length === 0) return 0;
  return values.reduce((sum, v) => sum + v, 0) / values.length;
}

/**
 * Calcule l'écart-type d'un tableau de nombres
 */
export function standardDeviation(values: number[]): number {
  if (values.length < 2) return 0;
  const avg = average(values);
  const variance = values.reduce((sum, v) => sum + Math.pow(v - avg, 2), 0) / (values.length - 1);
  return Math.sqrt(variance);
}

/**
 * Arrondit un nombre à un nombre spécifié de décimales
 */
export function roundTo(value: number, decimals: number): number {
  const factor = Math.pow(10, decimals);
  return Math.round(value * factor) / factor;
}

/**
 * Calcule le pourcentage de changement entre deux valeurs
 */
export function percentChange(oldValue: number, newValue: number): number {
  if (oldValue === 0) return 0;
  return ((newValue - oldValue) / Math.abs(oldValue)) * 100;
}

/**
 * Limite une valeur entre un minimum et un maximum
 */
export function clamp(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, value));
}

/**
 * Calcule la valeur maximale d'un tableau
 */
export function max(values: number[]): number {
  if (values.length === 0) return 0;
  return Math.max(...values);
}

/**
 * Calcule la valeur minimale d'un tableau
 */
export function min(values: number[]): number {
  if (values.length === 0) return 0;
  return Math.min(...values);
}

/**
 * Calcule la somme d'un tableau
 */
export function sum(values: number[]): number {
  return values.reduce((acc, v) => acc + v, 0);
}

/**
 * Calcule la médiane d'un tableau
 */
export function median(values: number[]): number {
  if (values.length === 0) return 0;
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  if (sorted.length % 2 === 0) {
    return (sorted[mid - 1] + sorted[mid]) / 2;
  }
  return sorted[mid];
}

/**
 * Calcule le ratio risque/récompense
 */
export function calculateRRRatio(entry: number, stopLoss: number, takeProfit: number): number {
  const risk = Math.abs(entry - stopLoss);
  const reward = Math.abs(takeProfit - entry);
  if (risk === 0) return 0;
  return reward / risk;
}

/**
 * Calcule les pips gagnés ou perdus
 */
export function calculatePips(
  entry: number,
  exit: number,
  direction: 'BUY' | 'SELL',
  pipSize: number = 0.0001
): number {
  if (direction === 'BUY') {
    return (exit - entry) / pipSize;
  } else {
    return (entry - exit) / pipSize;
  }
}