import { WebSocket } from 'ws';
import { logger } from '../utils/logger';
import { WebSocketEvent, SignalActivatedEvent, SignalClosedEvent, PerformanceUpdateEvent, StatusUpdateEvent } from '../models/websocket_events';

class WebSocketManager {
  private clients: Map < string, WebSocket > = new Map();
  private heartbeatInterval: NodeJS.Timeout | null = null;
  
  constructor() {
    this.startHeartbeat();
  }
  
  addClient(clientId: string, ws: WebSocket): void {
    this.clients.set(clientId, ws);
    logger.info(`Client WebSocket connecté: ${clientId}. Total: ${this.clients.size}`);
    
    ws.on('close', () => {
      this.removeClient(clientId);
    });
    
    ws.on('error', (err) => {
      logger.error(`Erreur WebSocket client ${clientId}:`);
      logger.error(err instanceof Error ? err.message : String(err));
      this.removeClient(clientId);
    });
    
    ws.on('pong', () => {});
  }
  
  removeClient(clientId: string): void {
    this.clients.delete(clientId);
    logger.info(`Client WebSocket déconnecté: ${clientId}. Total: ${this.clients.size}`);
  }
  
  broadcast(event: WebSocketEvent): void {
    const message = JSON.stringify(event);
    
    this.clients.forEach((ws, clientId) => {
      if (ws.readyState === WebSocket.OPEN) {
        try {
          ws.send(message);
        } catch (err) {
          logger.error(`Erreur d'envoi WebSocket au client ${clientId}:`);
          logger.error(err instanceof Error ? err.message : String(err));
          this.removeClient(clientId);
        }
      } else if (ws.readyState === WebSocket.CLOSED || ws.readyState === WebSocket.CLOSING) {
        this.removeClient(clientId);
      }
    });
  }
  
  broadcastSignalActivated(signal: SignalActivatedEvent['payload']): void {
    const event: SignalActivatedEvent = {
      type: 'signal_activated',
      payload: signal,
      timestamp: new Date().toISOString(),
    };
    this.broadcast(event);
  }
  
  broadcastSignalClosed(signalId: string, result: string, pips: number): void {
    const event: SignalClosedEvent = {
      type: 'signal_closed',
      payload: {
        signalId,
        result,
        pips,
        closedAt: new Date().toISOString(),
      },
      timestamp: new Date().toISOString(),
    };
    this.broadcast(event);
  }
  
  broadcastPerformanceUpdate(performance: PerformanceUpdateEvent['payload']): void {
    const event: PerformanceUpdateEvent = {
      type: 'performance_update',
      payload: performance,
      timestamp: new Date().toISOString(),
    };
    this.broadcast(event);
  }
  
  broadcastStatusUpdate(status: StatusUpdateEvent['payload']): void {
    const event: StatusUpdateEvent = {
      type: 'status_update',
      payload: status,
      timestamp: new Date().toISOString(),
    };
    this.broadcast(event);
  }
  
  getClientCount(): number {
    return this.clients.size;
  }
  
  private startHeartbeat(): void {
    this.heartbeatInterval = setInterval(() => {
      this.clients.forEach((ws, clientId) => {
        if (ws.readyState === WebSocket.OPEN) {
          ws.ping();
        } else if (ws.readyState === WebSocket.CLOSED || ws.readyState === WebSocket.CLOSING) {
          this.removeClient(clientId);
        }
      });
    }, 30000);
    
    logger.info('Heartbeat WebSocket démarré');
  }
  
  stopHeartbeat(): void {
    if (this.heartbeatInterval) {
      clearInterval(this.heartbeatInterval);
      this.heartbeatInterval = null;
    }
  }
  
  closeAll(): void {
    this.stopHeartbeat();
    this.clients.forEach((ws) => {
      ws.close(1000, 'Serveur en cours d\'arrêt');
    });
    this.clients.clear();
    logger.info('Toutes les connexions WebSocket fermées');
  }
}

export const websocketManager = new WebSocketManager();