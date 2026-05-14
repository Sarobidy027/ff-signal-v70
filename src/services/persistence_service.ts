import { getDatabase } from '../core/database';
import { Signal, SignalInput, SignalFilters, SignalSummary } from '../models/signal';
import { DailyPerformance, InstrumentPerformance, GlobalPerformance, InstrumentHeatmap, PerformanceQuery } from '../models/performance';
import { logger } from '../utils/logger';
import { v4 as uuidv4 } from 'uuid';

/**
 * Service de persistance pour les signaux et les performances
 */

// ============================================================
// SIGNALS
// ============================================================

/**
 * Crée un nouveau signal en base de données
 */
export function createSignal(input: SignalInput): Signal {
  const db = getDatabase();
  const now = new Date().toISOString();
  const id = uuidv4();

  const stmt = db.prepare(`
    INSERT INTO signals (id, instrument, direction, entry, stop_loss, take_profit, confidence, signal_type, strategy, status, activated_at, created_at, updated_at)
    VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 'ACTIVE', ?, ?, ?)
  `);

  stmt.run(
    id,
    input.instrument,
    input.direction,
    input.entry,
    input.stopLoss,
    input.takeProfit,
    input.confidence,
    input.signalType,
    input.strategy,
    now,
    now,
    now
  );

  logger.info(`📊 Signal créé: ${id} - ${input.instrument} ${input.direction} @ ${input.entry} (${input.signalType})`);

  return {
    id,
    instrument: input.instrument,
    direction: input.direction,
    entry: input.entry,
    stopLoss: input.stopLoss,
    takeProfit: input.takeProfit,
    confidence: input.confidence,
    signalType: input.signalType,
    strategy: input.strategy,
    status: 'ACTIVE',
    pips: 0,
    activatedAt: now,
    createdAt: now,
    updatedAt: now,
  };
}

/**
 * Récupère un signal par son ID
 */
export function getSignalById(id: string): Signal | null {
  const db = getDatabase();
  const row = db.prepare('SELECT * FROM signals WHERE id = ?').get(id) as any;

  if (!row) return null;

  return mapRowToSignal(row);
}

/**
 * Récupère les signaux selon des filtres
 */
export function getSignals(filters: SignalFilters): { signals: Signal[]; total: number } {
  const db = getDatabase();

  let whereClause = 'WHERE 1=1';
  const params: any[] = [];

  if (filters.status) {
    whereClause += ' AND status = ?';
    params.push(filters.status);
  }

  if (filters.signalType) {
    whereClause += ' AND signal_type = ?';
    params.push(filters.signalType);
  }

  if (filters.instrument) {
    whereClause += ' AND instrument = ?';
    params.push(filters.instrument);
  }

  // Compter le total
  const countRow = db.prepare(`SELECT COUNT(*) as total FROM signals ${whereClause}`).get(...params) as any;
  const total = countRow?.total || 0;

  // Récupérer les résultats paginés
  const sortColumn = filters.sort === 'pips' ? 'pips' : filters.sort === 'confidence' ? 'confidence' : 'activated_at';
  const sortOrder = filters.order === 'asc' ? 'ASC' : 'DESC';

  const rows = db.prepare(`
    SELECT * FROM signals ${whereClause}
    ORDER BY ${sortColumn} ${sortOrder}
    LIMIT ? OFFSET ?
  `).all(...params, filters.limit, filters.offset) as any[];

  const signals = rows.map(mapRowToSignal);

  return { signals, total };
}

/**
 * Met à jour le statut d'un signal (CLOSED ou CANCELLED)
 */
export function updateSignalStatus(
  id: string,
  status: 'CLOSED' | 'CANCELLED',
  result?: 'WIN' | 'LOSS' | 'BREAKEVEN',
  pips?: number
): Signal | null {
  const db = getDatabase();
  const now = new Date().toISOString();

  const stmt = db.prepare(`
    UPDATE signals
    SET status = ?, result = ?, pips = ?, closed_at = ?, updated_at = ?
    WHERE id = ?
  `);

  stmt.run(status, result || null, pips || 0, status === 'CLOSED' ? now : null, now, id);

  return getSignalById(id);
}

/**
 * Récupère le résumé des signaux pour le dashboard
 */
export function getSignalSummary(): SignalSummary {
  const db = getDatabase();
  const today = new Date().toISOString().split('T')[0];

  const totalRow = db.prepare(`
    SELECT
      COUNT(CASE WHEN status = 'ACTIVE' THEN 1 END) as active,
      COUNT(CASE WHEN status = 'CLOSED' THEN 1 END) as closed,
      COUNT(CASE WHEN result = 'WIN' THEN 1 END) as wins,
      COUNT(CASE WHEN result = 'LOSS' THEN 1 END) as losses,
      COUNT(CASE WHEN result = 'BREAKEVEN' THEN 1 END) as breakevens
    FROM signals
  `).get() as any;

  const todayRow = db.prepare(`
    SELECT
      COUNT(*) as today_signals,
      COUNT(CASE WHEN result = 'WIN' THEN 1 END) as today_wins
    FROM signals
    WHERE date(activated_at) = ?
  `).get(today) as any;

  const totalClosed = (totalRow?.wins || 0) + (totalRow?.losses || 0) + (totalRow?.breakevens || 0);
  const winRate = totalClosed > 0 ? ((totalRow?.wins || 0) / totalClosed) * 100 : 0;

  return {
    active: totalRow?.active || 0,
    closed: totalRow?.closed || 0,
    wins: totalRow?.wins || 0,
    losses: totalRow?.losses || 0,
    breakevens: totalRow?.breakevens || 0,
    winRate,
    todaySignals: todayRow?.today_signals || 0,
    todayWins: todayRow?.today_wins || 0,
  };
}

/**
 * Récupère les signaux actifs
 */
export function getActiveSignals(): Signal[] {
  const db = getDatabase();
  const rows = db.prepare(`
    SELECT * FROM signals WHERE status = 'ACTIVE' ORDER BY activated_at DESC
  `).all() as any[];

  return rows.map(mapRowToSignal);
}

// ============================================================
// PERFORMANCE
// ============================================================

/**
 * Calcule et stocke les performances quotidiennes
 */
export function calculateDailyPerformance(date: string): DailyPerformance {
  const db = getDatabase();

  const row = db.prepare(`
    SELECT
      COUNT(*) as total_signals,
      COUNT(CASE WHEN result = 'WIN' THEN 1 END) as wins,
      COUNT(CASE WHEN result = 'LOSS' THEN 1 END) as losses,
      COUNT(CASE WHEN result = 'BREAKEVEN' THEN 1 END) as breakevens,
      COALESCE(SUM(pips), 0) as net_pips,
      COALESCE(SUM(CASE WHEN pips > 0 THEN pips ELSE 0 END), 0) as gross_pips,
      COUNT(CASE WHEN signal_type = 'SCALP' THEN 1 END) as scalp_signals,
      COUNT(CASE WHEN signal_type = 'DAY' THEN 1 END) as day_signals,
      COUNT(CASE WHEN signal_type = 'SWING' THEN 1 END) as swing_signals
    FROM signals
    WHERE date(activated_at) = ? AND status = 'CLOSED'
  `).get(date) as any;

  const totalClosed = (row?.wins || 0) + (row?.losses || 0) + (row?.breakevens || 0);
  const winRate = totalClosed > 0 ? ((row?.wins || 0) / totalClosed) * 100 : 0;
  const grossPips = row?.gross_pips || 0;
  const totalLosses = row?.losses || 0;
  const profitFactor = totalLosses > 0 ? grossPips / Math.abs(grossPips - (row?.net_pips || 0)) : grossPips > 0 ? 999 : 0;

  const performance: DailyPerformance = {
    date,
    totalSignals: row?.total_signals || 0,
    wins: row?.wins || 0,
    losses: row?.losses || 0,
    breakevens: row?.breakevens || 0,
    winRate: Math.round(winRate * 100) / 100,
    netPips: Math.round((row?.net_pips || 0) * 100) / 100,
    grossPips: Math.round(grossPips * 100) / 100,
    profitFactor: Math.round(profitFactor * 100) / 100,
    maxDrawdownPips: 0, // Calculé séparément
    scalpSignals: row?.scalp_signals || 0,
    daySignals: row?.day_signals || 0,
    swingSignals: row?.swing_signals || 0,
  };

  // Upsert dans la table daily_performance
  db.prepare(`
    INSERT INTO daily_performance (date, total_signals, wins, losses, breakevens, win_rate, net_pips, gross_pips, profit_factor, max_drawdown_pips, scalp_signals, day_signals, swing_signals)
    VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
    ON CONFLICT(date) DO UPDATE SET
      total_signals = excluded.total_signals,
      wins = excluded.wins,
      losses = excluded.losses,
      breakevens = excluded.breakevens,
      win_rate = excluded.win_rate,
      net_pips = excluded.net_pips,
      gross_pips = excluded.gross_pips,
      profit_factor = excluded.profit_factor,
      max_drawdown_pips = excluded.max_drawdown_pips,
      scalp_signals = excluded.scalp_signals,
      day_signals = excluded.day_signals,
      swing_signals = excluded.swing_signals
  `).run(
    performance.date,
    performance.totalSignals,
    performance.wins,
    performance.losses,
    performance.breakevens,
    performance.winRate,
    performance.netPips,
    performance.grossPips,
    performance.profitFactor,
    performance.maxDrawdownPips,
    performance.scalpSignals,
    performance.daySignals,
    performance.swingSignals
  );

  return performance;
}

/**
 * Récupère les performances selon une période
 */
export function getPerformance(query: PerformanceQuery): DailyPerformance[] {
  const db = getDatabase();

  let whereClause = 'WHERE 1=1';
  const params: any[] = [];

  if (query.startDate) {
    whereClause += ' AND date >= ?';
    params.push(query.startDate);
  }

  if (query.endDate) {
    whereClause += ' AND date <= ?';
    params.push(query.endDate);
  }

  const rows = db.prepare(`
    SELECT * FROM daily_performance ${whereClause} ORDER BY date DESC
  `).all(...params) as any[];

  return rows.map(row => ({
    id: row.id,
    date: row.date,
    totalSignals: row.total_signals,
    wins: row.wins,
    losses: row.losses,
    breakevens: row.breakevens,
    winRate: row.win_rate,
    netPips: row.net_pips,
    grossPips: row.gross_pips,
    profitFactor: row.profit_factor,
    maxDrawdownPips: row.max_drawdown_pips,
    scalpSignals: row.scalp_signals,
    daySignals: row.day_signals,
    swingSignals: row.swing_signals,
    createdAt: row.created_at,
  }));
}

/**
 * Récupère les performances globales
 */
export function getGlobalPerformance(): GlobalPerformance {
  const db = getDatabase();

  const row = db.prepare(`
    SELECT
      COUNT(*) as total_signals,
      COUNT(CASE WHEN result = 'WIN' THEN 1 END) as total_wins,
      COUNT(CASE WHEN result = 'LOSS' THEN 1 END) as total_losses,
      COUNT(CASE WHEN result = 'BREAKEVEN' THEN 1 END) as total_breakevens,
      COALESCE(SUM(pips), 0) as total_net_pips,
      COALESCE(SUM(CASE WHEN pips > 0 THEN pips ELSE 0 END), 0) as total_gross_pips,
      COALESCE(AVG(confidence), 0) as avg_confidence
    FROM signals
    WHERE status = 'CLOSED'
  `).get() as any;

  const today = new Date().toISOString().split('T')[0];
  const todayRow = db.prepare(`
    SELECT
      COUNT(*) as today_signals,
      COALESCE(SUM(pips), 0) as today_net_pips,
      COUNT(CASE WHEN result = 'WIN' THEN 1 END) as today_wins
    FROM signals
    WHERE date(activated_at) = ? AND status = 'CLOSED'
  `).get(today) as any;

  // Meilleur instrument
  const bestRow = db.prepare(`
    SELECT instrument, COALESCE(SUM(pips), 0) as net_pips
    FROM signals
    WHERE status = 'CLOSED'
    GROUP BY instrument
    ORDER BY net_pips DESC
    LIMIT 1
  `).get() as any;

  // Pire instrument
  const worstRow = db.prepare(`
    SELECT instrument, COALESCE(SUM(pips), 0) as net_pips
    FROM signals
    WHERE status = 'CLOSED'
    GROUP BY instrument
    ORDER BY net_pips ASC
    LIMIT 1
  `).get() as any;

  const totalClosed = (row?.total_wins || 0) + (row?.total_losses || 0) + (row?.total_breakevens || 0);
  const winRate = totalClosed > 0 ? ((row?.total_wins || 0) / totalClosed) * 100 : 0;
  const todayClosed = (todayRow?.today_signals || 0);
  const todayWinRate = todayClosed > 0 ? ((todayRow?.today_wins || 0) / todayClosed) * 100 : 0;

  const grossPips = row?.total_gross_pips || 0;
  const totalLosses = row?.total_losses || 0;
  const profitFactor = totalLosses > 0 ? grossPips / Math.abs(grossPips - (row?.total_net_pips || 0)) : grossPips > 0 ? 999 : 0;

  return {
    totalSignals: row?.total_signals || 0,
    totalWins: row?.total_wins || 0,
    totalLosses: row?.total_losses || 0,
    totalBreakevens: row?.total_breakevens || 0,
    overallWinRate: Math.round(winRate * 100) / 100,
    totalNetPips: Math.round((row?.total_net_pips || 0) * 100) / 100,
    totalGrossPips: Math.round(grossPips * 100) / 100,
    profitFactor: Math.round(profitFactor * 100) / 100,
    maxDrawdownPips: 0,
    avgConfidence: Math.round((row?.avg_confidence || 0) * 100) / 100,
    bestInstrument: bestRow?.instrument || 'N/A',
    worstInstrument: worstRow?.instrument || 'N/A',
    todaySignals: todayRow?.today_signals || 0,
    todayWinRate: Math.round(todayWinRate * 100) / 100,
    todayNetPips: Math.round((todayRow?.today_net_pips || 0) * 100) / 100,
  };
}

/**
 * Récupère la heatmap par instrument
 */
export function getInstrumentHeatmap(): InstrumentHeatmap[] {
  const db = getDatabase();

  const rows = db.prepare(`
    SELECT
      instrument,
      COUNT(*) as total_signals,
      COUNT(CASE WHEN result = 'WIN' THEN 1 END) * 100.0 / COUNT(*) as win_rate,
      COALESCE(SUM(pips), 0) as net_pips,
      COALESCE(AVG(confidence), 0) as avg_confidence,
      COALESCE(SUM(CASE WHEN pips > 0 THEN pips ELSE 0 END), 0) / 
        NULLIF(ABS(COALESCE(SUM(CASE WHEN pips < 0 THEN pips ELSE 0 END), 0)), 0) as profit_factor
    FROM signals
    WHERE status = 'CLOSED'
    GROUP BY instrument
    ORDER BY net_pips DESC
  `).all() as any[];

  return rows.map(row => ({
    instrument: row.instrument,
    totalSignals: row.total_signals,
    winRate: Math.round(row.win_rate * 100) / 100,
    netPips: Math.round(row.net_pips * 100) / 100,
    avgConfidence: Math.round(row.avg_confidence * 100) / 100,
    profitFactor: Math.round((row.profit_factor || 0) * 100) / 100,
  }));
}

// ============================================================
// HELPERS
// ============================================================

function mapRowToSignal(row: any): Signal {
  return {
    id: row.id,
    instrument: row.instrument,
    direction: row.direction,
    entry: row.entry,
    stopLoss: row.stop_loss,
    takeProfit: row.take_profit,
    confidence: row.confidence,
    signalType: row.signal_type,
    strategy: row.strategy,
    status: row.status,
    result: row.result || undefined,
    pips: row.pips || 0,
    activatedAt: row.activated_at,
    closedAt: row.closed_at || undefined,
    createdAt: row.created_at,
    updatedAt: row.updated_at,
  };
}