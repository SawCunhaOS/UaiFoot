import { createContext, useContext } from 'react';
import type {
  AppInfo,
  AppSettings,
  EntitySummary,
  GlobalSettings,
  GlobalSettingsPatch,
  NewGamePreview,
  NewGameRequest,
  SaveSlotMeta,
  SettingsCapabilities,
  UserCommand,
  ViewKey,
  ViewMap,
  WebSaveStatus,
} from './types';
import { TauriClient } from './TauriClient';
import { WorkerClient } from './WorkerClient';

export interface GameClient {
  readonly jogo: {
    appInfo(): Promise<AppInfo>;
    appInfoRaw(): Promise<string>;
    newGame(cfg: NewGameRequest): Promise<void>;
    previewNewGame?(cfg: NewGameRequest): Promise<NewGamePreview>;
    send(cmd: UserCommand): Promise<void>;
    view<K extends ViewKey>(key: K): Promise<ViewMap[K]>;
    viewRaw(key: ViewKey): Promise<string>;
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
