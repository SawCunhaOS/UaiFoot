import type { GameClient } from './GameClient';
import {
  GameClientError,
  parseJsonContract,
  type AppInfo,
  type AppSettings,
  type GameClientErrorCode,
  type SaveSlotMeta,
} from './types';

export interface WorkerRequest {
  id: number;
  method: 'app_info_json' | 'saves_list_json' | 'settings_get_json';
}

export type WorkerResponse =
  | { id: number; ok: true; payload: string }
  | { id: number; ok: false; code: GameClientErrorCode; message: string; logs?: string[] };

export interface WorkerLike {
  postMessage(message: WorkerRequest): void;
  addEventListener(type: 'message', listener: (ev: MessageEvent<WorkerResponse>) => void): void;
  addEventListener(type: 'error', listener: (ev: ErrorEvent) => void): void;
}

interface PendingCall {
  resolve: (value: string) => void;
  reject: (reason: GameClientError) => void;
}

function createDefaultWorker(): WorkerLike {
  return new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' });
}

export class WorkerClient implements GameClient {
  private readonly worker: WorkerLike;
  private nextId = 1;
  private readonly pending = new Map<number, PendingCall>();

  constructor(workerFactory: () => WorkerLike = createDefaultWorker) {
    this.worker = workerFactory();
    this.worker.addEventListener('message', (ev) => {
      const msg = ev.data;
      const entry = this.pending.get(msg.id);
      if (!entry) return;
      this.pending.delete(msg.id);
      if (msg.ok) {
        entry.resolve(msg.payload);
      } else {
        entry.reject(new GameClientError(msg.code, msg.message, msg.logs ?? []));
      }
    });
    this.worker.addEventListener('error', (ev) => {
      const err = new GameClientError('transport', ev.message || 'Falha inesperada no Web Worker');
      for (const [, entry] of this.pending) {
        entry.reject(err);
      }
      this.pending.clear();
    });
  }

  private callJson(method: WorkerRequest['method']): Promise<string> {
    const id = this.nextId++;
    return new Promise<string>((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.worker.postMessage({ id, method });
    });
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
