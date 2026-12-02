import type { GameClient } from './GameClient';
import {
  GameClientError,
  normalizeGlobalSettings,
  parseJsonContract,
  parseStructuredSaveError,
  type AppInfo,
  type AppSettings,
  type GameClientErrorCode,
  type GlobalSettings,
  type GlobalSettingsPatch,
  type NewGamePreview,
  type NewGameRequest,
  type SaveSlotMeta,
  type SettingsCapabilities,
  type UserCommand,
  type ViewKey,
  type ViewMap,
  type WebSaveStatus,
} from './types';

export type WorkerMethod =
  | 'app_info_json'
  | 'view_json'
  | 'new_game_json'
  | 'preview_new_game_json'
  | 'send_command_json'
  | 'saves_list_json'
  | 'saves_save'
  | 'saves_load'
  | 'saves_delete'
  | 'saves_export_bytes'
  | 'saves_import_bytes'
  | 'saves_status_json'
  | 'settings_get_json'
  | 'settings_set_json';

export interface WorkerRequest {
  id: number;
  method: WorkerMethod;
  payload?: string;
  bytes?: Uint8Array;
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

export interface PickedSaveFile {
  name: string;
  bytes: Uint8Array;
}

export interface WorkerClientOptions {
  workerFactory?: () => WorkerLike;
  requestPersist?: () => Promise<boolean>;
  downloadFile?: (fileName: string, bytes: Uint8Array) => void | Promise<void>;
  pickImportFile?: () => Promise<PickedSaveFile | null>;
}

interface PendingCall {
  resolve: (value: { payload?: string; bytes?: Uint8Array }) => void;
  reject: (reason: GameClientError) => void;
}

const MAX_SAVE_BYTES = 256 * 1024 * 1024;

function createDefaultWorker(): WorkerLike {
  return new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' });
}

async function defaultRequestPersist(): Promise<boolean> {
  if (
    typeof navigator === 'undefined' ||
    !navigator.storage ||
    typeof navigator.storage.persist !== 'function'
  ) {
    return false;
  }
  try {
    return await navigator.storage.persist();
  } catch {
    return false;
  }
}

function defaultDownloadFile(fileName: string, bytes: Uint8Array): void {
  if (typeof document === 'undefined' || typeof URL === 'undefined') {
    return;
  }
  const copy = new Uint8Array(bytes.byteLength);
  copy.set(bytes);
  const blob = new Blob([copy], { type: 'application/octet-stream' });
  const objectUrl = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = objectUrl;
  anchor.download = fileName;
  anchor.rel = 'noopener';
  anchor.style.display = 'none';
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => {
    URL.revokeObjectURL(objectUrl);
  }, 60_000);
}

function stripSaveExtension(fileName: string): string {
  return fileName.replace(/\.uaifoot$/i, '').trim();
}

function defaultPickImportFile(): Promise<PickedSaveFile | null> {
  if (typeof document === 'undefined') {
    return Promise.resolve(null);
  }
  return new Promise<PickedSaveFile | null>((resolve, reject) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.uaifoot,application/octet-stream';
    input.style.display = 'none';

    let settled = false;
    let focusTimer: number | null = null;
    const onWindowFocus = () => {
      if (settled || focusTimer !== null) return;
      focusTimer = window.setTimeout(() => {
        focusTimer = null;
        if (settled) return;
        if (!input.files || input.files.length === 0) {
          settled = true;
          cleanup();
          resolve(null);
        }
      }, 300);
    };

    const cleanup = () => {
      if (focusTimer !== null) {
        window.clearTimeout(focusTimer);
        focusTimer = null;
      }
      window.removeEventListener('focus', onWindowFocus);
      input.remove();
    };

    input.addEventListener('change', () => {
      if (settled) return;
      settled = true;
      const file = input.files?.[0] ?? null;
      cleanup();
      if (!file) {
        resolve(null);
        return;
      }
      if (file.size > MAX_SAVE_BYTES) {
        const message = `Arquivo .uaifoot excede o limite de ${MAX_SAVE_BYTES} bytes`;
        reject(
          new GameClientError('engine', message, [], {
            code: 'limit_exceeded',
            message,
          }),
        );
        return;
      }
      void file
        .arrayBuffer()
        .then((buf) => {
          resolve({
            name: stripSaveExtension(file.name),
            bytes: new Uint8Array(buf),
          });
        })
        .catch((err: unknown) => {
          reject(err instanceof Error ? err : new Error(String(err)));
        });
    });

    input.addEventListener('cancel', () => {
      if (settled) return;
      settled = true;
      cleanup();
      resolve(null);
    });

    window.addEventListener('focus', onWindowFocus);
    document.body.appendChild(input);
    input.click();
  });
}

export class WorkerClient implements GameClient {
  private readonly worker: WorkerLike;
  private readonly requestPersistFn: () => Promise<boolean>;
  private readonly downloadFileFn: (fileName: string, bytes: Uint8Array) => void | Promise<void>;
  private readonly pickImportFileFn: () => Promise<PickedSaveFile | null>;
  private persistPromise: Promise<boolean> | null = null;
  private nextId = 1;
  private readonly pending = new Map<number, PendingCall>();

  constructor(workerFactoryOrOptions?: (() => WorkerLike) | WorkerClientOptions) {
    const opts: WorkerClientOptions =
      typeof workerFactoryOrOptions === 'function'
        ? { workerFactory: workerFactoryOrOptions }
        : (workerFactoryOrOptions ?? {});
    const factory = opts.workerFactory ?? createDefaultWorker;
    this.requestPersistFn = opts.requestPersist ?? defaultRequestPersist;
    this.downloadFileFn = opts.downloadFile ?? defaultDownloadFile;
    this.pickImportFileFn = opts.pickImportFile ?? defaultPickImportFile;

    this.worker = factory();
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
        const saveError = parseStructuredSaveError(msg.message);
        entry.reject(
          new GameClientError(
            msg.code,
            saveError ? saveError.message : msg.message,
            msg.logs ?? [],
            saveError ?? undefined,
          ),
        );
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
    bytes?: Uint8Array,
  ): Promise<{ payload?: string; bytes?: Uint8Array }> {
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      const req: WorkerRequest = {
        id,
        method,
        ...(payload !== undefined ? { payload } : {}),
        ...(bytes !== undefined ? { bytes } : {}),
      };
      try {
        this.worker.postMessage(req);
      } catch (err) {
        this.pending.delete(id);
        const message = err instanceof Error ? err.message : String(err);
        reject(new GameClientError('transport', message));
      }
    });
  }

  private async callJson(
    method: WorkerMethod,
    payload?: string,
    bytes?: Uint8Array,
  ): Promise<string> {
    const res = await this.call(method, payload, bytes);
    if (typeof res.payload !== 'string') {
      throw new GameClientError(
        'invalid_response',
        `Resposta sem payload JSON para o metodo ${method}`,
      );
    }
    return res.payload;
  }

  private ensurePersistenceRequested(): Promise<boolean> {
    if (!this.persistPromise) {
      this.persistPromise = this.requestPersistFn().catch(() => false);
    }
    return this.persistPromise;
  }

  readonly jogo = {
    appInfoRaw: async (): Promise<string> => this.callJson('app_info_json'),
    appInfo: async (): Promise<AppInfo> =>
      parseJsonContract<AppInfo>(await this.callJson('app_info_json')),
    newGame: async (cfg: NewGameRequest): Promise<void> => {
      await this.call('new_game_json', JSON.stringify(cfg));
    },
    previewNewGame: async (cfg: NewGameRequest): Promise<NewGamePreview> =>
      parseJsonContract<NewGamePreview>(
        await this.callJson('preview_new_game_json', JSON.stringify(cfg)),
      ),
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
    exportSave: async (id: string): Promise<string | null> => {
      const bytes = await this.saves.exportBytes(id);
      const fileName = `${id}.uaifoot`;
      await this.downloadFileFn(fileName, bytes);
      return fileName;
    },
    importSave: async (): Promise<SaveSlotMeta | null> => {
      const picked = await this.pickImportFileFn();
      if (!picked) {
        return null;
      }
      const raw = await this.callJson('saves_import_bytes', picked.name, picked.bytes);
      return parseJsonContract<SaveSlotMeta>(raw);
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
    storageStatus: async (): Promise<WebSaveStatus> => {
      const [persisted, lockRaw] = await Promise.all([
        this.ensurePersistenceRequested(),
        this.callJson('saves_status_json'),
      ]);
      const lockInfo = parseJsonContract<{ lockHeldByOtherTab: boolean; lockedSlotId?: string }>(
        lockRaw,
      );
      return {
        persisted,
        lockHeldByOtherTab: Boolean(lockInfo.lockHeldByOtherTab),
        ...(lockInfo.lockedSlotId ? { lockedSlotId: lockInfo.lockedSlotId } : {}),
      };
    },
  };

  readonly settings = {
    capabilities: {
      supportsThreads: false,
      supportsCustomSavesDir: false,
    } satisfies SettingsCapabilities,
    get: async (): Promise<AppSettings> =>
      parseJsonContract<AppSettings>(await this.callJson('settings_get_json')),
    set: async (next: AppSettings): Promise<void> => {
      await this.call('settings_set_json', JSON.stringify(next));
    },
    update: async (patch: GlobalSettingsPatch): Promise<GlobalSettings> => {
      const current = normalizeGlobalSettings(
        await this.settings.get(),
        this.settings.capabilities,
      );
      const merged = normalizeGlobalSettings(
        {
          ...current,
          ...patch,
        },
        this.settings.capabilities,
      );
      await this.settings.set(merged);
      return merged;
    },
  };
}
