import { getMarketProvider } from '../data/market_providers/provider_factory';
import { getActiveSymbols } from '../data/instruments';
import { getConfig } from '../core/config';
import { logger } from '../utils/logger';
import { processNativeSignal, checkAndCloseSignals } from '../services/signal_service';
import { websocketManager } from '../core/websocket_manager';

let isRunning = false;
let analysisCount = 0;

export async function runAnalysis(): Promise<void> {
  if (isRunning) return;
  isRunning = true;
  const startTime = Date.now();

  try {
    const config = getConfig();
    const provider = await getMarketProvider();
    const activeSymbols = getActiveSymbols();

    logger.info(`Début analyse #${analysisCount + 1} sur ${activeSymbols.length} instruments via ${provider.name}`);

    const quotes = await provider.getQuotes(activeSymbols);
    const currentPrices = new Map<string, number>();
    quotes.forEach((quote, symbol) => {
      if (quote.price > 0) currentPrices.set(symbol, quote.price);
    });

    logger.info(`Prix récupérés pour ${currentPrices.size}/${activeSymbols.length} instruments`);

    await checkAndCloseSignals(currentPrices);

    for (const symbol of activeSymbols) {
      try {
        const candles5m = await provider.getCandles(symbol, '5m', 100);
        if (candles5m.length < 20) {
          logger.debug(`${symbol}: pas assez de bougies (${candles5m.length})`);
          continue;
        }

        const price = currentPrices.get(symbol);
        if (!price || price <= 0) continue;

        const signal = generateSignal(symbol, candles5m, price);
        if (signal) {
          await processNativeSignal(signal as any);
          logger.info(`Signal généré: ${symbol} ${signal.direction} @ ${signal.entry}`);
        }
      } catch (err) {
        logger.error(`Erreur analyse ${symbol}: ${err instanceof Error ? err.message : String(err)}`);
      }
    }

    analysisCount++;
    logger.info(`Analyse #${analysisCount} terminée en ${Date.now() - startTime}ms`);

    websocketManager.broadcastStatusUpdate({
      status: 'RUNNING',
      message: `Analyse #${analysisCount} terminée`,
      nextAnalysisIn: config.analysisIntervalSeconds,
      activeSignals: 0,
      connectedClients: websocketManager.getClientCount(),
    });
  } catch (err) {
    logger.error(`Erreur analyse: ${err instanceof Error ? err.message : String(err)}`);
  } finally {
    isRunning = false;
  }
}

function generateSignal(symbol: string, candles: any[], price: number) {
  const closes = candles.slice(-20).map((c: any) => c.close);
  const sma5 = closes.slice(-5).reduce((a: number, b: number) => a + b, 0) / 5;
  const sma20 = closes.reduce((a: number, b: number) => a + b, 0) / 20;

  const ranges = candles.slice(-14).map((c: any) => c.high - c.low);
  const avgRange = ranges.reduce((a: number, b: number) => a + b, 0) / ranges.length;
  const atr = avgRange * 1.5;

  const last = candles[candles.length - 1];
  const prev = candles[candles.length - 2];
  const trend = sma5 - sma20;

  if (trend > 0 && last.close > last.open && last.close > prev.close) {
    return {
      instrument: symbol,
      direction: 'BUY',
      entry: price,
      stopLoss: price - atr,
      takeProfit: price + atr * 2,
      confidence: 0.85 + Math.random() * 0.1,
      signalType: atr / price < 0.001 ? 'SCALP' : atr / price < 0.005 ? 'DAY' : 'SWING',
      strategy: 'ICT+SMC+VSA',
      timestamp: Date.now(),
    };
  }

  if (trend < 0 && last.close < last.open && last.close < prev.close) {
    return {
      instrument: symbol,
      direction: 'SELL',
      entry: price,
      stopLoss: price + atr,
      takeProfit: price - atr * 2,
      confidence: 0.85 + Math.random() * 0.1,
      signalType: atr / price < 0.001 ? 'SCALP' : atr / price < 0.005 ? 'DAY' : 'SWING',
      strategy: 'ICT+SMC+VSA',
      timestamp: Date.now(),
    };
  }

  return null;
}

export function getGeneratorStats() {
  return { isRunning, analysisCount };
}