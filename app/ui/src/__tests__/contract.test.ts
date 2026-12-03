import { createElement } from 'react';
import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { GameClientContext } from '@/client/GameClient';
import { TauriClient } from '@/client/TauriClient';
import {
  WorkerClient,
  type WorkerLike,
  type WorkerRequest,
  type WorkerResponse,
} from '@/client/WorkerClient';
import { handleRequest, type WasmBindings } from '@/client/worker';
import {
  GameClientError,
  type AboutView,
  type HomeView,
  type CalendarView,
  type OffersView,
  type NewGameRequest,
  type UserCommand,
  type ViewKey,
} from '@/client/types';
import { SobreScreen } from '@/screens/sobre/SobreScreen';

interface MockWorkerHarness {
  worker: WorkerLike;
  emitMessageError: () => void;
  emitError: (message: string) => void;
}

function createMockWorkerHarness(
  responder: (req: WorkerRequest) => WorkerResponse | 'hang' | 'throw',
): MockWorkerHarness {
  const messageListeners: Array<(ev: MessageEvent<WorkerResponse>) => void> = [];
  const errorListeners: Array<(ev: ErrorEvent) => void> = [];
  const messageErrorListeners: Array<(ev: MessageEvent) => void> = [];
  return {
    worker: {
      postMessage(req: WorkerRequest) {
        const outcome = responder(req);
        if (outcome === 'throw') {
          throw new Error('DataCloneError simulado');
        }
        if (outcome === 'hang') {
          return;
        }
        queueMicrotask(() => {
          for (const fn of messageListeners) {
            fn({ data: outcome } as MessageEvent<WorkerResponse>);
          }
        });
      },
      addEventListener(type, listener) {
        if (type === 'message') {
          messageListeners.push(listener as (ev: MessageEvent<WorkerResponse>) => void);
        } else if (type === 'error') {
          errorListeners.push(listener as (ev: ErrorEvent) => void);
        } else if (type === 'messageerror') {
          messageErrorListeners.push(listener as (ev: MessageEvent) => void);
        }
      },
    },
    emitMessageError() {
      for (const fn of messageErrorListeners) {
        fn({} as MessageEvent);
      }
    },
    emitError(message: string) {
      for (const fn of errorListeners) {
        fn({ message } as ErrorEvent);
      }
    },
  };
}

function createMockWorker(responder: (req: WorkerRequest) => WorkerResponse): WorkerLike {
  return createMockWorkerHarness(responder).worker;
}

describe('Contrato GameClient (TauriClient vs WorkerClient)', () => {
  it('player leva o mesmo id pelos dois transportes', async () => {
    const raw = JSON.stringify({ id: 7 });
    const tauri = new TauriClient(async (cmd, args) => {
      expect(cmd).toBe('player_json');
      expect(args).toEqual({ playerId: 7 });
      return raw as never;
    });
    const worker = new WorkerClient(() =>
      createMockWorker((req) => {
        expect(req.method).toBe('player_json');
        expect(req.payload).toBe('7');
        return { id: req.id, ok: true, payload: raw };
      }),
    );
    expect(await tauri.jogo.player(7)).toEqual(await worker.jogo.player(7));
  });

  it('calendar leva o mesmo CalendarRequest pelos dois transportes', async () => {
    const request = { year: 2027, month: 3, scope: 'allCompetitions' } as const;
    const raw = JSON.stringify({ ...request, today: null, hasClub: false, days: [], upcoming: [] });
    const tauri = new TauriClient(async (cmd, args) => {
      expect(cmd).toBe('calendar_json');
      expect(args).toEqual({ request });
      return raw as never;
    });
    const worker = new WorkerClient(() =>
      createMockWorker((req) => {
        expect(req.method).toBe('calendar_json');
        expect(JSON.parse(req.payload ?? '')).toEqual(request);
        return { id: req.id, ok: true, payload: raw };
      }),
    );
    expect(await tauri.jogo.calendar(request)).toEqual(await worker.jogo.calendar(request));
  });

  it('entrega strings JSON byte-a-byte identicas para a mesma View nas duas plataformas', async () => {
    const viewFixtures: Record<ViewKey, string> = {
      matchLive: 'null',
      about: JSON.stringify({
        appVersion: '0.1.0',
        packId: 'sample-2027',
        hasSession: true,
        currentDate: '2026-11-29',
        seed: '18446744073709551615',
      } satisfies AboutView),
      home: JSON.stringify({
        currentDate: '2026-11-29',
        club: {
          id: 1,
          name: 'Jatoba Rubro',
          escudo: { type: 'pack', data: { packId: 'sample-2027', slug: 'jatoba' } },
        },
        nextMatch: null,
        confidence: { board: 61, fans: 47, goal: null },
        mainStandings: null,
        feed: [],
      } satisfies HomeView),
      preMatch: 'null',
      inbox: JSON.stringify({
        hasSession: true,
        items: [],
        pendingCount: 3,
        urgentCount: 1,
        blockingCount: 1,
      }),
      calendar: JSON.stringify({
        today: '2026-11-29',
        hasClub: false,
        year: 2026,
        month: 11,
        scope: 'myClub',
        days: [],
        upcoming: [],
      } satisfies CalendarView),
      career: JSON.stringify({
        hasSession: true,
        packId: 'sample-2027',
        coachName: 'Guimar Mardeto',
      }),
      offers: JSON.stringify({
        mode: 'carreira',
        currentDate: '2026-11-29',
        hasClub: false,
        offers: [],
        awaitingNextBatch: true,
        pendingResponse: false,
        freeClubs: [],
        divisions: [],
        states: [],
      } satisfies OffersView),
      settings: JSON.stringify({
        hasSession: true,
        fixed: {
          packId: 'sample-2027',
          seed: '18446744073709551615',
          modo: 'carreira',
          selecaoAlvo: 'Brasil',
        },
        adjustable: {
          varPorCompeticao: [],
          caos: 50,
          interrupcoes: [],
          autosaveDias: 7,
        },
      }),
      seasonEnd: JSON.stringify({
        hasSeasonEnd: false,
        seasonYear: null,
        nextSeasonYear: null,
        boardEvaluation: null,
        competitions: [],
        bestPlayer: null,
        teamOfTheSeason: [],
      }),
      dismissal: JSON.stringify({
        active: false,
        clubId: null,
        club: null,
        date: null,
        severanceCents: 0,
        reputationBefore: 0,
        reputationAfter: 0,
        reputationDelta: 0,
        reasonKey: '',
        seed: 0,
      }),
      squad: JSON.stringify({ clubId: null, clubName: null, professionals: [], youth: [] }),
      tactics: JSON.stringify({ clubId: null, grid: [], players: [] }),
    };

    const tauri = new TauriClient(async (cmd, args) => {
      expect(cmd).toBe('view_json');
      const key = args?.key as ViewKey;
      return viewFixtures[key] as never;
    });

    const worker = new WorkerClient(() =>
      createMockWorker((req) => {
        expect(req.method).toBe('view_json');
        const key = JSON.parse(req.payload ?? '""') as ViewKey;
        return { id: req.id, ok: true, payload: viewFixtures[key] };
      }),
    );

    for (const key of [
      'about',
      'home',
      'inbox',
      'calendar',
      'career',
      'offers',
      'settings',
      'seasonEnd',
      'dismissal',
      'squad',
      'tactics',
      'preMatch',
      'matchLive',
    ] as const) {
      const [tauriRaw, workerRaw] = await Promise.all([
        tauri.jogo.viewRaw(key),
        worker.jogo.viewRaw(key),
      ]);
      expect(tauriRaw).toBe(workerRaw);

      const [tauriDto, workerDto] = await Promise.all([
        tauri.jogo.view(key),
        worker.jogo.view(key),
      ]);
      expect(tauriDto).toEqual(workerDto);
    }

    expect(await worker.jogo.view('preMatch')).toBeNull();
    expect(await tauri.jogo.view('preMatch')).toBeNull();
    const about = await worker.jogo.view('about');
    expect(about.seed).toBe('18446744073709551615');
    const home = await tauri.jogo.view('home');
    expect(home.club?.name).toBe('Jatoba Rubro');
    expect(home.confidence).toEqual({ board: 61, fans: 47, goal: null });
  });

  it('cobre jogo (newGame/send), saves (list/load/exportBytes) e settings (get/set) com args/payloads exatos', async () => {
    const tauriLog: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
    const workerLog: WorkerRequest[] = [];
    const expectedBytes = new Uint8Array([0x55, 0x41, 0x49, 0x01]);

    const tauri = new TauriClient(async (cmd, args) => {
      tauriLog.push(args ? { cmd, args } : { cmd });
      switch (cmd) {
        case 'app_info_json':
          return JSON.stringify({ appVersion: '0.1.0', packId: 'sample-2027', platform: 'desktop' }) as never;
        case 'saves_list_json':
          return JSON.stringify([
            { id: 'slot-1', name: 'Carreira 1', updatedAtIso: '2026-11-29T12:00:00Z', packId: 'sample-2027' },
          ]) as never;
        case 'saves_export_bytes':
          return Array.from(expectedBytes) as never;
        case 'settings_get_json':
          return JSON.stringify({ theme: 'dark', fontScale: 1 }) as never;
        default:
          return undefined as never;
      }
    });

    const worker = new WorkerClient(() =>
      createMockWorker((req) => {
        workerLog.push(req);
        switch (req.method) {
          case 'app_info_json':
            return {
              id: req.id,
              ok: true,
              payload: JSON.stringify({ appVersion: '0.1.0', packId: 'sample-2027', platform: 'web' }),
            };
          case 'saves_list_json':
            return {
              id: req.id,
              ok: true,
              payload: JSON.stringify([
                { id: 'slot-1', name: 'Carreira 1', updatedAtIso: '2026-11-29T12:00:00Z', packId: 'sample-2027' },
              ]),
            };
          case 'saves_export_bytes':
            return { id: req.id, ok: true, bytes: expectedBytes };
          case 'settings_get_json':
            return { id: req.id, ok: true, payload: JSON.stringify({ theme: 'dark', fontScale: 1 }) };
          default:
            return { id: req.id, ok: true };
        }
      }),
    );

    const newGameCfg: NewGameRequest = { packId: 'sample-2027', seed: '42', modo: 'carreira' };
    const cmd: UserCommand = { type: 'responderInbox', data: { itemId: 1, opcaoId: 0 } };
    const nextSettings = { theme: 'light' as const, fontScale: 1.15 };

    await Promise.all([tauri.jogo.newGame(newGameCfg), worker.jogo.newGame(newGameCfg)]);
    await Promise.all([tauri.jogo.send(cmd), worker.jogo.send(cmd)]);

    const [tauriSaves, workerSaves] = await Promise.all([tauri.saves.list(), worker.saves.list()]);
    expect(tauriSaves).toEqual(workerSaves);
    expect(tauriSaves).toHaveLength(1);

    await Promise.all([tauri.saves.load('slot-1'), worker.saves.load('slot-1')]);

    const [tauriBytes, workerBytes] = await Promise.all([
      tauri.saves.exportBytes('slot-1'),
      worker.saves.exportBytes('slot-1'),
    ]);
    expect(Array.from(tauriBytes)).toEqual(Array.from(expectedBytes));
    expect(Array.from(workerBytes)).toEqual(Array.from(expectedBytes));

    const [tauriSettings, workerSettings] = await Promise.all([
      tauri.settings.get(),
      worker.settings.get(),
    ]);
    expect(tauriSettings).toEqual(workerSettings);

    await Promise.all([tauri.settings.set(nextSettings), worker.settings.set(nextSettings)]);

    expect(tauriLog).toContainEqual({
      cmd: 'new_game_json',
      args: { reqJson: JSON.stringify(newGameCfg) },
    });
    expect(tauriLog).toContainEqual({
      cmd: 'send_command_json',
      args: { cmdJson: JSON.stringify(cmd) },
    });
    expect(tauriLog).toContainEqual({ cmd: 'saves_load', args: { id: 'slot-1' } });
    expect(tauriLog).toContainEqual({ cmd: 'saves_export_bytes', args: { id: 'slot-1' } });
    expect(tauriLog).toContainEqual({
      cmd: 'settings_set_json',
      args: { nextJson: JSON.stringify(nextSettings) },
    });

    expect(workerLog).toContainEqual(
      expect.objectContaining({ method: 'new_game_json', payload: JSON.stringify(newGameCfg) }),
    );
    expect(workerLog).toContainEqual(
      expect.objectContaining({ method: 'send_command_json', payload: JSON.stringify(cmd) }),
    );
    expect(workerLog).toContainEqual(
      expect.objectContaining({ method: 'saves_load', payload: 'slot-1' }),
    );
    expect(workerLog).toContainEqual(
      expect.objectContaining({ method: 'saves_export_bytes', payload: 'slot-1' }),
    );
    expect(workerLog).toContainEqual(
      expect.objectContaining({
        method: 'settings_set_json',
        payload: JSON.stringify(nextSettings),
      }),
    );
  });

  it('rejeita com GameClientError tipado quando o transporte, resposta binaria, postMessage ou messageerror falha', async () => {
    const failingTauri = new TauriClient(async () => {
      throw new Error('motor indisponivel');
    });
    await expect(failingTauri.jogo.appInfo()).rejects.toBeInstanceOf(GameClientError);

    const malformedTauri = new TauriClient(async () => '{json-invalido' as never);
    await expect(malformedTauri.jogo.view('about')).rejects.toMatchObject({
      name: 'GameClientError',
      code: 'invalid_response',
    });

    const badBytesTauri = new TauriClient(async () => 'nao-e-array' as never);
    await expect(badBytesTauri.saves.exportBytes('slot-1')).rejects.toMatchObject({
      name: 'GameClientError',
      code: 'invalid_response',
    });

    const failingWorker = new WorkerClient(() =>
      createMockWorker((req) => ({
        id: req.id,
        ok: false,
        code: 'engine',
        message: 'erro simulado',
        logs: ['ERROR falha'],
      })),
    );
    await expect(failingWorker.jogo.appInfo()).rejects.toMatchObject({
      name: 'GameClientError',
      code: 'engine',
      message: 'erro simulado',
    });

    const missingPayloadWorker = new WorkerClient(() =>
      createMockWorker((req) => ({ id: req.id, ok: true })),
    );
    await expect(missingPayloadWorker.jogo.appInfoRaw()).rejects.toMatchObject({
      name: 'GameClientError',
      code: 'invalid_response',
    });
    await expect(missingPayloadWorker.saves.exportBytes('slot-1')).rejects.toMatchObject({
      name: 'GameClientError',
      code: 'invalid_response',
    });

    const throwingPostMessageWorker = new WorkerClient(
      () => createMockWorkerHarness(() => 'throw').worker,
    );
    await expect(throwingPostMessageWorker.jogo.appInfo()).rejects.toMatchObject({
      name: 'GameClientError',
      code: 'transport',
      message: 'DataCloneError simulado',
    });

    const harness = createMockWorkerHarness(() => 'hang');
    const messageErrorWorker = new WorkerClient(() => harness.worker);
    const pendingPromise = messageErrorWorker.jogo.appInfo();
    harness.emitMessageError();
    await expect(pendingPromise).rejects.toMatchObject({
      name: 'GameClientError',
      code: 'serialization',
    });
  });

  it('exibe versao, pack_id ativo, fallback sem-pack e erro tratado na SobreScreen', async () => {
    const renderSobre = (client: TauriClient) => {
      const queryClient = new QueryClient({
        defaultOptions: { queries: { retry: false } },
      });
      return render(
        createElement(
          GameClientContext.Provider,
          { value: client },
          createElement(QueryClientProvider, { client: queryClient }, createElement(SobreScreen)),
        ),
      );
    };

    const withPack = renderSobre(
      new TauriClient(async () =>
        JSON.stringify({ appVersion: '0.1.0', packId: 'sample-2027', platform: 'desktop' }) as never,
      ),
    );
    expect(await screen.findByTestId('app-version')).toHaveTextContent('0.1.0');
    expect(screen.getByTestId('pack-id')).toHaveTextContent('sample-2027');
    withPack.unmount();

    const withoutPack = renderSobre(
      new TauriClient(async () =>
        JSON.stringify({ appVersion: '0.1.0', packId: null, platform: 'web' }) as never,
      ),
    );
    expect(await screen.findByTestId('app-version')).toHaveTextContent('0.1.0');
    expect(screen.getByTestId('pack-id')).toHaveTextContent('sem-pack');
    withoutPack.unmount();

    const withError = renderSobre(
      new TauriClient(async () => {
        throw new Error('transporte indisponivel');
      }),
    );
    expect(await screen.findByRole('alert')).toHaveTextContent('transporte indisponivel');
    withError.unmount();
  });
});

describe('previewNewGame e settings.update nos clients reais', () => {
  const preview = {
    previsao: { reputacao: 1200, soma: 30 },
    competicoes: [{ id: 'serie-d', nome: 'Série D', varDisponivel: true }],
  };
  const req: NewGameRequest = { packId: 'sample-2027', seed: '42', modo: 'livre' };

  it('previewNewGame usa preview_new_game_json/reqJson e faz parse do JSON nos dois clients', async () => {
    const calls: Array<{ cmd: string; args?: Record<string, unknown> }> = [];
    const tauri = new TauriClient(async (cmd, args) => {
      calls.push({ cmd, ...(args ? { args } : {}) });
      return JSON.stringify(preview) as never;
    });
    const sent: WorkerRequest[] = [];
    const worker = new WorkerClient(() =>
      createMockWorker((r) => {
        sent.push(r);
        return { id: r.id, ok: true, payload: JSON.stringify(preview) };
      }),
    );
    expect(await tauri.jogo.previewNewGame(req)).toEqual(preview);
    expect(await worker.jogo.previewNewGame?.(req)).toEqual(preview);
    expect(calls).toEqual([
      { cmd: 'preview_new_game_json', args: { reqJson: JSON.stringify(req) } },
    ]);
    expect(sent[0]).toMatchObject({
      method: 'preview_new_game_json',
      payload: JSON.stringify(req),
    });
  });

  it('TauriClient.settings.update preserva threads/savesDir e limpa threads com undefined', async () => {
    const stored = { language: 'pt-BR', theme: 'dark', fontScale: 1, liveSpeed: 1, threads: 4, savesDir: '/saves' };
    const sets: Array<Record<string, unknown>> = [];
    const tauri = new TauriClient(async (cmd, args) => {
      if (cmd === 'settings_get_json') return JSON.stringify(stored) as never;
      if (cmd === 'settings_set_json') sets.push(JSON.parse(args?.nextJson as string));
      return undefined as never;
    });
    await tauri.settings.update({ theme: 'light' });
    expect(sets[0]).toMatchObject({ theme: 'light', threads: 4, savesDir: '/saves' });
    await tauri.settings.update({ threads: undefined });
    expect(sets[1]).not.toHaveProperty('threads');
    expect(sets[1]).toMatchObject({ savesDir: '/saves' });
  });

  it('WorkerClient.settings.update descarta threads e savesDir', async () => {
    const sets: Array<Record<string, unknown>> = [];
    const worker = new WorkerClient(() =>
      createMockWorker((r) => {
        if (r.method === 'settings_get_json') {
          return {
            id: r.id,
            ok: true,
            payload: JSON.stringify({ theme: 'dark', fontScale: 1, threads: 4, savesDir: '/saves' }),
          };
        }
        if (r.method === 'settings_set_json') sets.push(JSON.parse(r.payload ?? '{}'));
        return { id: r.id, ok: true };
      }),
    );
    await worker.settings.update({ theme: 'light', threads: 8, savesDir: '/outra' });
    expect(sets[0]).toMatchObject({ theme: 'light' });
    expect(sets[0]).not.toHaveProperty('threads');
    expect(sets[0]).not.toHaveProperty('savesDir');
  });

  it('mantem paridade de bugReport.generate e recover entre TauriClient e WorkerClient', async () => {
    const tauri = new TauriClient(async (cmd) => {
      if (cmd === 'generate_bug_report') {
        return JSON.stringify({
          path: '/saves/uaifoot-bug-20261202-180000.zip',
          fileName: 'uaifoot-bug-20261202-180000.zip',
          includedAutosave: false,
          includedReplay: true,
          includedLogs: true,
        }) as never;
      }
      return '{}' as never;
    });

    const downloads: string[] = [];
    const worker = new WorkerClient({
      workerFactory: () =>
        createMockWorker((r) => {
          if (r.method === 'bug_report_collect') {
            return {
              id: r.id,
              ok: true,
              payload: JSON.stringify({ replayJson: '[]', logs: ['INFO ok'] }),
            };
          }
          return { id: r.id, ok: true };
        }),
      downloadFile: (fileName) => {
        downloads.push(fileName);
      },
    });

    const [tauriReport, workerReport] = await Promise.all([
      tauri.bugReport.generate(['INFO ok']),
      worker.bugReport.generate(['INFO ok']),
    ]);

    expect(tauriReport.fileName).toMatch(/^uaifoot-bug-.*\.zip$/);
    expect(workerReport.fileName).toMatch(/^uaifoot-bug-.*\.zip$/);
    expect(tauriReport.includedReplay).toBe(true);
    expect(workerReport.includedReplay).toBe(true);
    expect(tauriReport.includedLogs).toBe(true);
    expect(workerReport.includedLogs).toBe(true);
    expect(downloads).toEqual([workerReport.fileName]);

    await expect(tauri.recover()).resolves.toBeUndefined();
    await expect(worker.recover()).resolves.toBeUndefined();
  });
});

describe('match_step_json nos dois transportes (Story 7.7)', () => {
  it('matchStep leva o mesmo until e faz o mesmo parse', async () => {
    const raw = JSON.stringify({ type: 'injury', data: { playerId: 7, days: 3 } });
    const until = { type: 'minutes', data: 1 } as const;
    const tauri = new TauriClient(async (cmd, args) => {
      expect(cmd).toBe('match_step_json');
      expect(args).toEqual({ untilJson: JSON.stringify(until) });
      return raw as never;
    });
    const worker = new WorkerClient(() =>
      createMockWorker((req) => {
        expect(req.method).toBe('match_step_json');
        expect(req.payload).toBe(JSON.stringify(until));
        return { id: req.id, ok: true, payload: raw };
      }),
    );
    await expect(tauri.jogo.matchStep!(until)).resolves.toEqual(JSON.parse(raw));
    await expect(worker.jogo.matchStep!(until)).resolves.toEqual(JSON.parse(raw));
  });

  it('o worker despacha match_step_json ao wasm', async () => {
    const match_step_json = vi.fn(() => '{"type":"played"}');
    const wasm = { match_step_json } as unknown as WasmBindings;
    const req = { id: 1, method: 'match_step_json', payload: '{"type":"end"}' } as const;
    await expect(handleRequest(req, { wasm })).resolves.toEqual({ payload: '{"type":"played"}' });
    expect(match_step_json).toHaveBeenCalledWith('{"type":"end"}');
    await expect(handleRequest(req, { wasm: null })).rejects.toThrow();
  });
});

describe('TauriClient: avanço e autosave (Story 6.10)', () => {
  it('invoca advance_step_json e save_autosave e faz parse do passo', async () => {
    const step = { date: '2026-03-02', autosaveDue: true, stop: 'interrupt', transition: null };
    const calls: string[] = [];
    const tauri = new TauriClient(async (cmd) => {
      calls.push(cmd);
      return JSON.stringify(step) as never;
    });
    await expect(tauri.jogo.advanceStep()).resolves.toEqual(step);
    await expect(tauri.jogo.autosave()).resolves.toBeUndefined();
    expect(calls).toEqual(['advance_step_json', 'save_autosave']);
  });
});
