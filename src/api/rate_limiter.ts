import { FastifyRequest, FastifyReply } from 'fastify';

/**
 * Map pour stocker les compteurs de requêtes par IP
 */
const requestCounts = new Map<string, { count: number; resetTime: number }>();

/**
 * Middleware de rate limiting simple (en complément de @fastify/rate-limit)
 * Protège spécifiquement l'endpoint de login
 */
export async function loginRateLimiter(
  request: FastifyRequest,
  reply: FastifyReply
): Promise<void> {
  const ip = request.ip;
  const now = Date.now();
  const windowMs = 60 * 1000; // 1 minute
  const maxAttempts = 5; // 5 tentatives max par minute

  let record = requestCounts.get(ip);

  if (!record || now > record.resetTime) {
    record = { count: 0, resetTime: now + windowMs };
    requestCounts.set(ip, record);
  }

  record.count++;

  if (record.count > maxAttempts) {
    reply.status(429).send({
      error: 'TOO_MANY_REQUESTS',
      message: `Trop de tentatives de connexion. Réessayez dans ${Math.ceil((record.resetTime - now) / 1000)} secondes.`,
      retryAfter: Math.ceil((record.resetTime - now) / 1000),
    });
    return;
  }
}

/**
 * Nettoie les entrées expirées du rate limiter
 */
setInterval(() => {
  const now = Date.now();
  for (const [ip, record] of requestCounts.entries()) {
    if (now > record.resetTime) {
      requestCounts.delete(ip);
    }
  }
}, 60 * 1000);