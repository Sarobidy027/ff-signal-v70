import Fastify from 'fastify';
import fastifyCors from '@fastify/cors';
import fastifyJwt from '@fastify/jwt';
import fastifyRateLimit from '@fastify/rate-limit';
import fastifyWebsocket from '@fastify/websocket';
import { getConfig } from './core/config';
import { registerRoutes } from './api/routes';
import { errorHandler } from './api/dependencies';

export async function buildApp() {
  const config = getConfig();
  
  const app = Fastify({
    logger: false,
    trustProxy: true,
  });
  
  await app.register(fastifyCors, {
    origin: config.corsOrigin,
    methods: ['GET', 'POST', 'PUT', 'DELETE', 'OPTIONS'],
    allowedHeaders: ['Content-Type', 'Authorization'],
    credentials: true,
  });
  
  await app.register(fastifyJwt, {
    secret: config.jwtSecret,
    sign: {
      expiresIn: config.jwtExpiry,
    },
  });
  
  await app.register(fastifyRateLimit, {
    max: 100,
    timeWindow: '1 minute',
    keyGenerator: (request) => {
      return request.ip;
    },
  });
  
  await app.register(fastifyWebsocket);
  
  app.setErrorHandler(errorHandler);
  
  await registerRoutes(app);
  
  return app;
}