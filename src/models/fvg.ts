/**
 * Fair Value Gap
 */
export interface FairValueGap {
  index: number;
  high: number;
  low: number;
  fvgType: 'FVG' | 'IFVG' | 'VOLUME_IMBALANCE' | 'GAP';
  direction: 'BULLISH' | 'BEARISH';
  filled: boolean;
  timestamp ? : string;
  instrument ? : string;
}