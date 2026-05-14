import pino from 'pino';
import { getLoggerOptions } from '../core/logging_config';

/**
 * Logger unique pour toute l'application
 */
export const logger = pino(getLoggerOptions());

/**
 * Crée un logger enfant avec un contexte spécifique
 */
export function createChildLogger(context: string) {
  return logger.child({ context });
}