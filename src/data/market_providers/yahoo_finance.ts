import axios from 'axios';
import { MarketDataProvider, Candle, normalizeSymbol } from './base_provider';
import { getConfig } from '../../core/config';
import { cacheGet, cacheSet } from '../../services/cache_service';
import { logger } from '../../utils/logger';

export class YahooFinanceProvider implements MarketDataProvider {
  name = 'yahoo';
  private baseUrl: string;

  constructor() {
    const config = getConfig();
    this.baseUrl = config.yahooFinanceBaseUrl;
  }

  async getCandles(
    symbol: string,
    interval: string = '5m',
    limit: number = 100
  ): Promise<Candle[]> {
    const cacheKey = `candles:${symbol}:${interval}:${limit}`;
    const cached = cacheGet<Candle[]>(cacheKey);
    if (cached) return cached;

    try {
      const normalizedSymbol = normalizeSymbol(symbol, 'yahoo');
      const url = `${this.baseUrl}/v8/finance/chart/${normalizedSymbol}`;

      const response = await axios.get(url, {
        params: {
          interval,
          range: this.getRange(interval, limit),
          includePrePost: false,
        },
        timeout: 10000,
      });

      const data = response.data?.chart?.result?.[0];
      if (!data) {
        logger.warn(`⚠️ Pas de données Yahoo Finance pour ${symbol}`);
        return [];
      }

      const timestamps = data.timestamp || [];
      const quotes = data.indicators?.quote?.[0] || {};
      const opens = quotes.open || [];
      const highs = quotes.high || [];
      const lows = quotes.low || [];
      const closes = quotes.close || [];
      const volumes = quotes.volume || [];

      const candles: Candle[] = [];
      for (let i = 0; i < timestamps.length; i++) {
        if (opens[i] !== null && highs[i] !== null && lows[i] !== null && closes[i] !== null) {
          candles.push({
            time: timestamps[i],
            open: opens[i],
            high: highs[i],
            low: lows[i],
            close: closes[i],
            volume: volumes[i] || 0,
          });
        }
      }

      cacheSet(cacheKey, candles, 60);
      return candles;
    } catch (err) {
      logger.error(`❌ Erreur Yahoo Finance getCandles (${symbol}):`);
      logger.error(err instanceof Error ? err.message : String(err));
      return [];
    }
  }

  async getQuote(symbol: string): Promise<{
    symbol: string;
    price: number;
    bid: number;
    ask: number;
    timestamp: number;
  }> {
    const cacheKey = `quote:${symbol}`;
    const cached = cacheGet<any>(cacheKey);
    if (cached) return cached;

    try {
      const normalizedSymbol = normalizeSymbol(symbol, 'yahoo');
      const url = `${this.baseUrl}/v8/finance/chart/${normalizedSymbol}`;

      const response = await axios.get(url, {
        params: {
          interval: '1m',
          range: '1d',
          includePrePost: false,
        },
        timeout: 5000,
      });

      const data = response.data?.chart?.result?.[0];
      const meta = data?.meta || {};
      const price = meta.regularMarketPrice || 0;
      const timestamp = meta.regularMarketTime || Math.floor(Date.now() / 1000);

      const quote = {
        symbol,
        price,
        bid: price * 0.9999,
        ask: price * 1.0001,
        timestamp,
      };

      cacheSet(cacheKey, quote, 5);
      return quote;
    } catch (err) {
      logger.error(`❌ Erreur Yahoo Finance getQuote (${symbol}):`);
      logger.error(err instanceof Error ? err.message : String(err));
      return {
        symbol,
        price: 0,
        bid: 0,
        ask: 0,
        timestamp: Math.floor(Date.now() / 1000),
      };
    }
  }

  async getQuotes(symbols: string[]): Promise<
    Map<
      string,
      { price: number; bid: number; ask: number; timestamp: number }
    >
  > {
    const quotes = new Map();
    const promises = symbols.map(async (symbol) => {
      const quote = await this.getQuote(symbol);
      quotes.set(symbol, {
        price: quote.price,
        bid: quote.bid,
        ask: quote.ask,
        timestamp: quote.timestamp,
      });
    });

    await Promise.allSettled(promises);
    return quotes;
  }

  async isAvailable(): Promise<boolean> {
    try {
      const response = await axios.get(`${this.baseUrl}/v8/finance/chart/EURUSD=X`, {
        params: { interval: '1m', range: '1d' },
        timeout: 5000,
      });
      return response.status === 200;
    } catch {
      return false;
    }
  }

  private getRange(interval: string, limit: number): string {
    const intervalMinutes: Record<string, number> = {
      '1m': 1,
      '5m': 5,
      '15m': 15,
      '30m': 30,
      '1h': 60,
      '4h': 240,
      '1d': 1440,
    };

    const minutes = (intervalMinutes[interval] || 5) * limit;

    if (minutes <= 60) return '1h';
    if (minutes <= 1440) return '1d';
    if (minutes <= 7200) return '5d';
    if (minutes <= 43200) return '1mo';
    if (minutes <= 129600) return '3mo';
    return '6mo';
  }
}