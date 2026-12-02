/**
 * Re-exporta os DTOs canonicos gerados por `uaifoot bindings` (`specta`) em
 * `src/bindings.ts` e define os utilitarios de erro e parsing do transporte.
 */

export type {
  AboutView,
  AtributosTecnicoDto,
  CoachDraftDto,
  NewGameOptionsDto,
  PackCompetitionDto,
  PrevisaoReputacao,
  AppInfo,
  AppSettings,
  CalendarSummaryView,
  CareerSummaryView,
  ClubOfferDto,
  Escudo,
  EscudoCores,
  FixedSaveOptionsDto,
  FreeModeClubDto,
  HomeView,
  HostPlatform,
  InboxActionDto,
  InboxItemDto,
  InboxViewDto,
  ModoJogoDto,
  MoneyCents,
  NewGamePreview,
  NewGameRequest,
  OffersView,
  PadraoVisual,
  SaveOptionsDto,
  SaveSlotMeta,
  SaveSlotStatus,
  SettingsView,
  ThemePreference,
  UserCommandDto,
  UserCommandDto as UserCommand,
  VarCompetitionOptionDto,
  ViewKey,
  ViewMap,
} from '@/bindings';

import type { AppSettings, ThemePreference } from '@/bindings';

export type SupportedLanguage = 'pt-BR';
export type LiveSpeedOption = 1 | 2 | 4;

export interface GlobalSettings {
  language: SupportedLanguage;
  theme: ThemePreference;
  fontScale: number;
  liveSpeed: LiveSpeedOption;
  threads?: number;
  savesDir?: string;
}

export interface GlobalSettingsPatch {
  language?: SupportedLanguage;
  theme?: ThemePreference;
  fontScale?: number;
  liveSpeed?: LiveSpeedOption;
  threads?: number | null | undefined;
  savesDir?: string | null | undefined;
}

export interface SettingsCapabilities {
  readonly supportsThreads: boolean;
  readonly supportsCustomSavesDir: boolean;
}

export const DEFAULT_GLOBAL_SETTINGS: GlobalSettings = {
  language: 'pt-BR',
  theme: 'dark',
  fontScale: 1,
  liveSpeed: 1,
};

export function normalizeGlobalSettings(
  raw: AppSettings | GlobalSettingsPatch | null | undefined,
  capabilities?: SettingsCapabilities,
): GlobalSettings {
  const theme: ThemePreference = raw?.theme === 'light' ? 'light' : 'dark';
  const fontScale =
    typeof raw?.fontScale === 'number' && Number.isFinite(raw.fontScale)
      ? raw.fontScale
      : DEFAULT_GLOBAL_SETTINGS.fontScale;
  const liveSpeed: LiveSpeedOption =
    raw?.liveSpeed === 2 || raw?.liveSpeed === 4 ? raw.liveSpeed : 1;
  const result: GlobalSettings = {
    language: 'pt-BR',
    theme,
    fontScale,
    liveSpeed,
  };
  if (
    (!capabilities || capabilities.supportsThreads) &&
    typeof raw?.threads === 'number' &&
    Number.isInteger(raw.threads) &&
    raw.threads >= 1
  ) {
    result.threads = raw.threads;
  }
  if (
    (!capabilities || capabilities.supportsCustomSavesDir) &&
    typeof raw?.savesDir === 'string' &&
    raw.savesDir.trim().length > 0
  ) {
    result.savesDir = raw.savesDir.trim();
  }
  return result;
}

/** Seed `u64` em decimal, sorteada por `crypto.getRandomValues` (nunca `Math.random`). */
export function randomSeed(): string {
  const parts = crypto.getRandomValues(new Uint32Array(2));
  return ((BigInt(parts[0] ?? 0) << 32n) | BigInt(parts[1] ?? 0)).toString();
}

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
