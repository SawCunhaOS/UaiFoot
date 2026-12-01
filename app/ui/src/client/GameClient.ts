import { createContext, useContext } from 'react';
import type { AppInfo, AppSettings, EntitySummary, SaveSlotMeta } from './types';
import { TauriClient } from './TauriClient';
import { WorkerClient } from './WorkerClient';

export interface GameClient {
  readonly jogo: {
    appInfo(): Promise<AppInfo>;
    appInfoRaw(): Promise<string>;
    resolveClub?(id: string): Promise<EntitySummary | null>;
    resolveCompetition?(id: string): Promise<EntitySummary | null>;
  };
  readonly saves: {
    list(): Promise<SaveSlotMeta[]>;
  };
  readonly settings: {
    get(): Promise<AppSettings>;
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
