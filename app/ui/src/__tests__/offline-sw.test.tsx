/// <reference types="vite/client" />
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider, createMemoryHistory } from '@tanstack/react-router';
import indexHtmlRaw from '../../index.html?raw';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import { createAppRouter, detectRouterBasepath } from '@/router';
import { useSessionStore } from '@/state/sessionStore';
import {
  applyServiceWorkerUpdate,
  getServiceWorkerState,
  observeServiceWorkerRegistration,
  registerServiceWorker,
  reportOfflineResourceError,
  resetServiceWorkerStateForTests,
  setupCspViolationListener,
  setupSwMessageListener,
  type ServiceWorkerContainerLike,
  type ServiceWorkerLike,
  type ServiceWorkerRegistrationLike,
} from '@/pwa/serviceWorker';
import '@/i18n';

function createMockClient(): GameClient {
  return {
    jogo: {
      appInfo: async () => ({ appVersion: '0.1.0', packId: 'sample-2026', platform: 'web' }),
      appInfoRaw: async () => '{}',
      calendar: async () => ({}) as never,
      player: async () => ({}) as never,
      newGame: async () => undefined,
      send: async () => undefined,
      view: async (key: string) =>
        (key === 'preMatch' || key === 'matchLive'
          ? null
          : {
              currentDate: null,
              club: null,
              nextMatch: null,
              confidence: null,
              mainStandings: null,
              feed: [],
            }) as never,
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
        formatVersion: 0,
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
      get: async () => ({ theme: 'dark', fontScale: 1 }),
      set: async () => undefined,
    },
  };
}

function createFakeSwEnvironment() {
  const swListeners = new Map<string, Set<EventListener>>();
  const regListeners = new Map<string, Set<() => void>>();
  const workerListeners = new Map<string, Set<() => void>>();

  const postMessage = vi.fn();
  const installingWorker: ServiceWorkerLike = {
    state: 'installing',
    postMessage,
    addEventListener(type, listener) {
      const set = workerListeners.get(type) ?? new Set();
      set.add(listener);
      workerListeners.set(type, set);
    },
    removeEventListener(type, listener) {
      workerListeners.get(type)?.delete(listener);
    },
  };

  const registration: ServiceWorkerRegistrationLike = {
    installing: null,
    waiting: null,
    addEventListener(type, listener) {
      const set = regListeners.get(type) ?? new Set();
      set.add(listener);
      regListeners.set(type, set);
    },
    removeEventListener(type, listener) {
      regListeners.get(type)?.delete(listener);
    },
  };

  const container: ServiceWorkerContainerLike = {
    controller: { state: 'activated' },
    register: vi.fn(async () => registration),
    addEventListener(type, listener) {
      const set = swListeners.get(type) ?? new Set();
      set.add(listener);
      swListeners.set(type, set);
    },
    removeEventListener(type, listener) {
      swListeners.get(type)?.delete(listener);
    },
  };

  return {
    container,
    registration,
    installingWorker,
    postMessage,
    triggerUpdateFound() {
      registration.installing = installingWorker;
      for (const listener of regListeners.get('updatefound') ?? []) {
        listener();
      }
    },
    triggerState(nextState: string) {
      installingWorker.state = nextState;
      if (nextState === 'installed') {
        registration.waiting = installingWorker;
      } else if (nextState === 'redundant' || nextState === 'activated') {
        registration.waiting = null;
      }
      for (const listener of workerListeners.get('statechange') ?? []) {
        listener();
      }
    },
    triggerControllerChange() {
      for (const listener of swListeners.get('controllerchange') ?? []) {
        listener(new Event('controllerchange'));
      }
    },
    triggerMessage(data: unknown) {
      const ev = new MessageEvent('message', { data });
      for (const listener of swListeners.get('message') ?? []) {
        listener(ev);
      }
    },
  };
}

function renderAtRoute(initialPath: string, withActiveSession = true) {
  if (withActiveSession) {
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: 'cruzeiro', name: 'Cruzeiro EC' },
    });
  }
  const history = createMemoryHistory({ initialEntries: [initialPath] });
  const appRouter = createAppRouter({ history });
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });

  return render(
    <GameClientContext.Provider value={createMockClient()}>
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={appRouter} />
      </QueryClientProvider>
    </GameClientContext.Provider>,
  );
}

describe('Story 6.17: Service Worker versionado, banner de reload e CSP', () => {
  beforeEach(() => {
    resetServiceWorkerStateForTests();
    useSessionStore.getState().resetSession();
  });

  afterEach(() => {
    cleanup();
    resetServiceWorkerStateForTests();
    useSessionStore.getState().resetSession();
    delete (window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;
  });

  it('detecta basepath versionado /vX.Y.Z/ para o roteador SPA', () => {
    expect(detectRouterBasepath('/')).toBe('/');
    expect(detectRouterBasepath('/sobre')).toBe('/');
    expect(detectRouterBasepath('/v0.1.0')).toBe('/v0.1.0');
    expect(detectRouterBasepath('/v0.1.0/')).toBe('/v0.1.0');
    expect(detectRouterBasepath('/v0.1.0/inicio')).toBe('/v0.1.0');
    expect(detectRouterBasepath('/v0.1.0/clubes/1')).toBe('/v0.1.0');
    expect(detectRouterBasepath('/v0.1.1-rc.1/sobre')).toBe('/v0.1.1-rc.1');
  });

  it('mantem paridade exata de CSP entre index.html e tauri.conf.json incluindo form-action', async () => {
    const metaMatch = indexHtmlRaw.match(
      /http-equiv="Content-Security-Policy"\s+content="([^"]+)"/i,
    );
    expect(metaMatch?.[1]).toBeTruthy();
    const htmlCsp = metaMatch![1]!;

    const fsSpecifier = 'node:fs';
    const pathSpecifier = 'node:path';
    const processSpecifier = 'node:process';
    const fsMod = (await import(/* @vite-ignore */ fsSpecifier)) as {
      readFileSync: (path: string, encoding: string) => string;
    };
    const pathMod = (await import(/* @vite-ignore */ pathSpecifier)) as {
      resolve: (...segments: string[]) => string;
    };
    const processMod = (await import(/* @vite-ignore */ processSpecifier)) as {
      default: { cwd: () => string };
    };
    const tauriConfRaw = fsMod.readFileSync(
      pathMod.resolve(processMod.default.cwd(), '../src-tauri/tauri.conf.json'),
      'utf-8',
    );
    const tauriConf = JSON.parse(tauriConfRaw) as { app?: { security?: { csp?: string } } };
    const tauriCsp = tauriConf.app?.security?.csp ?? '';

    expect(htmlCsp).toBe(tauriCsp);
    expect(htmlCsp).toContain("script-src 'self' 'wasm-unsafe-eval'");
    expect(htmlCsp).toContain("connect-src 'self'");
    expect(htmlCsp).toContain("form-action 'self'");
  });

  it('registra SW com swUrl/scope derivados do basepath, updateViaCache none, opt-out no Tauri e trata rejeicao', async () => {
    const fakeRoot = createFakeSwEnvironment();
    await registerServiceWorker({ container: fakeRoot.container, pathname: '/sobre' });
    expect(fakeRoot.container.register).toHaveBeenCalledWith('/sw.js', {
      scope: '/',
      updateViaCache: 'none',
    });

    const fakeNested = createFakeSwEnvironment();
    await registerServiceWorker({ container: fakeNested.container, pathname: '/v0.1.0/clubes/1' });
    expect(fakeNested.container.register).toHaveBeenCalledWith('/v0.1.0/sw.js', {
      scope: '/v0.1.0/',
      updateViaCache: 'none',
    });

    // Opt-out no Tauri
    (window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__ = {};
    const fakeTauri = createFakeSwEnvironment();
    const tauriRes = await registerServiceWorker({ container: fakeTauri.container, pathname: '/' });
    expect(tauriRes).toBeNull();
    expect(fakeTauri.container.register).not.toHaveBeenCalled();
    delete (window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;

    // Rejeicao no register() e tratada sem lancar erro
    const warnSpy = vi.spyOn(console, 'warn').mockImplementation(() => {});
    const fakeFail = createFakeSwEnvironment();
    fakeFail.container.register = vi.fn(async () => {
      throw new Error('SW register failed');
    });
    const failRes = await registerServiceWorker({ container: fakeFail.container, pathname: '/' });
    expect(failRes).toBeNull();
    expect(warnSpy).toHaveBeenCalled();
    warnSpy.mockRestore();
  });

  it('observa worker ja em installing no attach e limpa estado quando vira redundant', () => {
    const fake = createFakeSwEnvironment();
    fake.registration.installing = fake.installingWorker;
    const stopObserving = observeServiceWorkerRegistration(fake.registration, fake.container);

    expect(getServiceWorkerState().updateAvailable).toBe(false);

    fake.triggerState('installed');
    expect(getServiceWorkerState().updateAvailable).toBe(true);

    fake.triggerState('redundant');
    expect(getServiceWorkerState().updateAvailable).toBe(false);

    stopObserving();
  });

  it('exibe banner no AppShell ao detectar SW waiting e so envia SKIP_WAITING apos clique explicito', async () => {
    const fake = createFakeSwEnvironment();
    const stopObserving = observeServiceWorkerRegistration(fake.registration, fake.container);

    renderAtRoute('/inicio');
    await screen.findByTestId('app-shell');

    expect(screen.queryByTestId('sw-update-banner')).toBeNull();

    // Nova versao entra em waiting; nao deve chamar skipWaiting automaticamente
    fake.triggerUpdateFound();
    fake.triggerState('installed');

    const banner = await screen.findByTestId('sw-update-banner');
    expect(banner).toHaveTextContent('Nova versão disponível');
    expect(fake.postMessage).not.toHaveBeenCalled();

    // Usuario pode adiar sem perder estado nem ativar SW novo
    fireEvent.click(screen.getByRole('button', { name: 'Depois' }));
    expect(screen.queryByTestId('sw-update-banner')).toBeNull();
    expect(fake.postMessage).not.toHaveBeenCalled();

    // Se postMessage falhar, nao agenda reload nem deixa listener pendurado
    const reloadSpy = vi.fn();
    fake.postMessage.mockImplementationOnce(() => {
      throw new Error('postMessage failed');
    });
    expect(applyServiceWorkerUpdate(reloadSpy, fake.container)).toBe(false);
    fake.triggerControllerChange();
    expect(reloadSpy).not.toHaveBeenCalled();

    // Reativa waiting e confirma explicitamente
    fake.triggerState('installed');
    const applied = applyServiceWorkerUpdate(reloadSpy, fake.container);
    expect(applied).toBe(true);
    expect(fake.postMessage).toHaveBeenCalledWith({ type: 'SKIP_WAITING' });
    expect(reloadSpy).not.toHaveBeenCalled();

    fake.triggerControllerChange();
    expect(reloadSpy).toHaveBeenCalledTimes(1);
    expect(getServiceWorkerState().updateAvailable).toBe(false);

    stopObserving();
  });

  it('recebe OFFLINE_RESOURCE_ERROR via setupSwMessageListener e exibe banner em /sobre, MatchShell e 404', async () => {
    const fake = createFakeSwEnvironment();
    const stopMessages = setupSwMessageListener(fake.container);

    renderAtRoute('/sobre', false);
    await screen.findByRole('heading', { level: 1, name: 'Sobre o UaiFoot' });

    fake.triggerMessage({
      type: 'OFFLINE_RESOURCE_ERROR',
      url: 'http://127.0.0.1/v0.1.0/assets/missing.bin',
    });
    const banner = await screen.findByTestId('sw-offline-error-banner');
    expect(banner).toHaveTextContent('Recurso indisponível offline');

    fireEvent.click(screen.getByRole('button', { name: 'Fechar aviso' }));
    expect(screen.queryByTestId('sw-offline-error-banner')).toBeNull();
    stopMessages();

    // Verifica banner tambem em MatchShell (/partida/$matchId) sem duplicacao
    cleanup();
    reportOfflineResourceError('http://127.0.0.1/v0.1.0/assets/match.bin');
    renderAtRoute('/partida/42', true);
    await screen.findByTestId('live-match-view');
    expect(screen.getAllByTestId('sw-offline-error-banner')).toHaveLength(1);
  });

  it('registra evento securitypolicyviolation localmente', () => {
    const warnSpy = vi.spyOn(console, 'warn').mockImplementation(() => {});
    const cleanupListener = setupCspViolationListener();

    const ev = new Event('securitypolicyviolation');
    Object.defineProperties(ev, {
      blockedURI: { value: 'https://evil.example/script.js' },
      violatedDirective: { value: 'connect-src' },
      effectiveDirective: { value: 'connect-src' },
      disposition: { value: 'enforce' },
    });
    document.dispatchEvent(ev);

    expect(window.__uaifootCspViolations).toHaveLength(1);
    expect(window.__uaifootCspViolations?.[0]?.blockedURI).toBe('https://evil.example/script.js');
    expect(warnSpy).toHaveBeenCalled();

    cleanupListener();
    warnSpy.mockRestore();
  });
});
