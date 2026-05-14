export type WebSocketEventType = |
  'signal_activated' |
  'signal_closed' |
  'performance_update' |
  'status_update' |
  'error';

export interface BaseEvent {
  type: WebSocketEventType;
  timestamp: string;
}

export interface SignalActivatedEvent extends BaseEvent {
  type: 'signal_activated';
  payload: {
    id: string;
    instrument: string;
    direction: 'BUY' | 'SELL';
    entry: number;
    stopLoss: number;
    takeProfit: number;
    confidence: number;
    signalType: 'SCALP' | 'DAY' | 'SWING';
    strategy: string;
    activatedAt: string;
  };
}

export interface SignalClosedEvent extends BaseEvent {
  type: 'signal_closed';
  payload: {
    signalId: string;
    result: string;
    pips: number;
    closedAt: string;
  };
}

export interface PerformanceUpdateEvent extends BaseEvent {
  type: 'performance_update';
  payload: {
    totalSignals: number;
    winRate: number;
    netPips: number;
    profitFactor: number;
    todaySignals: number;
    todayWinRate: number;
  };
}

export interface StatusUpdateEvent extends BaseEvent {
  type: 'status_update';
  payload: {
    status: 'RUNNING' | 'MAINTENANCE' | 'ERROR';
    message: string;
    nextAnalysisIn: number;
    activeSignals: number;
    connectedClients: number;
  };
}

export type WebSocketEvent = |
  SignalActivatedEvent |
  SignalClosedEvent |
  PerformanceUpdateEvent |
  StatusUpdateEvent;