import { getConfig } from './config';

/**
 * Configuration du logger Pino
 * Retourne les options de configuration pour pino
 */
export function getLoggerOptions() {
  const config = getConfig();
  
  const isProduction = process.env.NODE_ENV === 'production';
  
  return {
    level: config.logLevel,
    ...(isProduction ?
      {} :
      {
        transport: {
          target: 'pino-pretty',
          options: {
            colorize: true,
            translateTime: 'SYS:HH:MM:ss',
            ignore: 'pid,hostname',
          },
        },
      }),
    redact: {
      paths: ['password', 'token', 'jwt', 'secret', 'authorization'],
      censor: '[REDACTED]',
    },
  };
}