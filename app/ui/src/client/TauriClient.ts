import { invoke } from '@tauri-apps/api/core';
import type { GameClient } from './GameClient';
import {
  GameClientError,
  parseJsonContract,
  type AppInfo,
  type AppSettings,
  type SaveSlotMeta,
} from './types';

export type TauriInvokeFn = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

export class TauriClient implements GameClient {
  private readonly invokeFn: TauriInvokeFn;

  constructor(invokeFn: TauriInvokeFn = invoke) {
    this.invokeFn = invokeFn;
  }

  private async callJson(cmd: string, args?: Record<string, unknown>): Promise<string> {
    try {
      return await this.invokeFn<string>(cmd, args);
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err);
      throw new GameClientError('transport', message);
    }
  }

  readonly jogo = {
    appInfoRaw: async (): Promise<string> => this.callJson('app_info_json'),
    appInfo: async (): Promise<AppInfo> => parseJsonContract<AppInfo>(await this.callJson('app_info_json')),
  };

  readonly saves = {
    list: async (): Promise<SaveSlotMeta[]> =>
      parseJsonContract<SaveSlotMeta[]>(await this.callJson('saves_list_json')),
  };

  readonly settings = {
    get: async (): Promise<AppSettings> =>
      parseJsonContract<AppSettings>(await this.callJson('settings_get_json')),
  };
}
