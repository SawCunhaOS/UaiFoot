/**
 * Contrato minimo da base do app (sera substituido pelo bindings.ts gerado via
 * specta no fechamento da Story 6.1, apos os DTOs dos Epicos 4 e 5 fecharem).
 */

export type HostPlatform = 'desktop' | 'web';

export interface AppInfo {
  appVersion: string;
  packId: string | null;
  platform: HostPlatform;
}

export interface SaveSlotMeta {
  id: string;
  name: string;
  updatedAtIso: string;
  packId: string;
}

export interface AppSettings {
  theme: 'dark' | 'light';
  fontScale: number;
}

export interface EntitySummary {
  id: string;
  name: string;
  subtitle?: string;
}

export type GameClientErrorCode = 'transport' | 'engine' | 'serialization' | 'panic' | 'invalid_response';

export class GameClientError extends Error {
  readonly code: GameClientErrorCode;
  readonly logs: readonly string[];

  constructor(code: GameClientErrorCode, message: string, logs: readonly string[] = []) {
    super(message);
    this.name = 'GameClientError';
    this.code = code;
    this.logs = logs;
  }
}

export function parseJsonContract<T>(raw: string): T {
  try {
    return JSON.parse(raw) as T;
  } catch (err) {
    const detail = err instanceof Error ? err.message : String(err);
    throw new GameClientError('invalid_response', `JSON invalido devolvido pelo motor: ${detail}`);
  }
}
