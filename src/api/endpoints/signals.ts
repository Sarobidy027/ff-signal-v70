import { FastifyRequest, FastifyReply } from 'fastify';
import { getSignals, getSignalById } from '../../services/persistence_service';
import { SignalFilters } from '../../models/signal';
import { logger } from '../../utils/logger';

export async function getSignalsHandler(
  request: FastifyRequest,
  reply: FastifyReply
): Promise<void> {
  try {
    const query = request.query as Record<string, string | undefined>;

    const sortValue = (query.sort || 'activatedAt');
    const validSortValues = ['activatedAt', 'confidence', 'pips'];
    const sort = validSortValues.includes(sortValue)
      ? (sortValue as 'activatedAt' | 'confidence' | 'pips')
      : 'activatedAt';

    const orderValue = (query.order || 'desc');
    const validOrderValues = ['asc', 'desc'];
    const order = validOrderValues.includes(orderValue)
      ? (orderValue as 'asc' | 'desc')
      : 'desc';

    const filters: SignalFilters = {
      status: (query.status as SignalFilters['status']) || undefined,
      signalType: (query.type as SignalFilters['signalType']) || undefined,
      instrument: query.instrument || undefined,
      limit: query.limit ? parseInt(query.limit, 10) : 50,
      offset: query.offset ? parseInt(query.offset, 10) : 0,
      sort,
      order,
    };

    const { signals, total } = getSignals(filters);

    reply.status(200).send({
      success: true,
      data: signals,
      pagination: {
        total,
        limit: filters.limit,
        offset: filters.offset,
        hasMore: filters.offset + filters.limit < total,
      },
    });
  } catch (err: unknown) {
    if (err instanceof Error && err.name === 'ValidationError') {
      reply.status(400).send({
        error: 'VALIDATION_ERROR',
        message: err.message,
        details: (err as any).errors,
      });
      return;
    }

    const message = err instanceof Error ? err.message : String(err);
    logger.error('Erreur getSignals:');
    logger.error(message);
    reply.status(500).send({
      error: 'INTERNAL_ERROR',
      message: 'Erreur lors de la récupération des signaux',
    });
  }
}

export async function getSignalByIdHandler(
  request: FastifyRequest<{ Params: { id: string } }>,
  reply: FastifyReply
): Promise<void> {
  try {
    const { id } = request.params;
    const signal = getSignalById(id);

    if (!signal) {
      reply.status(404).send({
        error: 'NOT_FOUND',
        message: `Signal ${id} introuvable`,
      });
      return;
    }

    reply.status(200).send({
      success: true,
      data: signal,
    });
  } catch (err: unknown) {
    const message = err instanceof Error ? err.message : String(err);
    logger.error('Erreur getSignalById:');
    logger.error(message);
    reply.status(500).send({
      error: 'INTERNAL_ERROR',
      message: 'Erreur lors de la récupération du signal',
    });
  }
}