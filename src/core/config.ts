import dotenv from 'dotenv';
import { z } from 'zod';
import path from 'path';

dotenv.config();

const envSchema = z.object({
  PORT: z.string().default('8000').transform(Number),
  PIN: z.string().min(6).max(20).default('08042026'),
  JWT_SECRET: z.string().min(16).default('ff-signals-mini-super-secret-key-change-in-production'),
  JWT_EXPIRY: z.string().default('24h'),
  DATA_PROVIDER: z.enum(['yahoo', 'alpha_vantage']).default('yahoo'),
  YAHOO_FINANCE_BASE_URL: z.string().url().default('https://query1.finance.yahoo.com'),
  ALPHA_VANTAGE_API_KEY: z.string().optional(),
  FOREX_FACTORY_API_URL: z.string().url().default('https://nfs.faireconomy.media'),
  CORS_ORIGIN: z.string().default('https://ff-signal.netlify.app'),
  LOG_LEVEL: z.enum(['debug', 'info', 'warn', 'error']).default('info'),
  DB_PATH: z.string().default('./data/signals.db'),
  CACHE_TTL_SECONDS: z.string().default('60').transform(Number),
  ANALYSIS_INTERVAL_SECONDS: z.string().default('30').transform(Number),
  MAX_SIGNALS_PER_DAY: z.string().default('100').transform(Number),
  ICT_CONFIDENCE_THRESHOLD: z.string().default('0.75').transform(Number),
  SMC_CONFIDENCE_THRESHOLD: z.string().default('0.70').transform(Number),
  VSA_CONFIDENCE_THRESHOLD: z.string().default('0.70').transform(Number),
  FUNDAMENTAL_CONFIDENCE_THRESHOLD: z.string().default('0.70').transform(Number),
  MIN_RR_RATIO: z.string().default('1.5').transform(Number),
});

const parsed = envSchema.safeParse(process.env);

if (!parsed.success) {
  console.error('❌ Configuration invalide:', parsed.error.format());
  process.exit(1);
}

const env = parsed.data;

export interface AppConfig {
  port: number;
  pin: string;
  jwtSecret: string;
  jwtExpiry: string;
  dataProvider: 'yahoo' | 'alpha_vantage';
  yahooFinanceBaseUrl: string;
  alphaVantageApiKey ? : string;
  forexFactoryApiUrl: string;
  corsOrigin: string;
  logLevel: string;
  dbPath: string;
  cacheTtlSeconds: number;
  analysisIntervalSeconds: number;
  maxSignalsPerDay: number;
  ictConfidenceThreshold: number;
  smcConfidenceThreshold: number;
  vsaConfidenceThreshold: number;
  fundamentalConfidenceThreshold: number;
  minRrRatio: number;
}

let config: AppConfig | null = null;

export function getConfig(): AppConfig {
  if (!config) {
    config = {
      port: env.PORT,
      pin: env.PIN,
      jwtSecret: env.JWT_SECRET,
      jwtExpiry: env.JWT_EXPIRY,
      dataProvider: env.DATA_PROVIDER,
      yahooFinanceBaseUrl: env.YAHOO_FINANCE_BASE_URL,
      alphaVantageApiKey: env.ALPHA_VANTAGE_API_KEY,
      forexFactoryApiUrl: env.FOREX_FACTORY_API_URL,
      corsOrigin: env.CORS_ORIGIN,
      logLevel: env.LOG_LEVEL,
      dbPath: env.DB_PATH,
      cacheTtlSeconds: env.CACHE_TTL_SECONDS,
      analysisIntervalSeconds: env.ANALYSIS_INTERVAL_SECONDS,
      maxSignalsPerDay: env.MAX_SIGNALS_PER_DAY,
      ictConfidenceThreshold: env.ICT_CONFIDENCE_THRESHOLD,
      smcConfidenceThreshold: env.SMC_CONFIDENCE_THRESHOLD,
      vsaConfidenceThreshold: env.VSA_CONFIDENCE_THRESHOLD,
      fundamentalConfidenceThreshold: env.FUNDAMENTAL_CONFIDENCE_THRESHOLD,
      minRrRatio: env.MIN_RR_RATIO,
    };
  }
  return config;
}