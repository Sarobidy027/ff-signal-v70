import { FastifyRequest, FastifyReply } from 'fastify';
import { getConfig } from './config';

/**
 * Vérifie que le PIN fourni correspond au PIN configuré
 */
export function verifyPin(pin: string): boolean {
  const config = getConfig();
  return pin === config.pin;
}

/**
 * Extrait et vérifie le token JWT depuis le header Authorization
 */
export async function authenticateRequest(
  request: FastifyRequest,
  reply: FastifyReply
): Promise < void > {
  try {
    await request.jwtVerify();
  } catch (err) {
    reply.status(401).send({
      error: 'UNAUTHORIZED',
      message: 'Token JWT invalide ou expiré',
    });
  }
}

/**
 * Génère un token JWT pour l'utilisateur authentifié par PIN
 */
export function generateToken(app: any, pin: string): string {
  const token = app.jwt.sign({
    pin: pin,
    role: 'trader',
    iat: Math.floor(Date.now() / 1000),
  });
  return token;
}

/**
 * Décode un token JWT sans vérification (pour lecture du payload)
 */
export function decodeToken(token: string): any {
  const parts = token.split('.');
  if (parts.length !== 3) {
    throw new Error('Token JWT invalide');
  }
  const payload = Buffer.from(parts[1], 'base64').toString('utf8');
  return JSON.parse(payload);
}

/**
 * Vérifie si une requête provient d'une IP autorisée
 * (optionnel, peut être étendu pour whitelister des IPs)
 */
export function isIpAllowed(ip: string): boolean {
  // Pour l'instant, toutes les IPs sont autorisées
  // Peut être configuré pour n'autoriser que certaines IPs
  return true;
}