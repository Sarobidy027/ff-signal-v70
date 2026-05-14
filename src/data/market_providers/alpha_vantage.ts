import axios from 'axios';
import { MarketDataProvider, Candle, normalizeSymbol } from './base_provider';
import { getConfig } from '../../core/config';
import { cacheGet, cacheSet } from '../../services/cache_service';
import { logger } from '../../utils/logger';

export class AlphaVantageProvider implements MarketDataProvider {
  name = 'alpha_vantage';
  private baseUrl = 'https://www.alphavantage.co/query';
  private apiKey: string;

  constructor() {
    const config = getConfig();
    this.apiKey = config.alphaVantageApiKey || '';
  }

  async getCandles(
    symbol: string,
    interval: string = '5min',
    limit: number = 100
  ): Promise<Candle[]> {
    const cacheKey = `av_candles:${symbol}:${interval}:${limit}`;
    const cached = cacheGet<Candle[]>(cacheKey);
    if (cached) return cached;

    if (!this.apiKey) {
      logger.warn('Alpha Vantage API key non configurée');
      return [];
    }

    try {
      const normalizedSymbol = normalizeSymbol(symbol, 'alpha_vantage');
      const avInterval = this.mapInterval(interval);

      const response = await axios.get(this.baseUrl, {
        params: {
          function: 'FX_INTRADAY',
          from_symbol: normalizedSymbol.substring(0, 3),
          to_symbol: normalizedSymbol.substring(3, 6),
          interval: avInterval,
          outputsize: 'full',
          apikey: this.apiKey,
        },
        timeout: 15000,
      });

      const timeSeriesKey = `Time Series FX (${avInterval})`;
      const timeSeries = response.data?.[timeSeriesKey];

      if (!timeSeries) {
        logger.warn(`Pas de données Alpha Vantage pour ${symbol}`);
        return [];
      }

      const entries = Object.entries(timeSeries)
        .slice(0, limit)
        .reverse();

      const candles: Candle[] = entries.map(([timestamp, values]: [string, any]) => ({
        time: Math.floor(new Date(timestamp).getTime() / 1000),
        open: parseFloat(values['1. open']),
        high: parseFloat(values['2. high']),
        low: parseFloat(values['3. low']),
        close: parseFloat(values['4. close']),
        volume: 0,
      }));

      cacheSet(cacheKey, candles, 60);
      return candles;
    } catch (err) {
      logger.error(`Erreur Alpha Vantage getCandles (${symbol}):`);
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
    const cacheKey = `av_quote:${symbol}`;
    const cached = cacheGet<any>(cacheKey);
    if (cached) return cached;

    if (!this.apiKey) {
      return {
        symbol,
        price: 0,
        bid: 0,
        ask: 0,
        timestamp: Math.floor(Date.now() / 1000),
      };
    }

    try {
      const normalizedSymbol = normalizeSymbol(symbol, 'alpha_vantage');
      const response = await axios.get(this.baseUrl, {
        params: {
          function: 'CURRENCY_EXCHANGE_RATE',
          from_currency: normalizedSymbol.substring(0, 3),
          to_currency: normalizedSymbol.substring(3, 6),
          apikey: this.apiKey,
        },
        timeout: 5000,
      });

      const data = response.data?.['Realtime Currency Exchange Rate'];
      const price = parseFloat(data?.['5. Exchange Rate'] || '0');
      const bid = parseFloat(data?.['8. Bid Price'] || price.toString());
      const ask = parseFloat(data?.['9. Ask Price'] || price.toString());

      const quote = {
        symbol,
        price: price || 0,
        bid: bid || 0,
        ask: ask || 0,
        timestamp: Math.floor(Date.now() / 1000),
      };

      cacheSet(cacheKey, quote, 5);
      return quote;
    } catch (err) {
      logger.error(`Erreur Alpha Vantage getQuote (${symbol}):`);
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
    Map<string, { price: number; bid: number; ask: number; timestamp: number }>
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
    if (!this.apiKey) return false;
    try {
      const response = await axios.get(this.baseUrl, {
        params: {
          function: 'CURRENCY_EXCHANGE_RATE',
          from_currency: 'EUR',
          to_currency: 'USD',
          apikey: this.apiKey,
        },
        timeout: 5000,
      });
      return response.status === 200 && !response.data?.['Error Message'];
    } catch {
      return false;
    }
  }

  private mapInterval(interval: string): string {
    const mapping: Record<string, string> = {
      '1m': '1min',
      '5m': '5min',
      '15m': '15min',
      '30m': '30min',
      '1h': '60min',
    };
    return mapping[interval] || '5min';
  }
}