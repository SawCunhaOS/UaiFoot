import type { GameClient } from './GameClient';
import {
  GameClientError,
  parseJsonContract,
  type AppInfo,
  type AppSettings,
  type GameClientErrorCode,
  type NewGameRequest,
  type SaveSlotMeta,
  type UserCommand,
  type ViewKey,
  type ViewMap,
} from './types';

export type WorkerMethod =
  | 'app_info_json'
  | 'view_json'
  | 'new_game_json'
  | 'send_command_json'
  | 'saves_list_json'
  | 'saves_save'
  | 'saves_load'
  | 'saves_delete'
  | 'saves_export_bytes'
  | 'saves_import_bytes'
  | 'settings_get_json'
  | 'settings_set_json';

export interface WorkerRequest {
  id: number;
  method: WorkerMethod;
  payload?: string;
}

export type WorkerResponse =
  | { id: number; ok: true; payload?: string; bytes?: Uint8Array }
  | { id: number; ok: false; code: GameClientErrorCode; message: string; logs?: string[] };

export interface WorkerLike {
  postMessage(message: WorkerRequest): void;
  addEventListener(type: 'message', listener: (ev: MessageEvent<WorkerResponse>) => void): void;
  addEventListener(type: 'error', listener: (ev: ErrorEvent) => void): void;
  addEventListener(type: 'messageerror', listener: (ev: MessageEvent) => void): void;
}

interface PendingCall {
  resolve: (value: { payload?: string; bytes?: Uint8Array }) => void;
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
        entry.resolve({
          ...(msg.payload !== undefined ? { payload: msg.payload } : {}),
          ...(msg.bytes !== undefined ? { bytes: msg.bytes } : {}),
        });
      } else {
        entry.reject(new GameClientError(msg.code, msg.message, msg.logs ?? []));
      }
    });
    this.worker.addEventListener('error', (ev) => {
      this.rejectAllPending(
        new GameClientError('transport', ev.message || 'Falha inesperada no Web Worker'),
      );
    });
    this.worker.addEventListener('messageerror', () => {
      this.rejectAllPending(
        new GameClientError(
          'serialization',
          'Falha ao desserializar mensagem recebida do Web Worker',
        ),
      );
    });
  }

  private rejectAllPending(err: GameClientError): void {
    for (const [, entry] of this.pending) {
      entry.reject(err);
    }
    this.pending.clear();
  }

  private call(
    method: WorkerMethod,
    payload?: string,
  ): Promise<{ payload?: string; bytes?: Uint8Array }> {
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      const req: WorkerRequest = payload !== undefined ? { id, method, payload } : { id, method };
      try {
        this.worker.postMessage(req);
      } catch (err) {
        this.pending.delete(id);
        const message = err instanceof Error ? err.message : String(err);
        reject(new GameClientError('transport', message));
      }
    });
  }

  private async callJson(method: WorkerMethod, payload?: string): Promise<string> {
    const res = await this.call(method, payload);
    if (typeof res.payload !== 'string') {
      throw new GameClientError(
        'invalid_response',
        `Resposta sem payload JSON para o metodo ${method}`,
      );
    }
    return res.payload;
  }

  readonly jogo = {
    appInfoRaw: async (): Promise<string> => this.callJson('app_info_json'),
    appInfo: async (): Promise<AppInfo> =>
      parseJsonContract<AppInfo>(await this.callJson('app_info_json')),
    newGame: async (cfg: NewGameRequest): Promise<void> => {
      await this.call('new_game_json', JSON.stringify(cfg));
    },
    send: async (cmd: UserCommand): Promise<void> => {
      await this.call('send_command_json', JSON.stringify(cmd));
    },
    viewRaw: async (key: ViewKey): Promise<string> =>
      this.callJson('view_json', JSON.stringify(key)),
    view: async <K extends ViewKey>(key: K): Promise<ViewMap[K]> =>
      parseJsonContract<ViewMap[K]>(await this.callJson('view_json', JSON.stringify(key))),
  };

  readonly saves = {
    list: async (): Promise<SaveSlotMeta[]> =>
      parseJsonContract<SaveSlotMeta[]>(await this.callJson('saves_list_json')),
    save: async (name: string): Promise<SaveSlotMeta> =>
      parseJsonContract<SaveSlotMeta>(await this.callJson('saves_save', name)),
    load: async (id: string): Promise<void> => {
      await this.call('saves_load', id);
    },
    delete: async (id: string): Promise<void> => {
      await this.call('saves_delete', id);
    },
    exportSave: async (_id: string): Promise<string | null> => {
      throw new GameClientError(
        'engine',
        'Exportacao no navegador disponivel na Story 6.13',
      );
    },
    importSave: async (): Promise<SaveSlotMeta | null> => {
      throw new GameClientError(
        'engine',
        'Importacao de save no navegador disponivel a partir da Story 6.13',
      );
    },
    exportBytes: async (id: string): Promise<Uint8Array> => {
      const res = await this.call('saves_export_bytes', id);
      if (!(res.bytes instanceof Uint8Array)) {
        throw new GameClientError(
          'invalid_response',
          'Resposta binaria invalida ao exportar save pelo Web Worker',
        );
      }
      return res.bytes;
    },
  };

  readonly settings = {
    get: async (): Promise<AppSettings> =>
      parseJsonContract<AppSettings>(await this.callJson('settings_get_json')),
    set: async (next: AppSettings): Promise<void> => {
      await this.call('settings_set_json', JSON.stringify(next));
    },
  };
}
