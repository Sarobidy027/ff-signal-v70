/**
 * Modèles VSA (Volume Spread Analysis)
 */

export interface SpreadAnalysis {
  spreadType: 'NARROW' | 'NORMAL_NARROW' | 'NORMAL' | 'WIDE' | 'ULTRA_WIDE';
  spreadValue: number;
  relativeSpread: number;
}

export interface VolumeAnalysisVsa {
  relativeVolume: number;
  volumeType: 'LOW' | 'BELOW_AVERAGE' | 'AVERAGE' | 'HIGH' | 'ULTRA_HIGH';
  hasStoppingVolume: boolean;
  stoppingDirection: string;
}

export interface BarAnalysis {
  barType: 'UPTHRUST' | 'REVERSE_UPTHRUST' | 'NO_DEMAND' | 'NO_SUPPLY' | 'NORMAL';
  index: number;
  price: number;
  strength: number;
}

export interface EffortResultAnalysis {
  alignment: 'EFFORT_RESULT' | 'NO_EFFORT_RESULT' | 'REVERSE_EFFORT' | 'NEUTRAL';
  strength: number;
  description: string;
}

export interface ConfirmationAnalysis {
  trendConfirmed: boolean;
  reversalDetected: boolean;
  reversalDirection: string;
  strength: number;
}