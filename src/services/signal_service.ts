import { Signal, SignalInput, NativeSignal } from '../models/signal';
import { getConfig } from '../core/config';
import { logger } from '../utils/logger';
import { createSignal, getActiveSignals, updateSignalStatus, getSignalById } from './persistence_service';
import { cacheGet, cacheSet, cacheDel } from './cache_service';
import { websocketManager } from '../core/websocket_manager';
import { isKillzoneActive, today } from '../utils/time_utils';

/**
 * Service de gestion des signaux
 * Coordonne la réception des signaux du module natif et leur persistance
 */

let signalsGeneratedToday = 0;
let lastResetDate = '';

/**
 * Traite un signal natif (Rust) et le persiste
 */
export async function processNativeSignal(nativeSignal: NativeSignal): Promise < Signal | null > {
  // Vérifier le quota quotidien
  const currentDate = today();
  if (lastResetDate !== currentDate) {
    signalsGeneratedToday = 0;
    lastResetDate = currentDate;
  }
  
  const config = getConfig();
  if (signalsGeneratedToday >= config.maxSignalsPerDay) {
    logger.warn(`⚠️ Quota quotidien de signaux atteint (${config.maxSignalsPerDay})`);
    return null;
  }
  
  // Vérifier si un signal similaire existe déjà (même instrument, même direction, fenêtre de 5 minutes)
  const activeSignals = getActiveSignals();
  const duplicate = activeSignals.find(s => {
    const timeDiff = Math.abs(new Date().getTime() - new Date(s.activatedAt).getTime());
    return (
      s.instrument === nativeSignal.instrument &&
      s.direction === nativeSignal.direction &&
      s.signalType === nativeSignal.signalType &&
      timeDiff < 5 * 60 * 1000 // 5 minutes
    );
  });
  
  if (duplicate) {
    logger.debug(`🔁 Signal dupliqué ignoré: ${nativeSignal.instrument} ${nativeSignal.direction}`);
    return null;
  }
  
  // Créer le signal
  const signalInput: SignalInput = {
    instrument: nativeSignal.instrument,
    direction: nativeSignal.direction as 'BUY' | 'SELL',
    entry: nativeSignal.entry,
    stopLoss: nativeSignal.stopLoss,
    takeProfit: nativeSignal.takeProfit,
    confidence: nativeSignal.confidence,
    signalType: nativeSignal.signalType as 'SCALP' | 'DAY' | 'SWING',
    strategy: nativeSignal.strategy,
  };
  
  const signal = createSignal(signalInput);
  signalsGeneratedToday++;
  
  logger.info(`✅ Signal activé: ${signal.id} - ${signal.instrument} ${signal.direction} ${signal.signalType} (confiance: ${(signal.confidence * 100).toFixed(1)}%)`);
  
  // Notifier les clients WebSocket
  websocketManager.broadcastSignalActivated({
    id: signal.id,
    instrument: signal.instrument,
    direction: signal.direction,
    entry: signal.entry,
    stopLoss: signal.stopLoss,
    takeProfit: signal.takeProfit,
    confidence: signal.confidence,
    signalType: signal.signalType,
    strategy: signal.strategy,
    activatedAt: signal.activatedAt,
  });
  
  return signal;
}

/**
 * Vérifie et clôture les signaux actifs selon les prix actuels
 */
export async function checkAndCloseSignals(currentPrices: Map < string, number > ): Promise < void > {
  const activeSignals = getActiveSignals();
  
  for (const signal of activeSignals) {
    const currentPrice = currentPrices.get(signal.instrument);
    if (!currentPrice) continue;
    
    let shouldClose = false;
    let result: 'WIN' | 'LOSS' | 'BREAKEVEN' = 'BREAKEVEN';
    let pips = 0;
    
    if (signal.direction === 'BUY') {
      if (currentPrice >= signal.takeProfit) {
        shouldClose = true;
        result = 'WIN';
        pips = (signal.takeProfit - signal.entry) / 0.0001;
      } else if (currentPrice <= signal.stopLoss) {
        shouldClose = true;
        result = 'LOSS';
        pips = (signal.stopLoss - signal.entry) / 0.0001;
      }
    } else {
      if (currentPrice <= signal.takeProfit) {
        shouldClose = true;
        result = 'WIN';
        pips = (signal.entry - signal.takeProfit) / 0.0001;
      } else if (currentPrice >= signal.stopLoss) {
        shouldClose = true;
        result = 'LOSS';
        pips = (signal.entry - signal.stopLoss) / 0.0001;
      }
    }
    
    if (shouldClose) {
      const updatedSignal = updateSignalStatus(signal.id, 'CLOSED', result, Math.round(pips * 10) / 10);
      
      if (updatedSignal) {
        logger.info(`🔒 Signal clôturé: ${signal.id} - ${result} (${pips.toFixed(1)} pips)`);
        
        websocketManager.broadcastSignalClosed(signal.id, result, Math.round(pips * 10) / 10);
        
        // Mettre à jour le cache des performances
        cacheDel(`performance:${today()}`);
        cacheDel('performance:global');
        cacheDel('performance:heatmap');
      }
    }
  }
}

/**
 * Récupère les statistiques du service
 */
export function getSignalServiceStats() {
  return {
    signalsGeneratedToday,
    lastResetDate,
    activeSignals: getActiveSignals().length,
  };
}