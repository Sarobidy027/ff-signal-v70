import { z } from 'zod';

/**
 * Schémas de validation Zod pour les entrées API
 */

export const loginSchema = z.object({
  pin: z.string().min(6).max(20),
});

export const signalQuerySchema = z.object({
  status: z.enum(['ACTIVE', 'CLOSED', 'CANCELLED']).optional(),
  type: z.enum(['SCALP', 'DAY', 'SWING']).optional(),
  instrument: z.string().optional(),
  limit: z.string().optional().transform(val => val ? parseInt(val, 10) : 50),
  offset: z.string().optional().transform(val => val ? parseInt(val, 10) : 0),
  sort: z.enum(['activated_at', 'confidence', 'pips']).optional().default('activated_at'),
  order: z.enum(['asc', 'desc']).optional().default('desc'),
});

export const performanceQuerySchema = z.object({
  startDate: z.string().optional(),
  endDate: z.string().optional(),
  instrument: z.string().optional(),
});

export const instrumentSchema = z.enum([
  'EUR/USD', 'USD/JPY', 'GBP/USD', 'AUD/USD',
  'USD/CAD', 'USD/CHF', 'NZD/USD', 'EUR/GBP',
  'GBP/JPY', 'EUR/JPY', 'AUD/NZD', 'EUR/CHF',
  'BTC/USD', 'ETH/USD', 'XRP/USD', 'LTC/USD',
]);

export type Instrument = z.infer < typeof instrumentSchema > ;

/**
 * Valide les données d'entrée avec un schéma Zod
 */
export function validateInput < T > (schema: z.ZodSchema < T > , data: unknown): T {
  const result = schema.safeParse(data);
  if (!result.success) {
    const errors = result.error.errors.map(e => ({
      field: e.path.join('.'),
      message: e.message,
    }));
    throw new ValidationError('Validation échouée', errors);
  }
  return result.data;
}

export class ValidationError extends Error {
  public errors: Array < { field: string;message: string } > ;
  
  constructor(message: string, errors: Array < { field: string;message: string } > ) {
    super(message);
    this.name = 'ValidationError';
    this.errors = errors;
  }
}