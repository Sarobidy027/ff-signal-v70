/**
 * Modèles SMC (Smart Money Concept)
 */

export interface WyckoffPhase {
  phaseType: 'ACCUMULATION' | 'DISTRIBUTION' | 'MARKUP' | 'MARKDOWN';
  startIndex: number;
  endIndex: number;
  confidence: number;
}

export interface VolumeAnalysis {
  relativeVolume: number;
  hasClimax: boolean;
  climaxType: 'BUYING' | 'SELLING' | '';
  hasDivergence: boolean;
}

export interface PatternInfo {
  patternType: 'SPRING' | 'UPTHRUST' | 'TERMINAL_SHAKEOUT' | 'ABSORPTION' | 'TERMINAL_SHAKEOUT_BULLISH' | 'TERMINAL_SHAKEOUT_BEARISH' | 'ABSORPTION_BULLISH' | 'ABSORPTION_BEARISH';
  index: number;
  price: number;
  strength: number;
}

export interface OrderFlowInfo {
  delta: number;
  poc: number;
  footprintImbalance: number;
  dominantSide: 'BULLISH' | 'BEARISH' | 'NEUTRAL';
  strength: number;
}

export interface MarketMakerModel {
  modelType: 'MMM_BUY' | 'MMM_SELL';
  index: number;
  price: number;
  confidence: number;
}

export interface SupplyDemandZone {
  zoneType: 'SUPPLY' | 'DEMAND';
  high: number;
  low: number;
  index: number;
  isFresh: boolean;
  strength: number;
  touches: number;
}