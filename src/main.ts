import { buildApp } from './app';
import { initializeDatabase } from './core/database';
import { initializeCache } from './services/cache_service';
import { startScheduler } from './engine/signal_scheduler';
import { logger } from './utils/logger';
import { getConfig } from './core/config';

async function main() {
  const config = getConfig();
  
  logger.info('🚀 Démarrage de FF SIGNALS MINI Backend');
  logger.info(`📡 Port: ${config.port}`);
  logger.info(`🔌 Data Provider: ${config.dataProvider}`);
  logger.info(`📊 Intervalle d'analyse: ${config.analysisIntervalSeconds}s`);
  
  try {
    logger.info('🗄️ Initialisation de la base de données...');
    await initializeDatabase();
    logger.info('✅ Base de données prête');
  } catch (err) {
    logger.error('❌ Erreur initialisation base de données:');
    logger.error(err instanceof Error ? err.message : String(err));
    process.exit(1);
  }
  
  try {
    logger.info('💾 Initialisation du cache...');
    initializeCache();
    logger.info('✅ Cache prêt');
  } catch (err) {
    logger.error('❌ Erreur initialisation cache:');
    logger.error(err instanceof Error ? err.message : String(err));
    process.exit(1);
  }
  
  const app = await buildApp();
  
  try {
    logger.info('⏰ Démarrage du scheduler...');
    startScheduler();
    logger.info('✅ Scheduler démarré');
  } catch (err) {
    logger.error('❌ Erreur démarrage scheduler:');
    logger.error(err instanceof Error ? err.message : String(err));
    process.exit(1);
  }
  
  try {
    await app.listen({
      port: config.port,
      host: '0.0.0.0',
    });
    logger.info(`🌐 Serveur HTTP démarré sur le port ${config.port}`);
  } catch (err) {
    logger.error('❌ Erreur au démarrage du serveur:');
    logger.error(err instanceof Error ? err.message : String(err));
    process.exit(1);
  }
  
  const gracefulShutdown = async (signal: string) => {
    logger.info(`🛑 Signal ${signal} reçu, arrêt gracieux...`);
    await app.close();
    process.exit(0);
  };
  
  process.on('SIGTERM', () => gracefulShutdown('SIGTERM'));
  process.on('SIGINT', () => gracefulShutdown('SIGINT'));
}

main().catch((err) => {
  console.error('❌ Erreur fatale au démarrage:');
  console.error(err instanceof Error ? err.message : String(err));
  process.exit(1);
});