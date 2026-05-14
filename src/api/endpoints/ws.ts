import { FastifyRequest } from 'fastify';
import { WebSocket } from 'ws';
import { v4 as uuidv4 } from 'uuid';
import { websocketManager } from '../../core/websocket_manager';
import { logger } from '../../utils/logger';
import { getSignalSummary, getGlobalPerformance } from '../../services/persistence_service';

export async function websocketHandler(
  socket: WebSocket,
  request: FastifyRequest
): Promise < void > {
  const clientId = uuidv4();
  
  logger.info(`Nouvelle connexion WebSocket: ${clientId}`);
  
  websocketManager.addClient(clientId, socket);
  
  try {
    const summary = getSignalSummary();
    const performance = getGlobalPerformance();
    
    socket.send(JSON.stringify({
      type: 'initial_data',
      payload: {
        summary,
        performance,
      },
      timestamp: new Date().toISOString(),
    }));
  } catch (err) {
    logger.error('Erreur envoi données initiales WebSocket:');
    logger.error(err instanceof Error ? err.message : String(err));
  }
  
  socket.on('message', (data: Buffer) => {
    try {
      const message = JSON.parse(data.toString());
      
      switch (message.type) {
        case 'ping':
          socket.send(JSON.stringify({ type: 'pong', timestamp: new Date().toISOString() }));
          break;
        case 'subscribe':
          logger.debug(`Client ${clientId} s'abonne à: ${message.channels}`);
          break;
        default:
          logger.debug(`Message inconnu du client ${clientId}: ${message.type}`);
      }
    } catch (err) {
      logger.error(`Erreur parsing message WebSocket client ${clientId}:`);
      logger.error(err instanceof Error ? err.message : String(err));
    }
  });
  
  socket.on('error', (err) => {
    logger.error(`Erreur WebSocket client ${clientId}:`);
    logger.error(err instanceof Error ? err.message : String(err));
  });
  
  socket.on('close', (code: number, reason: Buffer) => {
    logger.info(`Connexion WebSocket fermée: ${clientId} (code: ${code})`);
  });
}