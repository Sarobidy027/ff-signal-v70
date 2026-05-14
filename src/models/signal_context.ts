import { SwingPoint, BreakOfStructure, ChangeOfCharacter, MarketStructureShift } from './swing_point';
import { OrderBlock } from './order_block';
import { FairValueGap } from './fvg';

/**
 * Contexte complet d'un signal
 * Agrège toutes les informations des stratégies
 */
export interface SignalContext {
  signalId: string;
  instrument: string;
  direction: 'BUY' | 'SELL';
  entry: number;
  stopLoss: number;
  takeProfit: number;
  confidence: number;
  signalType: 'SCALP' | 'DAY' | 'SWING';
  
  // ICT
  swings: SwingPoint[];
  bos: BreakOfStructure[];
  choch: ChangeOfCharacter[];
  mss: MarketStructureShift[];
  orderBlocks: OrderBlock[];
  fvgs: FairValueGap[];
  killzoneActive: boolean;
  premiumDiscountLevel: number;
  
  // SMC
  wyckoffPhase: string;
  volumeAnalysis: string;
  patterns: string[];
  
  // VSA
  spreadType: string;
  volumeType: string;
  barType: string;
  effortResult: string;
  
  // Fondamental
  sentiment: number;
  newsBlocked: boolean;
  
  createdAt: string;
}