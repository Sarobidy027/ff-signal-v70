/**
 * Order Block ICT
 */
export interface OrderBlock {
  index: number;
  high: number;
  low: number;
  obType: 'BASE' | 'BREAKER' | 'MITIGATION' | 'REJECTION' | 'VACUUM';
  direction ? : 'BULLISH' | 'BEARISH';
  timestamp ? : string;
  instrument ? : string;
}