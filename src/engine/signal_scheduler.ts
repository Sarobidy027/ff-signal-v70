import { getConfig } from '../core/config';
import { logger } from '../utils/logger';
import { runAnalysis } from './signal_generator';
import { calculateDailyPerformance } from '../services/persistence_service';
import { today } from '../utils/time_utils';

let schedulerInterval: NodeJS.Timeout | null = null;
let dailyTaskInterval: NodeJS.Timeout | null = null;

export function startScheduler(): void {
  const config = getConfig();
  
  const intervalMs = config.analysisIntervalSeconds * 1000;
  
  logger.info(`⏰ Scheduler configuré avec intervalle de ${config.analysisIntervalSeconds}s`);
  
  runAnalysis().catch((err) => {
    logger.error('❌ Erreur première analyse:');
    logger.error(err instanceof Error ? err.message : String(err));
  });
  
  schedulerInterval = setInterval(() => {
    runAnalysis().catch((err) => {
      logger.error('❌ Erreur analyse programmée:');
      logger.error(err instanceof Error ? err.message : String(err));
    });
  }, intervalMs);
  
  dailyTaskInterval = setInterval(() => {
    runDailyTasks().catch((err) => {
      logger.error('❌ Erreur tâches quotidiennes:');
      logger.error(err instanceof Error ? err.message : String(err));
    });
  }, 60 * 60 * 1000);
  
  logger.info('✅ Scheduler démarré');
}

export function stopScheduler(): void {
  if (schedulerInterval) {
    clearInterval(schedulerInterval);
    schedulerInterval = null;
  }
  
  if (dailyTaskInterval) {
    clearInterval(dailyTaskInterval);
    dailyTaskInterval = null;
  }
  
  logger.info('🛑 Scheduler arrêté');
}

async function runDailyTasks(): Promise < void > {
  try {
    const currentDate = today();
    const performance = calculateDailyPerformance(currentDate);
    
    logger.info(
      `📊 Performance ${currentDate}: ` +
      `${performance.totalSignals} signaux, ${performance.winRate}% win rate`
    );
  } catch (err) {
    logger.error('❌ Erreur tâches quotidiennes:');
    logger.error(err instanceof Error ? err.message : String(err));
  }
}

export async function forceAnalysis(): Promise < void > {
  logger.info('🔧 Analyse forcée demandée');
  await runAnalysis();
}

export function getSchedulerStatus() {
  return {
    isRunning: schedulerInterval !== null,
    nextAnalysisIn: schedulerInterval ? getConfig().analysisIntervalSeconds : 0,
  };
}