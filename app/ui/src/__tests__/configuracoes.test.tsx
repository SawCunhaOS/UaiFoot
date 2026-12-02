import { createElement } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import { IdbSettingsStorage } from '@/client/idbStorage';
import { TauriClient } from '@/client/TauriClient';
import { WorkerClient } from '@/client/WorkerClient';
import { handleRequest } from '@/client/worker';
import type {
  AppInfo,
  AppSettings,
  GlobalSettings,
  GlobalSettingsPatch,
  SettingsCapabilities,
  SettingsView,
  UserCommand,
} from '@/client/types';
import { ConfiguracoesScreen } from '@/screens/configuracoes/ConfiguracoesScreen';
import { SobreScreen } from '@/screens/sobre/SobreScreen';
import { ThemeProvider } from '@/theme/ThemeProvider';

interface MockClientOptions {
  capabilities: SettingsCapabilities;
  settingsView: SettingsView;
  initialGlobalSettings?: AppSettings;
  appInfo?: AppInfo;
  onSend?: (cmd: UserCommand) => Promise<void> | void;
  onSettingsUpdate?: (next: GlobalSettings) => Promise<void> | void;
  failSettingsUpdate?: boolean;
}

function createMockGameClient(opts: MockClientOptions): {
  client: GameClient;
  sentCommands: UserCommand[];
  savedGlobals: GlobalSettings[];
} {
  const sentCommands: UserCommand[] = [];
  const savedGlobals: GlobalSettings[] = [];
  let currentGlobal: AppSettings = opts.initialGlobalSettings ?? {
    language: 'pt-BR',
    theme: 'dark',
    fontScale: 1,
    liveSpeed: 1,
  };

  const client: GameClient = {
    jogo: {
      appInfo: async () =>
        opts.appInfo ?? {
          appVersion: '0.1.0',
          packId: 'sample-2027',
          platform: opts.capabilities.supportsThreads ? 'desktop' : 'web',
        },
      appInfoRaw: async () => '{}',
      newGame: async () => undefined,
      send: async (cmd: UserCommand) => {
        sentCommands.push(cmd);
        await opts.onSend?.(cmd);
      },
      view: async (key) => {
        if (key === 'settings') {
          return opts.settingsView as never;
        }
        return {} as never;
      },
      viewRaw: async () => '{}',
    },
    saves: {
      list: async () => [],
      save: async () => ({
        id: 'slot',
        name: 'Slot',
        clubName: '',
        gameDate: '',
        appVersion: '0.1.0',
        packId: '',
        formatVersion: 1,
        isAutosave: false,
        updatedAtIso: '',
        status: 'ok',
      }),
      load: async () => undefined,
      delete: async () => undefined,
      exportSave: async () => null,
      importSave: async () => null,
      exportBytes: async () => new Uint8Array(),
    },
    settings: {
      capabilities: opts.capabilities,
      get: async () => currentGlobal,
      set: async (next: AppSettings) => {
        if (opts.failSettingsUpdate) {
          throw new Error('erro de disco simulado');
        }
        currentGlobal = next;
      },
      update: async (patch: GlobalSettingsPatch) => {
        if (opts.failSettingsUpdate) {
          throw new Error('erro de disco simulado');
        }
        const nextThreads =
          'threads' in patch ? (patch.threads ?? undefined) : (currentGlobal.threads ?? undefined);
        const nextSavesDir =
          'savesDir' in patch
            ? (patch.savesDir ?? undefined)
            : (currentGlobal.savesDir ?? undefined);
        const merged: GlobalSettings = {
          language: 'pt-BR',
          theme: (patch.theme ?? currentGlobal.theme ?? 'dark') as 'dark' | 'light',
          fontScale: patch.fontScale ?? currentGlobal.fontScale ?? 1,
          liveSpeed: (patch.liveSpeed ?? currentGlobal.liveSpeed ?? 1) as 1 | 2 | 4,
          ...(opts.capabilities.supportsThreads && nextThreads !== undefined
            ? { threads: nextThreads }
            : {}),
          ...(opts.capabilities.supportsCustomSavesDir && nextSavesDir !== undefined
            ? { savesDir: nextSavesDir }
            : {}),
        };
        currentGlobal = merged;
        savedGlobals.push(merged);
        await opts.onSettingsUpdate?.(merged);
        return merged;
      },
    },
  };

  return { client, sentCommands, savedGlobals };
}

function renderWithProviders(client: GameClient, ui: React.ReactElement) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  return render(
    createElement(
      GameClientContext.Provider,
      { value: client },
      createElement(
        QueryClientProvider,
        { client: queryClient },
        createElement(ThemeProvider, null, ui),
      ),
    ),
  );
}

function createFakeSettingsIdb(): {
  factory: IDBFactory;
  store: Map<string, unknown>;
} {
  const store = new Map<string, unknown>();
  const fakeDb = {
    objectStoreNames: { contains: (name: string) => name === 'settings' },
    onversionchange: null,
    onclose: null,
    close: vi.fn(),
    createObjectStore: vi.fn(),
    transaction() {
      const tx: {
        error: Error | null;
        oncomplete: (() => void) | null;
        onerror: (() => void) | null;
        onabort: (() => void) | null;
        objectStore: () => unknown;
      } = {
        error: null,
        oncomplete: null,
        onerror: null,
        onabort: null,
        objectStore() {
          return {
            put(record: { key: string; value: unknown }) {
              const req: {
                error: Error | null;
                onsuccess: (() => void) | null;
                onerror: (() => void) | null;
              } = { error: null, onsuccess: null, onerror: null };
              queueMicrotask(() => {
                store.set(record.key, record);
                req.onsuccess?.();
                tx.oncomplete?.();
              });
              return req;
            },
            get(key: string) {
              const req: {
                result: unknown;
                error: Error | null;
                onsuccess: (() => void) | null;
                onerror: (() => void) | null;
              } = { result: undefined, error: null, onsuccess: null, onerror: null };
              queueMicrotask(() => {
                req.result = store.get(key);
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

  const factory = {
    open() {
      const req: {
        result: unknown;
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
      return req;
    },
  } as unknown as IDBFactory;

  return { factory, store };
}

const ACTIVE_SAVE_VIEW: SettingsView = {
  hasSession: true,
  fixed: {
    packId: 'sample-2027',
    seed: '18446744073709551615',
    modo: 'carreira',
    selecaoAlvo: 'Brasil',
  },
  adjustable: {
    varPorCompeticao: [
      { competitionId: 0, name: 'Série A', enabled: true, varAvailable: true },
      { competitionId: 1, name: 'Série D', enabled: false, varAvailable: false },
    ],
    caos: 50,
    interrupcoes: ['viradaDeTemporada'],
    autosaveDias: 7,
  },
};

afterEach(() => {
  cleanup();
  document.documentElement.removeAttribute('data-theme');
  document.documentElement.removeAttribute('style');
});

describe('ConfiguracoesScreen — Desktop vs Navegador', () => {
  it('expoe flags de capacidade corretas em TauriClient e WorkerClient', () => {
    const tauri = new TauriClient(async () => '{}' as never);
    expect(tauri.settings.capabilities).toEqual({
      supportsThreads: true,
      supportsCustomSavesDir: true,
    });

    const worker = new WorkerClient(() => ({
      postMessage: vi.fn(),
      addEventListener: vi.fn(),
    }));
    expect(worker.settings.capabilities).toEqual({
      supportsThreads: false,
      supportsCustomSavesDir: false,
    });
  });

  it('no desktop com save ativo exibe os 3 niveis, mantem fixas somente leitura, envia DefinirOpcao e atualiza globais', async () => {
    const { client, sentCommands, savedGlobals } = createMockGameClient({
      capabilities: { supportsThreads: true, supportsCustomSavesDir: true },
      settingsView: ACTIVE_SAVE_VIEW,
      initialGlobalSettings: {
        language: 'pt-BR',
        theme: 'dark',
        fontScale: 1,
        liveSpeed: 1,
        threads: 4,
        savesDir: '/home/jogador/uaifoot-saves',
      },
    });

    renderWithProviders(client, createElement(ConfiguracoesScreen));

    // 1. Fixas do save (somente leitura)
    const fixedSection = await screen.findByTestId('settings-fixed-section');
    expect(screen.getByTestId('fixed-pack-id')).toHaveTextContent('sample-2027');
    expect(screen.getByTestId('fixed-seed')).toHaveTextContent('18446744073709551615');
    expect(screen.getByTestId('fixed-mode')).toHaveTextContent('Carreira');
    expect(screen.getByTestId('fixed-national-target')).toHaveTextContent('Brasil');
    expect(within(fixedSection).queryAllByRole('textbox')).toHaveLength(0);
    expect(within(fixedSection).queryAllByRole('combobox')).toHaveLength(0);

    // 2. Ajustaveis enviam UserCommand::DefinirOpcao
    const varToggle0 = screen.getByTestId('var-toggle-0') as HTMLInputElement;
    const varToggle1 = screen.getByTestId('var-toggle-1') as HTMLInputElement;
    expect(varToggle0.checked).toBe(true);
    expect(varToggle1.disabled).toBe(true);

    fireEvent.click(varToggle0);
    await waitFor(() => {
      expect(sentCommands).toContainEqual({
        type: 'definirOpcao',
        data: { chave: 'var:0', valor: 'false' },
      });
    });

    fireEvent.change(screen.getByTestId('chaos-slider'), { target: { value: '82' } });
    await waitFor(() => {
      expect(sentCommands).toContainEqual({
        type: 'definirOpcao',
        data: { chave: 'caos', valor: '82' },
      });
    });

    fireEvent.click(screen.getByTestId('interrupt-toggle-mesIniciado'));
    await waitFor(() => {
      expect(sentCommands).toContainEqual({
        type: 'definirOpcao',
        data: {
          chave: 'interrupcoes',
          valor: JSON.stringify(['viradaDeTemporada', 'mesIniciado']),
        },
      });
    });

    fireEvent.change(screen.getByTestId('autosave-select'), { target: { value: '14' } });
    await waitFor(() => {
      expect(sentCommands).toContainEqual({
        type: 'definirOpcao',
        data: { chave: 'autosaveDias', valor: '14' },
      });
    });

    // 3. Globais no desktop incluem threads e pasta de saves e atualizam ThemeProvider imediatamente
    expect(screen.getByTestId('global-threads-input')).toHaveValue(4);
    expect(screen.getByTestId('global-saves-dir-input')).toHaveValue('/home/jogador/uaifoot-saves');

    fireEvent.click(screen.getByTestId('global-theme-light'));
    expect(document.documentElement.dataset.theme).toBe('light');

    fireEvent.click(screen.getByTestId('global-font-scale-1_25'));
    expect(document.documentElement.style.getPropertyValue('--font-scale')).toBe('1.25');

    fireEvent.click(screen.getByTestId('global-live-speed-4'));
    fireEvent.change(screen.getByTestId('global-threads-input'), { target: { value: '8' } });
    fireEvent.change(screen.getByTestId('global-saves-dir-input'), {
      target: { value: '/dados/uaifoot' },
    });
    fireEvent.click(screen.getByTestId('global-desktop-save-btn'));

    await waitFor(() => {
      expect(savedGlobals.at(-1)).toMatchObject({
        language: 'pt-BR',
        theme: 'light',
        fontScale: 1.25,
        liveSpeed: 4,
        threads: 8,
        savesDir: '/dados/uaifoot',
      });
    });
  });

  it('exibe toast i18n de erro quando falha ao salvar configuracoes globais', async () => {
    const { client } = createMockGameClient({
      capabilities: { supportsThreads: true, supportsCustomSavesDir: true },
      settingsView: ACTIVE_SAVE_VIEW,
      failSettingsUpdate: true,
    });

    renderWithProviders(client, createElement(ConfiguracoesScreen));
    await screen.findByTestId('settings-global-section');

    fireEvent.click(screen.getByTestId('global-theme-light'));

    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent('Não foi possível salvar as configurações globais.');
  });

  it('no navegador oculta threads e pasta de saves, e sem save ativo exibe somente globais', async () => {
    const { client: webWithSave } = createMockGameClient({
      capabilities: { supportsThreads: false, supportsCustomSavesDir: false },
      settingsView: ACTIVE_SAVE_VIEW,
    });

    renderWithProviders(webWithSave, createElement(ConfiguracoesScreen));
    await screen.findByTestId('settings-fixed-section');
    expect(screen.getByTestId('settings-adjustable-section')).toBeInTheDocument();
    expect(screen.getByTestId('settings-global-section')).toBeInTheDocument();
    expect(screen.queryByTestId('global-threads-input')).not.toBeInTheDocument();
    expect(screen.queryByTestId('global-saves-dir-input')).not.toBeInTheDocument();

    cleanup();

    const { client: webNoSave } = createMockGameClient({
      capabilities: { supportsThreads: false, supportsCustomSavesDir: false },
      settingsView: { hasSession: false, fixed: null, adjustable: null },
    });

    renderWithProviders(webNoSave, createElement(ConfiguracoesScreen));
    await screen.findByTestId('settings-no-save-notice');
    expect(screen.queryByTestId('settings-fixed-section')).not.toBeInTheDocument();
    expect(screen.queryByTestId('settings-adjustable-section')).not.toBeInTheDocument();
    expect(screen.getByTestId('settings-global-section')).toBeInTheDocument();
    expect(screen.queryByTestId('global-threads-input')).not.toBeInTheDocument();
    expect(screen.queryByTestId('global-saves-dir-input')).not.toBeInTheDocument();
  });

  it('Worker persiste configuracoes globais no armazenamento local e ignora campos desktop', async () => {
    const fakeIdb = createFakeSettingsIdb();
    const settingsStorage = new IdbSettingsStorage({ indexedDB: fakeIdb.factory });

    await handleRequest(
      {
        id: 1,
        method: 'settings_set_json',
        payload: JSON.stringify({
          language: 'pt-BR',
          theme: 'light',
          fontScale: 1.125,
          liveSpeed: 2,
          threads: 8,
          savesDir: '/nao-persistir-na-web',
        }),
      },
      { wasm: null, settingsStorage },
    );

    // Nova instancia de storage apontando para o mesmo IndexedDB recupera o valor persistido
    const reopenedStorage = new IdbSettingsStorage({ indexedDB: fakeIdb.factory });
    const res = await handleRequest(
      { id: 2, method: 'settings_get_json' },
      { wasm: null, settingsStorage: reopenedStorage },
    );
    expect(JSON.parse(res.payload ?? '{}')).toEqual({
      language: 'pt-BR',
      theme: 'light',
      fontScale: 1.125,
      liveSpeed: 2,
    });
  });
});

describe('SobreScreen', () => {
  it('exibe versao, pack_id, licenca oficial MIT OR Apache-2.0 e link do repositorio', async () => {
    const { client } = createMockGameClient({
      capabilities: { supportsThreads: false, supportsCustomSavesDir: false },
      settingsView: { hasSession: false, fixed: null, adjustable: null },
      appInfo: { appVersion: '0.1.0', packId: 'sample-2027', platform: 'web' },
    });

    renderWithProviders(client, createElement(SobreScreen));

    expect(await screen.findByTestId('app-version')).toHaveTextContent('0.1.0');
    expect(screen.getByTestId('pack-id')).toHaveTextContent('sample-2027');
    expect(screen.getByTestId('app-license')).toHaveTextContent('MIT OR Apache-2.0');

    const repoLink = screen.getByTestId('app-repository-link') as HTMLAnchorElement;
    expect(repoLink).toHaveAttribute('href', 'https://github.com/SawCunhaOS/UaiFoot');
    expect(repoLink).toHaveAttribute('rel', 'noopener noreferrer');

    cleanup();

    const { client: noPackClient } = createMockGameClient({
      capabilities: { supportsThreads: true, supportsCustomSavesDir: true },
      settingsView: { hasSession: false, fixed: null, adjustable: null },
      appInfo: { appVersion: '0.1.0', packId: null, platform: 'desktop' },
    });

    renderWithProviders(noPackClient, createElement(SobreScreen));
    expect(await screen.findByTestId('pack-id')).toHaveTextContent('sem-pack');
    expect(screen.getByTestId('app-license')).toHaveTextContent('MIT OR Apache-2.0');
  });
});
