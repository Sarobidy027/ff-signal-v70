import { FastifyRequest, FastifyReply } from 'fastify';
import { getPerformance, getGlobalPerformance, getInstrumentHeatmap } from '../../services/persistence_service';
import { PerformanceQuery } from '../../models/performance';
import { logger } from '../../utils/logger';

export async function getPerformanceHandler(
  request: FastifyRequest,
  reply: FastifyReply
): Promise < void > {
  try {
    const query = request.query as any;
    
    if (!query.startDate && !query.endDate && !query.instrument) {
      const globalPerf = getGlobalPerformance();
      reply.status(200).send({
        success: true,
        data: globalPerf,
      });
      return;
    }
    
    const perfQuery: PerformanceQuery = {
      startDate: query.startDate,
      endDate: query.endDate,
      instrument: query.instrument,
    };
    
    const performances = getPerformance(perfQuery);
    
    reply.status(200).send({
      success: true,
      data: performances,
      count: performances.length,
    });
  } catch (err) {
    logger.error('Erreur getPerformance:');
    logger.error(err instanceof Error ? err.message : String(err));
    reply.status(500).send({
      error: 'INTERNAL_ERROR',
      message: 'Erreur lors de la récupération des performances',
    });
  }
}

export async function getHeatmapHandler(
  request: FastifyRequest,
  reply: FastifyReply
): Promise < void > {
  try {
    const heatmap = getInstrumentHeatmap();
    
    reply.status(200).send({
      success: true,
      data: heatmap,
    });
  } catch (err) {
    logger.error('Erreur getHeatmap:');
    logger.error(err instanceof Error ? err.message : String(err));
    reply.status(500).send({
      error: 'INTERNAL_ERROR',
      message: 'Erreur lors de la récupération de la heatmap',
    });
  }
}