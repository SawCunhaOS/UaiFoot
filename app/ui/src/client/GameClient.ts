import { createContext, useContext } from 'react';
import {
  FATAL_ERROR_EVENT,
  toHandledError,
  type AdvanceStepDto,
  type AppHandledError,
  type AppInfo,
  type AppSettings,
  type BugReportResult,
  type CalendarRequest,
  type CalendarView,
  type EntitySummary,
  type GlobalSettings,
  type GlobalSettingsPatch,
  type MatchStepOutcomeDto,
  type MatchStepUntilDto,
  type NewGamePreview,
  type NewGameRequest,
  type PlayerDrawerView,
  type SaveSlotMeta,
  type SettingsCapabilities,
  type UserCommand,
  type ViewKey,
  type ViewMap,
  type WebSaveStatus,
} from './types';
import { TauriClient } from './TauriClient';
import { WorkerClient } from './WorkerClient';

export { FATAL_ERROR_EVENT, toHandledError, type AppHandledError, type BugReportResult };

export interface GameClient {
  readonly jogo: {
    appInfo(): Promise<AppInfo>;
    appInfoRaw(): Promise<string>;
    newGame(cfg: NewGameRequest): Promise<void>;
    previewNewGame?(cfg: NewGameRequest): Promise<NewGamePreview>;
    send(cmd: UserCommand): Promise<void>;
    /** Roda um dia (`engine::run_until`) fora da thread de UI; o laco e o cancelamento ficam no chamador. */
    advanceStep?(): Promise<AdvanceStepDto>;
    /** Um passo da rodada ao vivo; o relogio fica no chamador. */
    matchStep?(until: MatchStepUntilDto): Promise<MatchStepOutcomeDto>;
    /** Grava o autosave sem tocar na UI; a falha vira rejeicao. */
    autosave?(): Promise<void>;
    view<K extends ViewKey>(key: K): Promise<ViewMap[K]>;
    viewRaw(key: ViewKey): Promise<string>;
    /** A grade de um mes; `view('calendar')` e o mes corrente do meu clube. */
    calendar(request: CalendarRequest): Promise<CalendarView>;
    /** A ficha de um atleta; id desconhecido rejeita. */
    player(playerId: number): Promise<PlayerDrawerView>;
    resolveClub?(id: string): Promise<EntitySummary | null>;
    resolveCompetition?(id: string): Promise<EntitySummary | null>;
  };
  readonly saves: {
    list(): Promise<SaveSlotMeta[]>;
    save(name: string): Promise<SaveSlotMeta>;
    load(id: string): Promise<void>;
    delete(id: string): Promise<void>;
    exportSave(id: string): Promise<string | null>;
    importSave(): Promise<SaveSlotMeta | null>;
    exportBytes(id: string): Promise<Uint8Array>;
    storageStatus?(): Promise<WebSaveStatus>;
  };
  readonly settings: {
    readonly capabilities?: SettingsCapabilities;
    get(): Promise<AppSettings>;
    set(next: AppSettings): Promise<void>;
    update?(patch: GlobalSettingsPatch): Promise<GlobalSettings>;
  };
  readonly bugReport?: {
    generate(extraLogs?: readonly string[]): Promise<BugReportResult>;
  };
  readonly recover?: () => Promise<void>;
}

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export function createGameClient(): GameClient {
  if (isTauriRuntime()) {
    return new TauriClient();
  }
  return new WorkerClient();
}

export const GameClientContext = createContext<GameClient | null>(null);

export function useGameClient(): GameClient {
  const client = useContext(GameClientContext);
  if (!client) {
    throw new Error('useGameClient precisa ser usado dentro de GameClientContext.Provider');
  }
  return client;
}
