import { FastifyInstance } from 'fastify';
import { authMiddleware } from './dependencies';
import { loginHandler } from './endpoints/auth';
import { getSignalsHandler, getSignalByIdHandler } from './endpoints/signals';
import { getPerformanceHandler, getHeatmapHandler } from './endpoints/performance';
import { websocketHandler } from './endpoints/ws';

export async function registerRoutes(app: FastifyInstance): Promise < void > {
  app.post('/api/auth/login', loginHandler);
  
  app.get('/api/signals', { preHandler: [authMiddleware] }, getSignalsHandler);
  
  app.get('/api/signals/:id', { preHandler: [authMiddleware] }, getSignalByIdHandler);
  
  app.get('/api/performance', { preHandler: [authMiddleware] }, getPerformanceHandler);
  
  app.get('/api/performance/heatmap', { preHandler: [authMiddleware] }, getHeatmapHandler);
  
  app.register(async function(fastify) {
    fastify.get('/ws', { websocket: true }, websocketHandler as any);
  });
  
  app.get('/health', async () => {
    return {
      status: 'ok',
      timestamp: new Date().toISOString(),
      uptime: process.uptime(),
      version: '1.0.0',
    };
  });
}