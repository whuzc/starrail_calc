// Tauri invoke wrapper — with proper async initialization
import type { DataIndex, CalculateParams, CalculationResult, BalanceParams, BalanceResult } from './types';
import fallbackData from './fallback-data.json';

let invokeReady: Promise<void> | null = null;
let invokeFn: ((cmd: string, args?: Record<string, unknown>) => Promise<unknown>) | null = null;

// Initialize Tauri invoke (runs once)
function initInvoke(): Promise<void> {
  if (invokeReady) return invokeReady;

  invokeReady = (async () => {
    try {
      const mod = await import('@tauri-apps/api/core');
      invokeFn = mod.invoke;
      console.log('[api] Tauri invoke loaded');
    } catch {
      console.log('[api] Tauri not available, using mock data');
    }
  })();

  return invokeReady;
}

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const tauriWindow = window as typeof window & { __TAURI_INTERNALS__?: unknown };
  if (!tauriWindow.__TAURI_INTERNALS__) {
    throw new Error('desktop runtime unavailable');
  }
  await initInvoke();
  if (invokeFn) {
    // Timeout after 5 seconds — fall back to mock data
    const result = await Promise.race([
      invokeFn(cmd, args) as Promise<T>,
      new Promise<never>((_, reject) => setTimeout(() => reject(new Error('timeout')), 5000)),
    ]);
    return result;
  }
  throw new Error('Tauri not available');
}

/** Load all static game data */
export async function loadAllData(): Promise<DataIndex> {
  try {
    return await invoke<DataIndex>('get_all_data');
  } catch (e) {
    console.info('[api] Using Rust-generated preview data:', e);
    return fallbackData as DataIndex;
  }
}

/** Full damage calculation */
export async function calculateDamage(params: CalculateParams): Promise<CalculationResult> {
  return invoke<CalculationResult>('calculate_damage', { params });
}

/** Substat balancing */
export async function balanceSubstats(params: BalanceParams): Promise<BalanceResult> {
  return invoke<BalanceResult>('balance_substats', { params });
}

export function isDesktopRuntime(): boolean {
  return Boolean((window as typeof window & { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__);
}
