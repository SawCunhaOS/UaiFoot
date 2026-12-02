import { createElement } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  IDB_STORE_SAVES,
  IdbSaveStorage,
  QuotaExceededSaveError,
  SaveLockedError,
  sanitizeSlotId,
  saveLockName,
  type LockManagerLike,
  type StoredSaveRecord,
} from '@/client/idbStorage';
import { GameClientContext } from '@/client/GameClient';
import {
  WorkerClient,
  type WorkerLike,
  type WorkerRequest,
  type WorkerResponse,
} from '@/client/WorkerClient';
import { handleRequest, mapErrorCode, type WasmBindings } from '@/client/worker';
import { SavesScreen } from '@/screens/saves/SavesScreen';

interface FakeIdbControl {
  factory: IDBFactory;
  records: Map<string, StoredSaveRecord>;
  transactionCount: number;
  failNextPutWith: Error | null;
}

function createFakeIndexedDB(): FakeIdbControl {
  const records = new Map<string, StoredSaveRecord>();
  const control: FakeIdbControl = {
    factory: undefined as unknown as IDBFactory,
    records,
    transactionCount: 0,
    failNextPutWith: null,
  };

  const storeNames = {
    contains: (name: string) => name === IDB_STORE_SAVES,
  };

  const fakeDb = {
    objectStoreNames: storeNames,
    onversionchange: null,
    close: vi.fn(),
    createObjectStore: vi.fn(),
    transaction(_storeName: string, _mode: IDBTransactionMode) {
      control.transactionCount += 1;
      const tx: {
        error: DOMException | Error | null;
        oncomplete: (() => void) | null;
        onerror: (() => void) | null;
        onabort: (() => void) | null;
        objectStore: (name: string) => unknown;
      } = {
        error: null,
        oncomplete: null,
        onerror: null,
        onabort: null,
        objectStore(_name: string) {
          return {
            put(record: StoredSaveRecord) {
              const req: { error: Error | null; onerror: (() => void) | null; onsuccess: (() => void) | null } = {
                error: null,
                onerror: null,
                onsuccess: null,
              };
              queueMicrotask(() => {
                if (control.failNextPutWith) {
                  const err = control.failNextPutWith;
                  control.failNextPutWith = null;
                  req.error = err;
                  tx.error = err;
                  req.onerror?.();
                  tx.onerror?.();
                  return;
                }
                records.set(record.id, { ...record, bytes: new Uint8Array(record.bytes) });
                req.onsuccess?.();
                tx.oncomplete?.();
              });
              return req;
            },
            get(id: string) {
              const req: {
                result: StoredSaveRecord | undefined;
                error: Error | null;
                onsuccess: (() => void) | null;
                onerror: (() => void) | null;
              } = {
                result: undefined,
                error: null,
                onsuccess: null,
                onerror: null,
              };
              queueMicrotask(() => {
                const found = records.get(id);
                req.result = found ? { ...found, bytes: new Uint8Array(found.bytes) } : undefined;
                req.onsuccess?.();
                tx.oncomplete?.();
              });
              return req;
            },
            getAll() {
              const req: {
                result: StoredSaveRecord[];
                error: Error | null;
                onsuccess: (() => void) | null;
                onerror: (() => void) | null;
              } = {
                result: [],
                error: null,
                onsuccess: null,
                onerror: null,
              };
              queueMicrotask(() => {
                req.result = [...records.values()].map((r) => ({
                  ...r,
                  bytes: new Uint8Array(r.bytes),
                }));
                req.onsuccess?.();
                tx.oncomplete?.();
              });
              return req;
            },
            delete(id: string) {
              const req: { error: Error | null; onsuccess: (() => void) | null; onerror: (() => void) | null } = {
                error: null,
                onsuccess: null,
                onerror: null,
              };
              queueMicrotask(() => {
                records.delete(id);
                req.onsuccess?.();
                tx.oncomplete?.();
              });
              return req;
            },
          };
        },
      };
      return tx;
    },
  };

  control.factory = {
    open() {
      const req: {
        result: typeof fakeDb;
        error: Error | null;
        onupgradeneeded: (() => void) | null;
        onsuccess: (() => void) | null;
        onerror: (() => void) | null;
        onblocked: (() => void) | null;
      } = {
        result: fakeDb,
        error: null,
        onupgradeneeded: null,
        onsuccess: null,
        onerror: null,
        onblocked: null,
      };
      queueMicrotask(() => {
        req.onupgradeneeded?.();
        req.onsuccess?.();
      });
      return req as unknown as IDBOpenDBRequest;
    },
  } as unknown as IDBFactory;

  return control;
}

function createSharedLockManager(): LockManagerLike & {
  requests: Array<{ name: string; options: LockOptions }>;
} {
  const held = new Set<string>();
  const requests: Array<{ name: string; options: LockOptions }> = [];

  return {
    requests,
    async request<T>(
      name: string,
      options: LockOptions,
      callback: (lock: Lock | null) => Promise<T> | T,
    ): Promise<T> {
      requests.push({ name, options });
      if (held.has(name)) {
        if (options.ifAvailable) {
          return await callback(null);
        }
        throw new Error(`Lock ${name} indisponivel`);
      }
      held.add(name);
      try {
        return await callback({ name, mode: 'exclusive' } as Lock);
      } finally {
        held.delete(name);
      }
    },
    async query(): Promise<LockManagerSnapshot> {
      return {
        held: [...held].map((name) => ({ name, mode: 'exclusive' as LockMode })),
        pending: [],
      };
    },
  };
}

function makeRecord(overrides: Partial<StoredSaveRecord> = {}): StoredSaveRecord {
  return {
    id: 'carreira-web',
    name: 'Carreira Web',
    clubName: 'Jatoba Rubro',
    gameDate: '2027-03-15',
    appVersion: '0.1.0',
    packId: 'sample-2027',
    formatVersion: 34,
    isAutosave: false,
    updatedAtIso: '2027-03-15T12:00:00.000Z',
    status: 'ok',
    bytes: new Uint8Array([85, 65, 73, 70, 79, 79, 84, 0, 34]),
    contentHash: 'a'.repeat(64),
    ...overrides,
  };
}

function createFakeWasm(): WasmBindings {
  let loadedBytes: Uint8Array | null = null;
  const summary = {
    clubName: 'Jatoba Rubro',
    gameDate: '2027-03-15',
    appVersion: '0.1.0',
    packId: 'sample-2027',
    formatVersion: 34,
    contentHash: 'b'.repeat(64),
  };

  return {
    default: async () => undefined,
    init_web: () => undefined,
    app_info_json: () => JSON.stringify({ appVersion: '0.1.0', packId: 'sample-2027', platform: 'web' }),
    view_json: () => JSON.stringify({}),
    new_game_json: () => undefined,
    send_command_json: () => undefined,
    saves_list_json: () => '[]',
    saves_load: () => undefined,
    saves_export_bytes: () => new Uint8Array(),
    saves_validate_bytes_json: (bytes: Uint8Array) => {
      if (bytes.length < 8 || bytes[0] !== 85) {
        throw {
          tipo: 'engine',
          mensagem: JSON.stringify({
            code: 'invalid_magic',
            message: 'arquivo nao e um save .uaifoot valido',
          }),
        };
      }
      return JSON.stringify(summary);
    },
    saves_load_bytes_json: (bytes: Uint8Array) => {
      loadedBytes = new Uint8Array(bytes);
      return JSON.stringify(summary);
    },
    saves_encode_current_bytes: () => {
      if (!loadedBytes) {
        throw {
          tipo: 'engine',
          mensagem: JSON.stringify({
            code: 'not_found',
            message: 'nenhuma sessao ativa para salvar',
          }),
        };
      }
      return new Uint8Array(loadedBytes);
    },
    session_summary_json: () => (loadedBytes ? JSON.stringify(summary) : 'null'),
    settings_get_json: () => JSON.stringify({ theme: 'dark', fontScale: 1 }),
    settings_set_json: () => undefined,
  };
}

function createInProcessWorker(storage: IdbSaveStorage, wasm: WasmBindings): WorkerLike {
  const listeners = new Set<(ev: MessageEvent<WorkerResponse>) => void>();
  return {
    postMessage(req: WorkerRequest) {
      void handleRequest(req, { storage, wasm })
        .then((result) => {
          const res: WorkerResponse = {
            id: req.id,
            ok: true,
            ...(result.payload !== undefined ? { payload: result.payload } : {}),
            ...(result.bytes !== undefined ? { bytes: result.bytes } : {}),
          };
          for (const listener of listeners) {
            listener({ data: res } as MessageEvent<WorkerResponse>);
          }
        })
        .catch((err: unknown) => {
          const mapped = mapErrorCode(err);
          const res: WorkerResponse = {
            id: req.id,
            ok: false,
            code: mapped.code,
            message: mapped.message,
            ...(mapped.logs ? { logs: mapped.logs } : {}),
          };
          for (const listener of listeners) {
            listener({ data: res } as MessageEvent<WorkerResponse>);
          }
        });
    },
    addEventListener(type, listener) {
      if (type === 'message') {
        listeners.add(listener as (ev: MessageEvent<WorkerResponse>) => void);
      }
    },
  };
}

describe('idbStorage, Web Locks e WorkerClient.saves (Story 6.13)', () => {
  afterEach(() => {
    cleanup();
  });

  it('grava metadado e blob em transacao unica readwrite protegido por Web Lock', async () => {
    const idb = createFakeIndexedDB();
    const locks = createSharedLockManager();
    const storage = new IdbSaveStorage({ indexedDB: idb.factory, locks });

    const record = makeRecord({ id: 'slot-unico', name: 'Slot Unico' });
    const meta = await storage.putSlot(record, { holdOwnership: true });

    expect(meta.id).toBe('slot-unico');
    expect('bytes' in meta).toBe(false);
    expect(idb.transactionCount).toBe(1);
    expect(locks.requests).toEqual([
      { name: saveLockName('slot-unico'), options: { ifAvailable: true } },
    ]);

    const listed = await storage.listSlots();
    expect(listed).toHaveLength(1);
    expect(listed[0]?.id).toBe('slot-unico');

    storage.close();
  });

  it('bloqueia segunda aba quando a primeira detem o Web Lock do mesmo save', async () => {
    const idb = createFakeIndexedDB();
    const locks = createSharedLockManager();
    const tabA = new IdbSaveStorage({ indexedDB: idb.factory, locks });
    const tabB = new IdbSaveStorage({ indexedDB: idb.factory, locks });

    const record = makeRecord({ id: 'carreira-mg', name: 'Carreira MG' });
    await tabA.putSlot(record, { holdOwnership: true });

    // Mesma aba pode sobrescrever sem deadlock
    await expect(tabA.putSlot(record, { holdOwnership: true })).resolves.toMatchObject({
      id: 'carreira-mg',
    });

    // Segunda aba detecta lock de outra aba e falha ao abrir, salvar ou excluir
    await expect(tabB.detectOtherTabLock()).resolves.toEqual({
      lockHeldByOtherTab: true,
      lockedSlotId: 'carreira-mg',
    });
    await expect(tabB.getSlot('carreira-mg', { holdOwnership: true })).rejects.toBeInstanceOf(
      SaveLockedError,
    );
    await expect(tabB.putSlot(record, { holdOwnership: true })).rejects.toBeInstanceOf(
      SaveLockedError,
    );
    await expect(tabB.deleteSlot('carreira-mg')).rejects.toBeInstanceOf(SaveLockedError);

    // Ao fechar Aba A, lock e liberado e Aba B consegue abrir o save
    tabA.close();
    await Promise.resolve();
    await expect(tabB.getSlot('carreira-mg', { holdOwnership: true })).resolves.toMatchObject({
      id: 'carreira-mg',
    });
    tabB.close();
  });

  it('converte QuotaExceededError do IndexedDB em QuotaExceededSaveError estruturado', async () => {
    const idb = createFakeIndexedDB();
    const locks = createSharedLockManager();
    const storage = new IdbSaveStorage({ indexedDB: idb.factory, locks });

    const quotaErr = new Error('Storage quota exceeded');
    quotaErr.name = 'QuotaExceededError';
    idb.failNextPutWith = quotaErr;

    await expect(
      storage.putSlot(makeRecord({ id: 'slot-cheio' }), { holdOwnership: true }),
    ).rejects.toBeInstanceOf(QuotaExceededSaveError);

    // Lock nao deve ficar preso apos falha na gravacao
    expect(storage.getOwnedSlotIds()).toEqual([]);
    storage.close();
  });

  it('valida .uaifoot via uaifoot-web no Worker antes de gravar no IndexedDB e rejeita arquivo invalido', async () => {
    const idb = createFakeIndexedDB();
    const locks = createSharedLockManager();
    const storage = new IdbSaveStorage({ indexedDB: idb.factory, locks });
    const wasm = createFakeWasm();
    const downloaded: Array<{ fileName: string; bytes: Uint8Array }> = [];

    const validBytes = new Uint8Array([85, 65, 73, 70, 79, 79, 84, 0, 34, 1, 2]);
    const invalidBytes = new Uint8Array([1, 2, 3, 4]);
    let nextPick: { name: string; bytes: Uint8Array } | null = {
      name: 'arquivo-ruim',
      bytes: invalidBytes,
    };

    const client = new WorkerClient({
      workerFactory: () => createInProcessWorker(storage, wasm),
      requestPersist: async () => true,
      downloadFile: (fileName, bytes) => {
        downloaded.push({ fileName, bytes });
      },
      pickImportFile: async () => nextPick,
    });

    // Importacao de arquivo invalido falha e nao grava nada no IndexedDB
    await expect(client.saves.importSave()).rejects.toMatchObject({
      saveError: { code: 'invalid_magic' },
    });
    expect(await client.saves.list()).toEqual([]);

    // Importacao de arquivo valido grava no IndexedDB, permite carregar e exportar
    nextPick = { name: 'minha-carreira', bytes: validBytes };
    const imported = await client.saves.importSave();
    expect(imported?.id).toBe('minha-carreira');

    await client.saves.load('minha-carreira');
    const saved = await client.saves.save('Nova Carreira');
    expect(saved.id).toBe('nova-carreira');

    const exportedFile = await client.saves.exportSave('nova-carreira');
    expect(exportedFile).toBe('nova-carreira.uaifoot');
    expect(downloaded).toHaveLength(1);
    expect(downloaded[0]?.bytes).toEqual(validBytes);

    storage.close();
  });

  it('exibe banner persistente com acao de exportar quando navigator.storage.persist() e negado e aviso de aba duplicada', async () => {
    const idb = createFakeIndexedDB();
    const locks = createSharedLockManager();
    const tabAStorage = new IdbSaveStorage({ indexedDB: idb.factory, locks });
    const tabBStorage = new IdbSaveStorage({ indexedDB: idb.factory, locks });
    const wasm = createFakeWasm();

    // Aba A detem o lock do slot 'carreira-a'
    await tabAStorage.putSlot(makeRecord({ id: 'carreira-a', name: 'Carreira A' }), {
      holdOwnership: true,
    });

    const requestPersist = vi.fn(async () => false);
    const downloaded: string[] = [];
    const tabBClient = new WorkerClient({
      workerFactory: () => createInProcessWorker(tabBStorage, wasm),
      requestPersist,
      downloadFile: (fileName) => {
        downloaded.push(fileName);
      },
    });

    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
      createElement(
        QueryClientProvider,
        { client: queryClient },
        createElement(GameClientContext.Provider, { value: tabBClient }, createElement(SavesScreen)),
      ),
    );

    // Banner persistente de persistencia negada + botao de exportar
    const persistBanner = await screen.findByTestId('persistence-warning-banner');
    expect(requestPersist).toHaveBeenCalledTimes(1);
    expect(persistBanner).toHaveTextContent(/apagar seus dados locais/i);
    expect(persistBanner).not.toHaveTextContent(/Fechar/i);

    // Banner de aba duplicada detectado via Web Locks
    const dupBanner = await screen.findByTestId('duplicate-tab-banner');
    expect(dupBanner).toHaveTextContent(/outra aba/i);

    // Clicar no atalho de exportar do banner dispara exportacao do slot disponivel
    await screen.findByTestId('save-slot-carreira-a');
    fireEvent.click(screen.getByRole('button', { name: /Exportar \.uaifoot/i }));
    await waitFor(() => {
      expect(downloaded).toEqual(['carreira-a.uaifoot']);
    });

    // Tentar carregar o slot bloqueado pela Aba A exibe erro i18n de save bloqueado
    fireEvent.click(screen.getByTestId('save-slot-load-carreira-a'));
    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent(/já está aberto em outra aba/i);

    tabAStorage.close();
    tabBStorage.close();
  });

  it('exibe mensagem i18n de cota excedida sugerindo excluir ou exportar quando IndexedDB estoura cota', async () => {
    const idb = createFakeIndexedDB();
    const locks = createSharedLockManager();
    const storage = new IdbSaveStorage({ indexedDB: idb.factory, locks });
    const wasm = createFakeWasm();

    // Carrega sessao valida primeiro
    await storage.putSlot(makeRecord({ id: 'base', name: 'Base' }), { holdOwnership: false });
    const client = new WorkerClient({
      workerFactory: () => createInProcessWorker(storage, wasm),
      requestPersist: async () => true,
    });
    await client.saves.load('base');

    // Simula QuotaExceededError na proxima gravacao
    const quotaErr = new Error('Quota exceeded');
    quotaErr.name = 'QuotaExceededError';
    idb.failNextPutWith = quotaErr;

    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
      createElement(
        QueryClientProvider,
        { client: queryClient },
        createElement(GameClientContext.Provider, { value: client }, createElement(SavesScreen)),
      ),
    );

    await screen.findByTestId('save-slot-base');
    fireEvent.change(screen.getByTestId('save-slot-name-input'), {
      target: { value: 'Slot Sem Espaco' },
    });
    fireEvent.submit(screen.getByTestId('save-slot-form'));

    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent(/Armazenamento do navegador cheio/i);
    expect(alert).toHaveTextContent(/Exclua saves antigos ou exporte/i);

    storage.close();
  });

  it('normaliza acentos em sanitizeSlotId e deduplica acquireSlotLock concorrente para o mesmo slot', async () => {
    expect(sanitizeSlotId('Carreira Série D — São Paulo')).toBe('carreira-serie-d-sao-paulo');

    const idb = createFakeIndexedDB();
    const locks = createSharedLockManager();
    const storage = new IdbSaveStorage({ indexedDB: idb.factory, locks });

    await Promise.all([
      storage.acquireSlotLock('slot-concorrente'),
      storage.acquireSlotLock('slot-concorrente'),
      storage.acquireSlotLock('slot-concorrente'),
    ]);

    expect(locks.requests).toHaveLength(1);
    expect(storage.getOwnedSlotIds()).toEqual(['slot-concorrente']);
    storage.close();
  });

  it('remove registro no IndexedDB e libera Web Lock em WorkerClient.saves.delete', async () => {
    const idb = createFakeIndexedDB();
    const locks = createSharedLockManager();
    const tabAStorage = new IdbSaveStorage({ indexedDB: idb.factory, locks });
    const tabBStorage = new IdbSaveStorage({ indexedDB: idb.factory, locks });
    const wasm = createFakeWasm();

    const validBytes = new Uint8Array([85, 65, 73, 70, 79, 79, 84, 0, 34, 1]);
    await tabAStorage.putSlot(makeRecord({ id: 'slot-del', name: 'Slot Del', bytes: validBytes }), {
      holdOwnership: true,
    });

    const clientA = new WorkerClient({
      workerFactory: () => createInProcessWorker(tabAStorage, wasm),
      requestPersist: async () => true,
    });

    await clientA.saves.delete('slot-del');
    await Promise.resolve();

    expect(await clientA.saves.list()).toEqual([]);
    expect(tabAStorage.getOwnedSlotIds()).toEqual([]);
    // Outra aba consegue adquirir o lock do mesmo slotId apos a exclusao
    await expect(tabBStorage.acquireSlotLock('slot-del')).resolves.toBeUndefined();

    tabAStorage.close();
    tabBStorage.close();
  });

  it('troca de slot ativo libera lock antigo apenas apos sucesso e preserva lock antigo em falhas de I/O ou WASM', async () => {
    const idb = createFakeIndexedDB();
    const locks = createSharedLockManager();
    const storage = new IdbSaveStorage({ indexedDB: idb.factory, locks });

    const validBytes = new Uint8Array([85, 65, 73, 70, 79, 79, 84, 0, 34, 1]);
    await storage.putSlot(makeRecord({ id: 'slot-a', name: 'Slot A', bytes: validBytes }), {
      holdOwnership: true,
    });
    await storage.putSlot(makeRecord({ id: 'slot-b', name: 'Slot B', bytes: validBytes }), {
      holdOwnership: false,
    });
    expect(storage.getOwnedSlotIds()).toEqual(['slot-a']);

    // Falha de cota ao tentar gravar slot-c preserva lock do slot-a e faz rollback de slot-c
    const quotaErr = new Error('Quota exceeded');
    quotaErr.name = 'QuotaExceededError';
    idb.failNextPutWith = quotaErr;
    await expect(
      storage.putSlot(makeRecord({ id: 'slot-c', name: 'Slot C', bytes: validBytes }), {
        holdOwnership: true,
      }),
    ).rejects.toBeInstanceOf(QuotaExceededSaveError);
    expect(storage.getOwnedSlotIds()).toEqual(['slot-a']);

    // Erro do WASM em saves_load de slot-b faz rollback do lock de slot-b e preserva lock de slot-a
    const failingWasm: WasmBindings = {
      ...createFakeWasm(),
      saves_load_bytes_json: () => {
        throw {
          tipo: 'engine',
          mensagem: JSON.stringify({ code: 'hash_mismatch', message: 'hash divergente' }),
        };
      },
    };
    await expect(
      handleRequest({ id: 10, method: 'saves_load', payload: 'slot-b' }, { storage, wasm: failingWasm }),
    ).rejects.toMatchObject({ tipo: 'engine' });
    expect(storage.getOwnedSlotIds()).toEqual(['slot-a']);

    // Quando saves_load de slot-b sucede, lock de slot-a e liberado e slot-b vira dono ativo
    const okWasm = createFakeWasm();
    await handleRequest({ id: 11, method: 'saves_load', payload: 'slot-b' }, { storage, wasm: okWasm });
    expect(storage.getOwnedSlotIds()).toEqual(['slot-b']);

    // Importacoes com mesmo nome nao sobrescrevem slot existente (deduplicacao -2, -3)
    const imp1 = await handleRequest(
      { id: 12, method: 'saves_import_bytes', payload: 'Slot B', bytes: validBytes },
      { storage, wasm: okWasm },
    );
    const imp2 = await handleRequest(
      { id: 13, method: 'saves_import_bytes', payload: 'Slot B', bytes: validBytes },
      { storage, wasm: okWasm },
    );
    expect(JSON.parse(imp1.payload ?? '{}').id).toBe('slot-b-2');
    expect(JSON.parse(imp2.payload ?? '{}').id).toBe('slot-b-3');

    storage.close();
  });
});
