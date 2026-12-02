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
