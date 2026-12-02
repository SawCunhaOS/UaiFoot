import { invoke } from '@tauri-apps/api/core';
import type { GameClient } from './GameClient';
import {
  GameClientError,
  parseJsonContract,
  type AppInfo,
  type AppSettings,
  type NewGameRequest,
  type SaveSlotMeta,
  type UserCommand,
  type ViewKey,
  type ViewMap,
} from './types';

export type TauriInvokeFn = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

export class TauriClient implements GameClient {
  private readonly invokeFn: TauriInvokeFn;

  constructor(invokeFn: TauriInvokeFn = invoke) {
    this.invokeFn = invokeFn;
  }

  private async call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
    try {
      return await this.invokeFn<T>(cmd, args);
    } catch (err) {
      if (err instanceof GameClientError) {
        throw err;
      }
      const message = err instanceof Error ? err.message : String(err);
      throw new GameClientError('transport', message);
    }
  }

  readonly jogo = {
    appInfoRaw: async (): Promise<string> => this.call<string>('app_info_json'),
    appInfo: async (): Promise<AppInfo> =>
      parseJsonContract<AppInfo>(await this.call<string>('app_info_json')),
    newGame: async (cfg: NewGameRequest): Promise<void> => {
      await this.call<void>('new_game_json', { reqJson: JSON.stringify(cfg) });
    },
    send: async (cmd: UserCommand): Promise<void> => {
      await this.call<void>('send_command_json', { cmdJson: JSON.stringify(cmd) });
    },
    viewRaw: async (key: ViewKey): Promise<string> => this.call<string>('view_json', { key }),
    view: async <K extends ViewKey>(key: K): Promise<ViewMap[K]> =>
      parseJsonContract<ViewMap[K]>(await this.call<string>('view_json', { key })),
  };

  readonly saves = {
    list: async (): Promise<SaveSlotMeta[]> =>
      parseJsonContract<SaveSlotMeta[]>(await this.call<string>('saves_list_json')),
    load: async (id: string): Promise<void> => {
      await this.call<void>('saves_load', { id });
    },
    exportBytes: async (id: string): Promise<Uint8Array> => {
      const raw = await this.call<unknown>('saves_export_bytes', { id });
      if (raw instanceof Uint8Array) {
        return raw;
      }
      if (Array.isArray(raw)) {
        return new Uint8Array(raw);
      }
      throw new GameClientError(
        'invalid_response',
        'Resposta binaria invalida ao exportar save pelo host desktop',
      );
    },
  };

  readonly settings = {
    get: async (): Promise<AppSettings> =>
      parseJsonContract<AppSettings>(await this.call<string>('settings_get_json')),
    set: async (next: AppSettings): Promise<void> => {
      await this.call<void>('settings_set_json', { nextJson: JSON.stringify(next) });
    },
  };
}
