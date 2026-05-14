export interface MarketDataProvider {
  name: string;
  
  getCandles(
    symbol: string,
    interval: string,
    limit: number
  ): Promise < Candle[] > ;
  
  getQuote(symbol: string): Promise < {
    symbol: string;
    price: number;
    bid: number;
    ask: number;
    timestamp: number;
  } > ;
  
  getQuotes(symbols: string[]): Promise <
    Map <
    string,
  {
    price: number;
    bid: number;
    ask: number;
    timestamp: number;
  } >
  >
  ;
  
  isAvailable(): Promise < boolean > ;
}

export interface Candle {
  time: number;
  open: number;
  high: number;
  low: number;
  close: number;
  volume: number;
}

export function normalizeSymbol(symbol: string, provider: string): string {
  switch (provider) {
    case 'yahoo':
      if (['EUR/USD', 'GBP/USD', 'AUD/USD', 'NZD/USD', 'EUR/GBP', 'EUR/JPY', 'EUR/CHF', 'GBP/JPY', 'AUD/NZD'].includes(symbol)) {
        return symbol.replace('/', '') + '=X';
      }
      if (['BTC/USD', 'ETH/USD', 'XRP/USD', 'LTC/USD'].includes(symbol)) {
        return symbol.replace('/', '-');
      }
      return symbol;
    case 'alpha_vantage':
      return symbol.replace('/', '');
    default:
      return symbol;
  }
}