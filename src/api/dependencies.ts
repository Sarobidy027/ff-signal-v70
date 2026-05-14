import { FastifyRequest, FastifyReply } from 'fastify';

export async function authMiddleware(
  request: FastifyRequest,
  reply: FastifyReply
): Promise < void > {
  try {
    await request.jwtVerify();
  } catch (err) {
    reply.status(401).send({
      error: 'UNAUTHORIZED',
      message: 'Token JWT invalide ou expiré.',
    });
  }
}

export function errorHandler(
  error: Error,
  request: FastifyRequest,
  reply: FastifyReply
): void {
  const statusCode = (error as any).statusCode || 500;
  
  const errorResponse = {
    error: error.name || 'INTERNAL_ERROR',
    message: error.message || 'Une erreur est survenue',
    statusCode,
    path: request.url,
    timestamp: new Date().toISOString(),
  };
  
  if (statusCode === 500) {
    console.error('Erreur 500:', error.message);
  }
  
  reply.status(statusCode).send(errorResponse);
}