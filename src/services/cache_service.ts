import NodeCache from 'node-cache';
import { getConfig } from '../core/config';
import { logger } from '../utils/logger';

let cache: NodeCache | null = null;

export function initializeCache(): void {
  const config = getConfig();
  
  cache = new NodeCache({
    stdTTL: config.cacheTtlSeconds,
    checkperiod: Math.floor(config.cacheTtlSeconds * 0.2),
    useClones: false,
  });
  
  logger.info(`💾 Cache initialisé avec TTL de ${config.cacheTtlSeconds}s`);
}

function getCache(): NodeCache {
  if (!cache) {
    throw new Error('Cache non initialisé.');
  }
  return cache;
}

export function cacheGet < T > (key: string): T | undefined {
  try {
    return getCache().get < T > (key);
  } catch (err) {
    logger.error(`❌ Erreur lecture cache (${key}):`);
    logger.error(err instanceof Error ? err.message : String(err));
    return undefined;
  }
}

export function cacheSet < T > (key: string, value: T, ttl ? : number): void {
  try {
    if (ttl) {
      getCache().set(key, value, ttl);
    } else {
      getCache().set(key, value);
    }
  } catch (err) {
    logger.error(`❌ Erreur écriture cache (${key}):`);
    logger.error(err instanceof Error ? err.message : String(err));
  }
}

export function cacheDel(key: string): void {
  try {
    getCache().del(key);
  } catch (err) {
    logger.error(`❌ Erreur suppression cache (${key}):`);
    logger.error(err instanceof Error ? err.message : String(err));
  }
}

export function cacheHas(key: string): boolean {
  try {
    return getCache().has(key);
  } catch {
    return false;
  }
}

export function cacheGetOrSet < T > (key: string, factory: () => T, ttl ? : number): T {
  const cached = cacheGet < T > (key);
  if (cached !== undefined) {
    return cached;
  }
  const value = factory();
  cacheSet(key, value, ttl);
  return value;
}

export function cacheFlush(): void {
  try {
    getCache().flushAll();
  } catch (err) {
    logger.error('❌ Erreur vidage cache:');
    logger.error(err instanceof Error ? err.message : String(err));
  }
}

export function cacheStats(): { keys: number;hits: number;misses: number } {
  try {
    const c = getCache();
    return {
      keys: c.keys().length,
      hits: c.getStats().hits,
      misses: c.getStats().misses,
    };
  } catch {
    return { keys: 0, hits: 0, misses: 0 };
  }
}