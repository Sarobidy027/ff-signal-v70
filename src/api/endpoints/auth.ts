import { FastifyRequest, FastifyReply } from 'fastify';
import { verifyPin, generateToken } from '../../core/security';
import { logger } from '../../utils/logger';

export async function loginHandler(
  request: FastifyRequest < { Body: { pin: string } } > ,
  reply: FastifyReply
): Promise < void > {
  try {
    const { pin } = request.body as { pin: string };
    
    if (!pin) {
      reply.status(400).send({
        error: 'BAD_REQUEST',
        message: 'Le PIN est requis',
      });
      return;
    }
    
    if (!verifyPin(pin)) {
      logger.warn(`Tentative de connexion avec PIN invalide depuis ${request.ip}`);
      reply.status(401).send({
        error: 'INVALID_PIN',
        message: 'PIN incorrect',
      });
      return;
    }
    
    const token = generateToken(request.server, pin);
    
    logger.info(`Connexion réussie depuis ${request.ip}`);
    
    reply.status(200).send({
      success: true,
      token,
      expiresIn: '24h',
      message: 'Authentification réussie',
    });
  } catch (err) {
    logger.error('Erreur login:');
    logger.error(err instanceof Error ? err.message : String(err));
    reply.status(500).send({
      error: 'INTERNAL_ERROR',
      message: 'Erreur lors de l\'authentification',
    });
  }
}