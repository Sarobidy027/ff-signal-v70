export interface Signal {
  id: string;
  instrument: string;
  direction: 'BUY' | 'SELL';
  entry: number;
  stopLoss: number;
  takeProfit: number;
  confidence: number;
  signalType: 'SCALP' | 'DAY' | 'SWING';
  strategy: string;
  status: 'ACTIVE' | 'CLOSED' | 'CANCELLED';
  result ? : 'WIN' | 'LOSS' | 'BREAKEVEN';
  pips: number;
  activatedAt: string;
  closedAt ? : string;
  createdAt: string;
  updatedAt: string;
}

export interface SignalInput {
  instrument: string;
  direction: 'BUY' | 'SELL';
  entry: number;
  stopLoss: number;
  takeProfit: number;
  confidence: number;
  signalType: 'SCALP' | 'DAY' | 'SWING';
  strategy: string;
}

export interface NativeSignal {
  instrument: string;
  direction: string;
  entry: number;
  stopLoss: number;
  takeProfit: number;
  confidence: number;
  signalType: string;
  timestamp: number;
  strategy: string;
}

export interface SignalFilters {
  status ? : 'ACTIVE' | 'CLOSED' | 'CANCELLED';
  signalType ? : 'SCALP' | 'DAY' | 'SWING';
  instrument ? : string;
  limit: number;
  offset: number;
  sort: 'activatedAt' | 'confidence' | 'pips';
  order: 'asc' | 'desc';
}

export interface SignalSummary {
  active: number;
  closed: number;
  wins: number;
  losses: number;
  breakevens: number;
  winRate: number;
  todaySignals: number;
  todayWins: number;
}