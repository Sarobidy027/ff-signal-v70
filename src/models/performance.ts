/**
 * Modèle de performance quotidienne
 */

export interface DailyPerformance {
  id ? : number;
  date: string;
  totalSignals: number;
  wins: number;
  losses: number;
  breakevens: number;
  winRate: number;
  netPips: number;
  grossPips: number;
  profitFactor: number;
  maxDrawdownPips: number;
  scalpSignals: number;
  daySignals: number;
  swingSignals: number;
  createdAt ? : string;
}

/**
 * Performance par instrument
 */
export interface InstrumentPerformance {
  id ? : number;
  date: string;
  instrument: string;
  totalSignals: number;
  wins: number;
  losses: number;
  winRate: number;
  netPips: number;
}

/**
 * Métriques globales pour le dashboard
 */
export interface GlobalPerformance {
  totalSignals: number;
  totalWins: number;
  totalLosses: number;
  totalBreakevens: number;
  overallWinRate: number;
  totalNetPips: number;
  totalGrossPips: number;
  profitFactor: number;
  maxDrawdownPips: number;
  avgConfidence: number;
  bestInstrument: string;
  worstInstrument: string;
  todaySignals: number;
  todayWinRate: number;
  todayNetPips: number;
}

/**
 * Heatmap par instrument
 */
export interface InstrumentHeatmap {
  instrument: string;
  totalSignals: number;
  winRate: number;
  netPips: number;
  avgConfidence: number;
  profitFactor: number;
}

/**
 * Requête pour les performances
 */
export interface PerformanceQuery {
  startDate ? : string;
  endDate ? : string;
  instrument ? : string;
}