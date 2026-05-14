/**
 * Configuration des 16 instruments tradés
 * 12 paires Forex + 4 cryptos
 */

export interface InstrumentConfig {
  symbol: string;
  name: string;
  type: 'FOREX' | 'CRYPTO';
  pipSize: number;
  pipValue: number; // Valeur d'un pip en USD pour 1 lot standard
  spread: number; // Spread moyen en pips
  minVolume: number;
  maxVolume: number;
  decimals: number;
  isActive: boolean;
}

export const INSTRUMENTS: InstrumentConfig[] = [
  // FOREX
  {
    symbol: 'EUR/USD',
    name: 'Euro / US Dollar',
    type: 'FOREX',
    pipSize: 0.0001,
    pipValue: 10,
    spread: 1.0,
    minVolume: 0.01,
    maxVolume: 50,
    decimals: 5,
    isActive: true,
  },
  {
    symbol: 'USD/JPY',
    name: 'US Dollar / Japanese Yen',
    type: 'FOREX',
    pipSize: 0.01,
    pipValue: 9.5,
    spread: 1.2,
    minVolume: 0.01,
    maxVolume: 50,
    decimals: 3,
    isActive: true,
  },
  {
    symbol: 'GBP/USD',
    name: 'British Pound / US Dollar',
    type: 'FOREX',
    pipSize: 0.0001,
    pipValue: 10,
    spread: 1.3,
    minVolume: 0.01,
    maxVolume: 50,
    decimals: 5,
    isActive: true,
  },
  {
    symbol: 'AUD/USD',
    name: 'Australian Dollar / US Dollar',
    type: 'FOREX',
    pipSize: 0.0001,
    pipValue: 10,
    spread: 1.1,
    minVolume: 0.01,
    maxVolume: 50,
    decimals: 5,
    isActive: true,
  },
  {
    symbol: 'USD/CAD',
    name: 'US Dollar / Canadian Dollar',
    type: 'FOREX',
    pipSize: 0.0001,
    pipValue: 7.5,
    spread: 1.4,
    minVolume: 0.01,
    maxVolume: 50,
    decimals: 5,
    isActive: true,
  },
  {
    symbol: 'USD/CHF',
    name: 'US Dollar / Swiss Franc',
    type: 'FOREX',
    pipSize: 0.0001,
    pipValue: 11,
    spread: 1.2,
    minVolume: 0.01,
    maxVolume: 50,
    decimals: 5,
    isActive: true,
  },
  {
    symbol: 'NZD/USD',
    name: 'New Zealand Dollar / US Dollar',
    type: 'FOREX',
    pipSize: 0.0001,
    pipValue: 10,
    spread: 1.6,
    minVolume: 0.01,
    maxVolume: 50,
    decimals: 5,
    isActive: true,
  },
  {
    symbol: 'EUR/GBP',
    name: 'Euro / British Pound',
    type: 'FOREX',
    pipSize: 0.0001,
    pipValue: 12,
    spread: 1.0,
    minVolume: 0.01,
    maxVolume: 50,
    decimals: 5,
    isActive: true,
  },
  {
    symbol: 'GBP/JPY',
    name: 'British Pound / Japanese Yen',
    type: 'FOREX',
    pipSize: 0.01,
    pipValue: 9.5,
    spread: 2.0,
    minVolume: 0.01,
    maxVolume: 50,
    decimals: 3,
    isActive: true,
  },
  {
    symbol: 'EUR/JPY',
    name: 'Euro / Japanese Yen',
    type: 'FOREX',
    pipSize: 0.01,
    pipValue: 9.5,
    spread: 1.5,
    minVolume: 0.01,
    maxVolume: 50,
    decimals: 3,
    isActive: true,
  },
  {
    symbol: 'AUD/NZD',
    name: 'Australian Dollar / New Zealand Dollar',
    type: 'FOREX',
    pipSize: 0.0001,
    pipValue: 6.5,
    spread: 2.0,
    minVolume: 0.01,
    maxVolume: 50,
    decimals: 5,
    isActive: true,
  },
  {
    symbol: 'EUR/CHF',
    name: 'Euro / Swiss Franc',
    type: 'FOREX',
    pipSize: 0.0001,
    pipValue: 11,
    spread: 1.3,
    minVolume: 0.01,
    maxVolume: 50,
    decimals: 5,
    isActive: true,
  },
  // CRYPTO
  {
    symbol: 'BTC/USD',
    name: 'Bitcoin / US Dollar',
    type: 'CRYPTO',
    pipSize: 1,
    pipValue: 1,
    spread: 10,
    minVolume: 0.001,
    maxVolume: 10,
    decimals: 2,
    isActive: true,
  },
  {
    symbol: 'ETH/USD',
    name: 'Ethereum / US Dollar',
    type: 'CRYPTO',
    pipSize: 0.1,
    pipValue: 0.1,
    spread: 0.5,
    minVolume: 0.01,
    maxVolume: 100,
    decimals: 2,
    isActive: true,
  },
  {
    symbol: 'XRP/USD',
    name: 'Ripple / US Dollar',
    type: 'CRYPTO',
    pipSize: 0.001,
    pipValue: 0.001,
    spread: 0.002,
    minVolume: 1,
    maxVolume: 10000,
    decimals: 4,
    isActive: true,
  },
  {
    symbol: 'LTC/USD',
    name: 'Litecoin / US Dollar',
    type: 'CRYPTO',
    pipSize: 0.01,
    pipValue: 0.01,
    spread: 0.02,
    minVolume: 0.1,
    maxVolume: 1000,
    decimals: 2,
    isActive: true,
  },
];

/**
 * Récupère la configuration d'un instrument par son symbole
 */
export function getInstrumentConfig(symbol: string): InstrumentConfig | undefined {
  return INSTRUMENTS.find(i => i.symbol === symbol);
}

/**
 * Récupère tous les instruments actifs
 */
export function getActiveInstruments(): InstrumentConfig[] {
  return INSTRUMENTS.filter(i => i.isActive);
}

/**
 * Récupère les symboles de tous les instruments actifs
 */
export function getActiveSymbols(): string[] {
  return getActiveInstruments().map(i => i.symbol);
}

/**
 * Récupère le pip size pour un instrument donné
 */
export function getPipSize(symbol: string): number {
  const config = getInstrumentConfig(symbol);
  return config?.pipSize || 0.0001;
}