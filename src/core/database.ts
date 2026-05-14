import Database from 'better-sqlite3';
import path from 'path';
import fs from 'fs';
import { getConfig } from './config';
import { logger } from '../utils/logger';

let db: Database.Database | null = null;

/**
 * Récupère l'instance unique de la base de données
 */
export function getDatabase(): Database.Database {
  if (!db) {
    const config = getConfig();
    
    // S'assurer que le répertoire de la base de données existe
    const dbDir = path.dirname(config.dbPath);
    if (!fs.existsSync(dbDir)) {
      fs.mkdirSync(dbDir, { recursive: true });
    }
    
    db = new Database(config.dbPath);
    
    // Activer WAL pour de meilleures performances
    db.pragma('journal_mode = WAL');
    db.pragma('foreign_keys = ON');
    db.pragma('synchronous = NORMAL');
    db.pragma('cache_size = -20000'); // 20MB cache
    
    logger.info(`🗄️ Base de données initialisée: ${config.dbPath}`);
  }
  
  return db;
}

/**
 * Initialise les tables de la base de données
 */
export async function initializeDatabase(): Promise < void > {
  const database = getDatabase();
  
  // Table des signaux
  database.exec(`
    CREATE TABLE IF NOT EXISTS signals (
      id TEXT PRIMARY KEY,
      instrument TEXT NOT NULL,
      direction TEXT NOT NULL CHECK(direction IN ('BUY', 'SELL')),
      entry REAL NOT NULL,
      stop_loss REAL NOT NULL,
      take_profit REAL NOT NULL,
      confidence REAL NOT NULL,
      signal_type TEXT NOT NULL CHECK(signal_type IN ('SCALP', 'DAY', 'SWING')),
      strategy TEXT NOT NULL,
      status TEXT NOT NULL DEFAULT 'ACTIVE' CHECK(status IN ('ACTIVE', 'CLOSED', 'CANCELLED')),
      result TEXT CHECK(result IN ('WIN', 'LOSS', 'BREAKEVEN', NULL)),
      pips REAL DEFAULT 0,
      activated_at TEXT NOT NULL,
      closed_at TEXT,
      created_at TEXT NOT NULL DEFAULT (datetime('now')),
      updated_at TEXT NOT NULL DEFAULT (datetime('now'))
    );
    
    CREATE INDEX IF NOT EXISTS idx_signals_instrument ON signals(instrument);
    CREATE INDEX IF NOT EXISTS idx_signals_status ON signals(status);
    CREATE INDEX IF NOT EXISTS idx_signals_type ON signals(signal_type);
    CREATE INDEX IF NOT EXISTS idx_signals_activated_at ON signals(activated_at);
  `);
  
  // Table des performances quotidiennes
  database.exec(`
    CREATE TABLE IF NOT EXISTS daily_performance (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      date TEXT NOT NULL UNIQUE,
      total_signals INTEGER NOT NULL DEFAULT 0,
      wins INTEGER NOT NULL DEFAULT 0,
      losses INTEGER NOT NULL DEFAULT 0,
      breakevens INTEGER NOT NULL DEFAULT 0,
      win_rate REAL NOT NULL DEFAULT 0,
      net_pips REAL NOT NULL DEFAULT 0,
      gross_pips REAL NOT NULL DEFAULT 0,
      profit_factor REAL NOT NULL DEFAULT 0,
      max_drawdown_pips REAL NOT NULL DEFAULT 0,
      scalp_signals INTEGER NOT NULL DEFAULT 0,
      day_signals INTEGER NOT NULL DEFAULT 0,
      swing_signals INTEGER NOT NULL DEFAULT 0,
      created_at TEXT NOT NULL DEFAULT (datetime('now'))
    );
    
    CREATE INDEX IF NOT EXISTS idx_performance_date ON daily_performance(date);
  `);
  
  // Table des performances par instrument
  database.exec(`
    CREATE TABLE IF NOT EXISTS instrument_performance (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      date TEXT NOT NULL,
      instrument TEXT NOT NULL,
      total_signals INTEGER NOT NULL DEFAULT 0,
      wins INTEGER NOT NULL DEFAULT 0,
      losses INTEGER NOT NULL DEFAULT 0,
      win_rate REAL NOT NULL DEFAULT 0,
      net_pips REAL NOT NULL DEFAULT 0,
      UNIQUE(date, instrument)
    );
    
    CREATE INDEX IF NOT EXISTS idx_instrument_perf_date ON instrument_performance(date);
    CREATE INDEX IF NOT EXISTS idx_instrument_perf_instrument ON instrument_performance(instrument);
  `);
  
  // Table des configurations système
  database.exec(`
    CREATE TABLE IF NOT EXISTS system_config (
      key TEXT PRIMARY KEY,
      value TEXT NOT NULL,
      updated_at TEXT NOT NULL DEFAULT (datetime('now'))
    );
  `);
  
  // Table des logs d'événements
  database.exec(`
    CREATE TABLE IF NOT EXISTS event_logs (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      event_type TEXT NOT NULL,
      payload TEXT,
      created_at TEXT NOT NULL DEFAULT (datetime('now'))
    );
    
    CREATE INDEX IF NOT EXISTS idx_event_logs_type ON event_logs(event_type);
    CREATE INDEX IF NOT EXISTS idx_event_logs_created ON event_logs(created_at);
  `);
  
  logger.info('✅ Tables de la base de données initialisées');
}

/**
 * Ferme la connexion à la base de données
 */
export function closeDatabase(): void {
  if (db) {
    db.close();
    db = null;
    logger.info('🗄️ Connexion à la base de données fermée');
  }
}