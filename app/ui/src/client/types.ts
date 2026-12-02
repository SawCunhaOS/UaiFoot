/**
 * Re-exporta os DTOs canonicos gerados por `uaifoot bindings` (`specta`) em
 * `src/bindings.ts` e define os utilitarios de erro e parsing do transporte.
 */

export type {
  AboutView,
  AppInfo,
  AppSettings,
  CalendarSummaryView,
  CareerSummaryView,
  Escudo,
  EscudoCores,
  HomeView,
  HostPlatform,
  InboxSummaryView,
  ModoJogoDto,
  MoneyCents,
  NewGameRequest,
  PadraoVisual,
  SaveSlotMeta,
  SaveSlotStatus,
  ThemePreference,
  UserCommandDto,
  UserCommandDto as UserCommand,
  ViewKey,
  ViewMap,
} from '@/bindings';

export interface EntitySummary {
  id: string;
  name: string;
  subtitle?: string;
}

export type GameClientErrorCode = 'transport' | 'engine' | 'serialization' | 'panic' | 'invalid_response';

export type SaveErrorCode =
  | 'incompatible_version'
  | 'invalid_magic'
  | 'hash_mismatch'
  | 'truncated'
  | 'limit_exceeded'
  | 'corrupted'
  | 'not_found'
  | 'invalid_slot'
  | 'io_error'
  | 'quota_exceeded'
  | 'save_locked'
  | 'internal';

export interface StructuredSaveError {
  code: SaveErrorCode;
  message: string;
  foundVersion?: number;
  expectedVersion?: number;
}

export interface WebSaveStatus {
  persisted: boolean;
  lockHeldByOtherTab: boolean;
  lockedSlotId?: string;
}

const KNOWN_SAVE_ERROR_CODES = new Set<string>([
  'incompatible_version',
  'invalid_magic',
  'hash_mismatch',
  'truncated',
  'limit_exceeded',
  'corrupted',
  'not_found',
  'invalid_slot',
  'io_error',
  'quota_exceeded',
  'save_locked',
  'internal',
]);

export function parseStructuredSaveError(raw: string): StructuredSaveError | null {
  const trimmed = raw.trim();
  if (!trimmed.startsWith('{') || !trimmed.endsWith('}')) {
    return null;
  }
  try {
    const parsed: unknown = JSON.parse(trimmed);
    if (!parsed || typeof parsed !== 'object') {
      return null;
    }
    const obj = parsed as Record<string, unknown>;
    if (
      typeof obj.code !== 'string' ||
      !KNOWN_SAVE_ERROR_CODES.has(obj.code) ||
      typeof obj.message !== 'string'
    ) {
      return null;
    }
    return {
      code: obj.code as SaveErrorCode,
      message: obj.message,
      ...(typeof obj.foundVersion === 'number' ? { foundVersion: obj.foundVersion } : {}),
      ...(typeof obj.expectedVersion === 'number'
        ? { expectedVersion: obj.expectedVersion }
        : {}),
    };
  } catch {
    return null;
  }
}

export class GameClientError extends Error {
  readonly code: GameClientErrorCode;
  readonly logs: readonly string[];
  readonly saveError?: StructuredSaveError;

  constructor(
    code: GameClientErrorCode,
    message: string,
    logs: readonly string[] = [],
    saveError?: StructuredSaveError,
  ) {
    super(message);
    this.name = 'GameClientError';
    this.code = code;
    this.logs = logs;
    if (saveError) {
      this.saveError = saveError;
    }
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
