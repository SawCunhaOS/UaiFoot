/**
 * Re-exporta os DTOs canonicos gerados por `uaifoot bindings` (`specta`) em
 * `src/bindings.ts` e define os utilitarios de erro e parsing do transporte.
 */

export type {
  AboutView,
  AdvanceStepDto,
  AdvanceStopDto,
  AdvanceTransitionDto,
  AtributosTecnicoDto,
  CoachDraftDto,
  DismissalView,
  NewGameOptionsDto,
  PackCompetitionDto,
  PlayerSectorDto,
  AttributeGroupDto,
  PlayerDrawerView,
  PotentialBandDto,
  LiveCommandDto,
  LiveIncidentDto,
  LiveInjuryDto,
  LivePlayerDto,
  LiveTeamDto,
  TeamTalkDto,
  LiveMatchSummaryDto,
  LiveSideDto,
  MatchEventDto,
  MatchLiveDto,
  MatchPhaseDto,
  MatchStatsDto,
  MatchStepOutcomeDto,
  MatchStepUntilDto,
  MatchTeamStatsDto,
  VarCallDto,
  VarReviewDto,
  BlockReasonDto,
  PreMatchClubDto,
  PreMatchDto,
  GridCellDto,
  LineupSwapDto,
  PlayStyleDto,
  PostureDto,
  RoleDto,
  StanceDto,
  TacticChangeDto,
  TacticsBoardView,
  TacticsPanelDto,
  TacticsPlayerDto,
  SquadPlayerDto,
  SquadStatusDto,
  SquadView,
  PrevisaoReputacao,
  AppInfo,
  AppSettings,
  CalendarDayEntry,
  CalendarMatchDto,
  CalendarRequest,
  CalendarScope,
  CalendarView,
  CommitmentKind,
  UpcomingCommitment,
  CareerSummaryView,
  ClubOfferDto,
  Escudo,
  EscudoCores,
  FixedSaveOptionsDto,
  FreeModeClubDto,
  HomeClubDto,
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
  SeasonAwardPlayerDto,
  SeasonBoardEvaluationDto,
  SeasonCompetitionSummaryDto,
  SeasonEndView,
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

/** Evento disparado em `globalThis` quando ocorre panico fatal no Web Worker. */
export const FATAL_ERROR_EVENT = 'uaifoot:fatal-error';

export type GameClientErrorCode = 'transport' | 'engine' | 'serialization' | 'panic' | 'invalid_response';

export interface AppHandledError {
  code: string;
  i18nKey: string;
  canExportReport: boolean;
  recoverable: boolean;
  logs?: readonly string[];
}

export interface BugReportResult {
  fileName: string;
  path?: string;
  includedAutosave: boolean;
  includedReplay: boolean;
  includedLogs: boolean;
}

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

export function parseStructuredEngineError(
  raw: string,
): { kind: GameClientErrorCode; message: string } | null {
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
    if (typeof obj.kind !== 'string' || typeof obj.message !== 'string') {
      return null;
    }
    if (
      obj.kind === 'engine' ||
      obj.kind === 'serialization' ||
      obj.kind === 'transport' ||
      obj.kind === 'panic' ||
      obj.kind === 'invalid_response'
    ) {
      return { kind: obj.kind, message: obj.message };
    }
    return null;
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

  toHandledError(): AppHandledError {
    return toHandledError(this);
  }
}

/**
 * Converte qualquer erro do motor, do Web Worker ou do transporte em um erro
 * estruturado com chave i18n (nunca expondo stack traces crus na UI).
 */
export function toHandledError(err: unknown): AppHandledError {
  if (err instanceof GameClientError) {
    const logs = err.logs.length > 0 ? err.logs : undefined;
    if (err.saveError) {
      const saveCode = err.saveError.code;
      const i18nKey =
        saveCode === 'io_error'
          ? 'common:errors.ioError'
          : saveCode === 'quota_exceeded'
            ? 'common:saves.errors.quotaExceeded'
            : saveCode === 'incompatible_version'
              ? 'common:saves.errors.incompatibleVersionGeneric'
              : 'common:errors.engineError';
      return {
        code: saveCode,
        i18nKey,
        canExportReport: true,
        recoverable: true,
        ...(logs ? { logs } : {}),
      };
    }

    switch (err.code) {
      case 'panic':
        return {
          code: 'worker_panic',
          i18nKey: 'common:errors.workerPanic',
          canExportReport: true,
          recoverable: true,
          ...(logs ? { logs } : {}),
        };
      case 'engine':
        return {
          code: 'engine_error',
          i18nKey: 'common:errors.engineError',
          canExportReport: true,
          recoverable: true,
          ...(logs ? { logs } : {}),
        };
      case 'serialization':
      case 'invalid_response':
        return {
          code: 'serialization_error',
          i18nKey: 'common:errors.serializationError',
          canExportReport: true,
          recoverable: true,
          ...(logs ? { logs } : {}),
        };
      case 'transport':
        return {
          code: 'transport_error',
          i18nKey: 'common:errors.transportError',
          canExportReport: true,
          recoverable: true,
          ...(logs ? { logs } : {}),
        };
    }
  }

  return {
    code: 'unexpected_error',
    i18nKey: 'common:errors.unexpected',
    canExportReport: true,
    recoverable: true,
  };
}

export function parseJsonContract<T>(raw: string): T {
  try {
    return JSON.parse(raw) as T;
  } catch (err) {
    const detail = err instanceof Error ? err.message : String(err);
    throw new GameClientError('invalid_response', `JSON invalido devolvido pelo motor: ${detail}`);
  }
}
