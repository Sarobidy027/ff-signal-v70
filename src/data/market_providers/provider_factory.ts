import { MarketDataProvider } from './base_provider';
import { YahooFinanceProvider } from './yahoo_finance';
import { AlphaVantageProvider } from './alpha_vantage';
import { ForexProvider } from './forex_provider';
import { getConfig } from '../../core/config';
import { logger } from '../../utils/logger';

let activeProvider: MarketDataProvider | null = null;

export async function getMarketProvider(): Promise < MarketDataProvider > {
  if (activeProvider) {
    return activeProvider;
  }
  
  const config = getConfig();
  const forexProvider = new ForexProvider();
  
  const isForexAvailable = await forexProvider.isAvailable();
  if (isForexAvailable) {
    activeProvider = forexProvider;
    logger.info('Provider de marché actif: forex');
    return forexProvider;
  }
  
  const yahooProvider = new YahooFinanceProvider();
  const isYahooAvailable = await yahooProvider.isAvailable();
  if (isYahooAvailable) {
    activeProvider = yahooProvider;
    logger.info('Provider de marché actif: yahoo');
    return yahooProvider;
  }
  
  const alphaProvider = new AlphaVantageProvider();
  const isAlphaAvailable = await alphaProvider.isAvailable();
  if (isAlphaAvailable) {
    activeProvider = alphaProvider;
    logger.info('Provider de marché actif: alpha_vantage');
    return alphaProvider;
  }
  
  logger.error('Aucun provider disponible, utilisation forex par défaut');
  activeProvider = forexProvider;
  return forexProvider;
}

export function resetProvider(): void {
  activeProvider = null;
}