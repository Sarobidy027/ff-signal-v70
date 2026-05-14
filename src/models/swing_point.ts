/**
 * Point de swing (plus haut ou plus bas local)
 */
export interface SwingPoint {
  index: number;
  price: number;
  isHigh: boolean;
  timestamp ? : string;
}

/**
 * Break of Structure
 */
export interface BreakOfStructure {
  index: number;
  direction: 'BULLISH' | 'BEARISH';
  price: number;
  timestamp ? : string;
}

/**
 * Change of Character
 */
export interface ChangeOfCharacter {
  index: number;
  from: string;
  to: string;
  price: number;
  timestamp ? : string;
}

/**
 * Market Structure Shift
 */
export interface MarketStructureShift {
  index: number;
  direction: string;
  price: number;
  timestamp ? : string;
}