import type { AppSettings, SaveSlotMeta } from './types';

export const IDB_NAME = 'uaifoot-saves';
export const IDB_VERSION = 1;
export const IDB_STORE_SAVES = 'saves';
export const SAVE_LOCK_PREFIX = 'uaifoot:save:';

export const IDB_SETTINGS_NAME = 'uaifoot-settings';
export const IDB_SETTINGS_VERSION = 1;
export const IDB_STORE_SETTINGS = 'settings';
export const GLOBAL_SETTINGS_KEY = 'global';

export interface StoredSaveRecord extends SaveSlotMeta {
  bytes: Uint8Array;
  contentHash?: string;
}

export interface LockManagerLike {
  request<T>(
    name: string,
    options: LockOptions,
    callback: (lock: Lock | null) => Promise<T> | T,
  ): Promise<T>;
  query?: () => Promise<LockManagerSnapshot>;
}

export interface IdbStorageDeps {
  indexedDB?: IDBFactory;
  locks?: LockManagerLike | null;
}

export class SaveLockedError extends Error {
  readonly code = 'save_locked' as const;
  readonly slotId: string;

  constructor(slotId: string) {
    super(`O save "${slotId}" ja esta aberto em outra aba.`);
    this.name = 'SaveLockedError';
    this.slotId = slotId;
  }
}

export class QuotaExceededSaveError extends Error {
  readonly code = 'quota_exceeded' as const;

  constructor(detail?: string) {
    super(
      detail
        ? `Armazenamento do navegador cheio: ${detail}`
        : 'Armazenamento do navegador cheio (QuotaExceededError).',
    );
    this.name = 'QuotaExceededSaveError';
  }
}

export class InvalidSlotIdError extends Error {
  readonly code = 'invalid_slot' as const;
  readonly slotId: string;

  constructor(slotId: string) {
    super(`Identificador de slot invalido: \`${slotId}\``);
    this.name = 'InvalidSlotIdError';
    this.slotId = slotId;
  }
}

export class StorageIoError extends Error {
  readonly code = 'io_error' as const;

  constructor(message: string) {
    super(message);
    this.name = 'StorageIoError';
  }
}

export function saveLockName(slotId: string): string {
  return `${SAVE_LOCK_PREFIX}${slotId}`;
}

export function sanitizeSlotId(rawName: string): string {
  const trimmed = rawName
    .trim()
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase();
  let out = '';
  let lastDash = false;
  for (const ch of trimmed) {
    if ((ch >= 'a' && ch <= 'z') || (ch >= '0' && ch <= '9') || ch === '_') {
      out += ch;
      lastDash = false;
    } else if (!lastDash && out.length > 0) {
      out += '-';
      lastDash = true;
    }
    if (out.length >= 64) {
      break;
    }
  }
  while (out.endsWith('-')) {
    out = out.slice(0, -1);
  }
  return out.length > 0 ? out : 'carreira';
}

export function validateSlotId(id: string): void {
  if (
    id.length === 0 ||
    id.length > 128 ||
    id.startsWith('.') ||
    !/^[A-Za-z0-9_-]+$/.test(id)
  ) {
    throw new InvalidSlotIdError(id);
  }
}

export function isQuotaExceededError(err: unknown): boolean {
  if (!err || typeof err !== 'object') {
    return false;
  }
  const candidate = err as { name?: unknown; code?: unknown };
  return (
    candidate.name === 'QuotaExceededError' ||
    candidate.name === 'NS_ERROR_DOM_QUOTA_REACHED' ||
    candidate.code === 22
  );
}

export function toStructuredStorageError(err: unknown): string | null {
  if (
    err instanceof SaveLockedError ||
    err instanceof QuotaExceededSaveError ||
    err instanceof InvalidSlotIdError ||
    err instanceof StorageIoError
  ) {
    return JSON.stringify({
      code: err.code,
      message: err.message,
    });
  }
  return null;
}

function stripBytes(record: StoredSaveRecord): SaveSlotMeta {
  return {
    id: record.id,
    name: record.name,
    clubName: record.clubName,
    gameDate: record.gameDate,
    appVersion: record.appVersion,
    packId: record.packId,
    formatVersion: record.formatVersion,
    isAutosave: record.isAutosave,
    updatedAtIso: record.updatedAtIso,
    status: record.status,
  };
}

function toUint8Array(value: unknown): Uint8Array {
  if (value instanceof Uint8Array) {
    return value;
  }
  if (value instanceof ArrayBuffer) {
    return new Uint8Array(value);
  }
  if (ArrayBuffer.isView(value)) {
    return new Uint8Array(value.buffer, value.byteOffset, value.byteLength);
  }
  return new Uint8Array(0);
}

export function writeSingleIdbTransaction(
  db: IDBDatabase,
  record: StoredSaveRecord,
): Promise<void> {
  return new Promise<void>((resolve, reject) => {
    let settled = false;
    const fail = (err: unknown) => {
      if (settled) return;
      settled = true;
      if (isQuotaExceededError(err)) {
        const detail = err instanceof Error ? err.message : undefined;
        reject(new QuotaExceededSaveError(detail));
        return;
      }
      reject(err instanceof Error ? err : new Error(String(err)));
    };

    try {
      const tx = db.transaction(IDB_STORE_SAVES, 'readwrite');
      const store = tx.objectStore(IDB_STORE_SAVES);

      tx.oncomplete = () => {
        if (settled) return;
        settled = true;
        resolve();
      };
      tx.onerror = () => {
        fail(tx.error ?? new Error('Falha na transacao de gravacao do IndexedDB'));
      };
      tx.onabort = () => {
        fail(tx.error ?? new Error('Transacao de gravacao abortada no IndexedDB'));
      };

      const req = store.put(record);
      req.onerror = () => {
        fail(req.error ?? tx.error ?? new Error('Falha ao gravar slot no IndexedDB'));
      };
    } catch (err) {
      fail(err);
    }
  });
}

function defaultIndexedDB(): IDBFactory | undefined {
  return typeof self !== 'undefined' && 'indexedDB' in self ? self.indexedDB : undefined;
}

function defaultLocks(): LockManagerLike | undefined {
  if (typeof navigator !== 'undefined' && 'locks' in navigator && navigator.locks) {
    return navigator.locks;
  }
  return undefined;
}

/**
 * Dono unico do `IndexedDB` dentro do Web Worker.
 * Nunca deve ser instanciado na thread principal (`main`).
 */
export class IdbSaveStorage {
  private readonly idbFactory: IDBFactory | undefined;
  private readonly locks: LockManagerLike | undefined;
  private dbPromise: Promise<IDBDatabase> | null = null;
  private readonly heldLocks = new Map<string, () => void>();
  private readonly pendingLocks = new Map<string, Promise<void>>();

  constructor(deps: IdbStorageDeps = {}) {
    this.idbFactory = deps.indexedDB ?? defaultIndexedDB();
    this.locks = deps.locks === null ? undefined : (deps.locks ?? defaultLocks());
  }

  private openDb(): Promise<IDBDatabase> {
    if (this.dbPromise) {
      return this.dbPromise;
    }
    if (!this.idbFactory) {
      return Promise.reject(new StorageIoError('IndexedDB indisponivel neste ambiente'));
    }
    const factory = this.idbFactory;
    this.dbPromise = new Promise<IDBDatabase>((resolve, reject) => {
      let request: IDBOpenDBRequest;
      try {
        request = factory.open(IDB_NAME, IDB_VERSION);
      } catch (err) {
        this.dbPromise = null;
        reject(
          new StorageIoError(
            err instanceof Error ? err.message : 'Falha ao abrir IndexedDB de saves',
          ),
        );
        return;
      }
      request.onupgradeneeded = () => {
        const db = request.result;
        if (!db.objectStoreNames.contains(IDB_STORE_SAVES)) {
          db.createObjectStore(IDB_STORE_SAVES, { keyPath: 'id' });
        }
      };
      request.onsuccess = () => {
        const db = request.result;
        db.onversionchange = () => {
          db.close();
          this.dbPromise = null;
        };
        db.onclose = () => {
          this.dbPromise = null;
        };
        resolve(db);
      };
      request.onerror = () => {
        this.dbPromise = null;
        reject(request.error ?? new StorageIoError('Falha ao abrir IndexedDB de saves'));
      };
      request.onblocked = () => {
        this.dbPromise = null;
        reject(new StorageIoError('Abertura do IndexedDB bloqueada por outra aba'));
      };
    });
    return this.dbPromise;
  }

  /**
   * Adquire e mantem o Web Lock exclusivo do slot enquanto esta aba for dona dele.
   * Deduplica requisicoes simultaneas para o mesmo `slotId` dentro do mesmo Worker.
   * Se outra aba ja detiver o lock, rejeita imediatamente com `SaveLockedError`.
   */
  async acquireSlotLock(slotId: string): Promise<void> {
    validateSlotId(slotId);
    if (this.heldLocks.has(slotId)) {
      return;
    }
    const inFlight = this.pendingLocks.get(slotId);
    if (inFlight) {
      return inFlight;
    }
    if (!this.locks) {
      return;
    }
    const locks = this.locks;
    const lockName = saveLockName(slotId);

    const acquisition = new Promise<void>((resolveAcquired, rejectAcquired) => {
      let settled = false;
      const lockRequest = locks.request(lockName, { ifAvailable: true }, (lock) => {
        if (!lock) {
          if (!settled) {
            settled = true;
            rejectAcquired(new SaveLockedError(slotId));
          }
          return;
        }
        return new Promise<void>((release) => {
          this.heldLocks.set(slotId, () => {
            this.heldLocks.delete(slotId);
            release();
          });
          if (!settled) {
            settled = true;
            resolveAcquired();
          }
        });
      });
      void lockRequest.catch((err: unknown) => {
        if (!settled) {
          settled = true;
          rejectAcquired(err instanceof Error ? err : new Error(String(err)));
        }
      });
    });

    this.pendingLocks.set(slotId, acquisition);
    try {
      await acquisition;
    } finally {
      if (this.pendingLocks.get(slotId) === acquisition) {
        this.pendingLocks.delete(slotId);
      }
    }
  }

  /**
   * Libera eventuais locks de outros slots mantidos por esta mesma aba,
   * mantendo apenas `keepSlotId`.
   */
  releaseOtherLocks(keepSlotId: string): void {
    for (const heldId of [...this.heldLocks.keys()]) {
      if (heldId !== keepSlotId) {
        this.releaseSlotLock(heldId);
      }
    }
  }

  releaseSlotLock(slotId: string): void {
    const release = this.heldLocks.get(slotId);
    if (release) {
      this.heldLocks.delete(slotId);
      release();
    }
  }

  releaseAllLocks(): void {
    for (const release of [...this.heldLocks.values()]) {
      release();
    }
    this.heldLocks.clear();
  }

  getOwnedSlotIds(): string[] {
    return [...this.heldLocks.keys()];
  }

  private async withTransientSlotLock<T>(slotId: string, fn: () => Promise<T>): Promise<T> {
    validateSlotId(slotId);
    if (this.heldLocks.has(slotId) || !this.locks) {
      return fn();
    }
    return this.locks.request(saveLockName(slotId), { ifAvailable: true }, async (lock) => {
      if (!lock) {
        throw new SaveLockedError(slotId);
      }
      return fn();
    });
  }

  async detectOtherTabLock(): Promise<{ lockHeldByOtherTab: boolean; lockedSlotId?: string }> {
    if (!this.locks || typeof this.locks.query !== 'function') {
      return { lockHeldByOtherTab: false };
    }
    try {
      const snapshot = await this.locks.query();
      const held = snapshot.held ?? [];
      for (const info of held) {
        const name = info.name;
        if (!name || !name.startsWith(SAVE_LOCK_PREFIX)) {
          continue;
        }
        const slotId = name.slice(SAVE_LOCK_PREFIX.length);
        if (!this.heldLocks.has(slotId)) {
          return { lockHeldByOtherTab: true, lockedSlotId: slotId };
        }
      }
      return { lockHeldByOtherTab: false };
    } catch {
      return { lockHeldByOtherTab: false };
    }
  }

  async putSlot(
    record: StoredSaveRecord,
    options: { holdOwnership?: boolean } = {},
  ): Promise<SaveSlotMeta> {
    validateSlotId(record.id);
    if (options.holdOwnership) {
      const alreadyOwned = this.heldLocks.has(record.id);
      await this.acquireSlotLock(record.id);
      try {
        const db = await this.openDb();
        await writeSingleIdbTransaction(db, record);
      } catch (err) {
        if (!alreadyOwned) {
          this.releaseSlotLock(record.id);
        }
        throw err;
      }
      this.releaseOtherLocks(record.id);
      return stripBytes(record);
    }

    await this.withTransientSlotLock(record.id, async () => {
      const db = await this.openDb();
      await writeSingleIdbTransaction(db, record);
    });
    return stripBytes(record);
  }

  async getSlot(
    slotId: string,
    options: { holdOwnership?: boolean; releaseOthers?: boolean } = {},
  ): Promise<StoredSaveRecord | null> {
    validateSlotId(slotId);
    const alreadyOwned = this.heldLocks.has(slotId);
    if (options.holdOwnership) {
      await this.acquireSlotLock(slotId);
    }

    let rawRecord: StoredSaveRecord | null;
    try {
      const db = await this.openDb();
      rawRecord = await new Promise<StoredSaveRecord | null>((resolve, reject) => {
        let settled = false;
        const finish = (value: StoredSaveRecord | null) => {
          if (settled) return;
          settled = true;
          resolve(value);
        };
        const fail = (err: unknown) => {
          if (settled) return;
          settled = true;
          reject(err instanceof Error ? err : new Error(String(err)));
        };

        const tx = db.transaction(IDB_STORE_SAVES, 'readonly');
        const store = tx.objectStore(IDB_STORE_SAVES);
        const req = store.get(slotId);
        tx.onerror = () => {
          fail(tx.error ?? new StorageIoError(`Falha na transacao de leitura do slot ${slotId}`));
        };
        tx.onabort = () => {
          fail(tx.error ?? new StorageIoError(`Transacao de leitura do slot ${slotId} abortada`));
        };
        req.onsuccess = () => {
          const result = req.result as StoredSaveRecord | undefined;
          if (!result) {
            finish(null);
            return;
          }
          finish({
            ...result,
            bytes: toUint8Array(result.bytes),
          });
        };
        req.onerror = () => {
          fail(req.error ?? new StorageIoError(`Falha ao ler slot ${slotId} no IndexedDB`));
        };
      });
    } catch (err) {
      if (options.holdOwnership && !alreadyOwned) {
        this.releaseSlotLock(slotId);
      }
      throw err;
    }

    if (!rawRecord) {
      if (options.holdOwnership && !alreadyOwned) {
        this.releaseSlotLock(slotId);
      }
      return null;
    }

    if (options.holdOwnership && options.releaseOthers !== false) {
      this.releaseOtherLocks(slotId);
    }
    return rawRecord;
  }

  async listSlots(): Promise<SaveSlotMeta[]> {
    const db = await this.openDb();
    const records = await new Promise<StoredSaveRecord[]>((resolve, reject) => {
      let settled = false;
      const finish = (value: StoredSaveRecord[]) => {
        if (settled) return;
        settled = true;
        resolve(value);
      };
      const fail = (err: unknown) => {
        if (settled) return;
        settled = true;
        reject(err instanceof Error ? err : new Error(String(err)));
      };

      const tx = db.transaction(IDB_STORE_SAVES, 'readonly');
      const store = tx.objectStore(IDB_STORE_SAVES);
      const req = store.getAll();
      tx.onerror = () => {
        fail(tx.error ?? new StorageIoError('Falha na transacao ao listar saves no IndexedDB'));
      };
      tx.onabort = () => {
        fail(tx.error ?? new StorageIoError('Transacao ao listar saves no IndexedDB abortada'));
      };
      req.onsuccess = () => {
        const result = Array.isArray(req.result) ? (req.result as StoredSaveRecord[]) : [];
        finish(result);
      };
      req.onerror = () => {
        fail(req.error ?? new StorageIoError('Falha ao listar saves no IndexedDB'));
      };
    });

    return records
      .map(stripBytes)
      .sort((a, b) => b.updatedAtIso.localeCompare(a.updatedAtIso) || a.id.localeCompare(b.id));
  }

  async deleteSlot(slotId: string): Promise<void> {
    validateSlotId(slotId);
    await this.withTransientSlotLock(slotId, async () => {
      const db = await this.openDb();
      await new Promise<void>((resolve, reject) => {
        const tx = db.transaction(IDB_STORE_SAVES, 'readwrite');
        const store = tx.objectStore(IDB_STORE_SAVES);
        tx.oncomplete = () => resolve();
        tx.onerror = () => reject(tx.error ?? new Error(`Falha ao excluir slot ${slotId}`));
        tx.onabort = () => reject(tx.error ?? new Error(`Exclusao do slot ${slotId} abortada`));
        store.delete(slotId);
      });
    });
    this.releaseSlotLock(slotId);
  }

  close(): void {
    this.releaseAllLocks();
    if (this.dbPromise) {
      const pending = this.dbPromise;
      this.dbPromise = null;
      void pending.then((db) => db.close()).catch(() => undefined);
    }
  }
}

interface StoredSettingsRecord {
  key: string;
  value: AppSettings;
}

/**
 * Armazenamento local exclusivo do Web Worker para `GlobalSettings` no navegador.
 * Nunca deve ser instanciado na thread principal (`main`).
 */
export class IdbSettingsStorage {
  private readonly idbFactory: IDBFactory | undefined;
  private dbPromise: Promise<IDBDatabase> | null = null;

  constructor(deps: { indexedDB?: IDBFactory } = {}) {
    this.idbFactory = deps.indexedDB ?? defaultIndexedDB();
  }

  private openDb(): Promise<IDBDatabase> {
    if (this.dbPromise) {
      return this.dbPromise;
    }
    if (!this.idbFactory) {
      return Promise.reject(new StorageIoError('IndexedDB indisponivel neste ambiente'));
    }
    const factory = this.idbFactory;
    this.dbPromise = new Promise<IDBDatabase>((resolve, reject) => {
      let request: IDBOpenDBRequest;
      try {
        request = factory.open(IDB_SETTINGS_NAME, IDB_SETTINGS_VERSION);
      } catch (err) {
        this.dbPromise = null;
        reject(
          new StorageIoError(
            err instanceof Error ? err.message : 'Falha ao abrir IndexedDB de configuracoes',
          ),
        );
        return;
      }
      request.onupgradeneeded = () => {
        const db = request.result;
        if (!db.objectStoreNames.contains(IDB_STORE_SETTINGS)) {
          db.createObjectStore(IDB_STORE_SETTINGS, { keyPath: 'key' });
        }
      };
      request.onsuccess = () => {
        const db = request.result;
        db.onversionchange = () => {
          db.close();
          this.dbPromise = null;
        };
        db.onclose = () => {
          this.dbPromise = null;
        };
        resolve(db);
      };
      request.onerror = () => {
        this.dbPromise = null;
        reject(request.error ?? new StorageIoError('Falha ao abrir IndexedDB de configuracoes'));
      };
      request.onblocked = () => {
        this.dbPromise = null;
        reject(new StorageIoError('Abertura do IndexedDB de configuracoes bloqueada por outra aba'));
      };
    });
    return this.dbPromise;
  }

  async getSettings(): Promise<AppSettings | null> {
    const db = await this.openDb();
    return new Promise<AppSettings | null>((resolve, reject) => {
      let settled = false;
      const finish = (value: AppSettings | null) => {
        if (settled) return;
        settled = true;
        resolve(value);
      };
      const fail = (err: unknown) => {
        if (settled) return;
        settled = true;
        reject(err instanceof Error ? err : new Error(String(err)));
      };

      const tx = db.transaction(IDB_STORE_SETTINGS, 'readonly');
      const store = tx.objectStore(IDB_STORE_SETTINGS);
      const req = store.get(GLOBAL_SETTINGS_KEY);
      tx.onerror = () => {
        fail(tx.error ?? new StorageIoError('Falha ao ler configuracoes no IndexedDB'));
      };
      tx.onabort = () => {
        fail(tx.error ?? new StorageIoError('Leitura de configuracoes abortada no IndexedDB'));
      };
      req.onsuccess = () => {
        const rec = req.result as StoredSettingsRecord | undefined;
        finish(rec?.value ?? null);
      };
      req.onerror = () => {
        fail(req.error ?? new StorageIoError('Falha ao ler configuracoes no IndexedDB'));
      };
    });
  }

  async putSettings(next: AppSettings): Promise<void> {
    const db = await this.openDb();
    return new Promise<void>((resolve, reject) => {
      let settled = false;
      const fail = (err: unknown) => {
        if (settled) return;
        settled = true;
        if (isQuotaExceededError(err)) {
          const detail = err instanceof Error ? err.message : undefined;
          reject(new QuotaExceededSaveError(detail));
          return;
        }
        reject(err instanceof Error ? err : new Error(String(err)));
      };

      try {
        const tx = db.transaction(IDB_STORE_SETTINGS, 'readwrite');
        const store = tx.objectStore(IDB_STORE_SETTINGS);
        tx.oncomplete = () => {
          if (settled) return;
          settled = true;
          resolve();
        };
        tx.onerror = () => {
          fail(tx.error ?? new StorageIoError('Falha ao gravar configuracoes no IndexedDB'));
        };
        tx.onabort = () => {
          fail(tx.error ?? new StorageIoError('Gravacao de configuracoes abortada no IndexedDB'));
        };
        const record: StoredSettingsRecord = {
          key: GLOBAL_SETTINGS_KEY,
          value: next,
        };
        const req = store.put(record);
        req.onerror = () => {
          fail(req.error ?? tx.error ?? new StorageIoError('Falha ao gravar configuracoes no IndexedDB'));
        };
      } catch (err) {
        fail(err);
      }
    });
  }

  close(): void {
    if (this.dbPromise) {
      const pending = this.dbPromise;
      this.dbPromise = null;
      void pending.then((db) => db.close()).catch(() => undefined);
    }
  }
}
