import { createElement } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider, createMemoryHistory } from '@tanstack/react-router';
import '@/i18n';
import {
  GameClientContext,
  toHandledError,
  type BugReportResult,
  type GameClient,
} from '@/client/GameClient';
import { TauriClient, type TauriInvokeFn } from '@/client/TauriClient';
import {
  FATAL_ERROR_EVENT,
  WorkerClient,
  type WorkerLike,
  type WorkerRequest,
  type WorkerResponse,
} from '@/client/WorkerClient';
import { handleRequest, type WasmBindings } from '@/client/worker';
import type { IdbSaveStorage } from '@/client/idbStorage';
import {
  buildBugReportZip,
  formatBugReportFileName,
  parseStoreZipEntries,
} from '@/client/bugReportZip';
import { GameClientError } from '@/client/types';
import { AppErrorBoundary, ErrorReportScreen } from '@/components/ErrorReportScreen';
import { createAppRouter } from '@/router';

const DECODER = new TextDecoder();

class FakeWorker implements WorkerLike {
  readonly sent: WorkerRequest[] = [];
  terminated = false;
  private readonly messageListeners: Array<(ev: MessageEvent<WorkerResponse>) => void> = [];
  private readonly errorListeners: Array<(ev: ErrorEvent) => void> = [];
  private readonly messageErrorListeners: Array<(ev: MessageEvent) => void> = [];
  private readonly onPost: (req: WorkerRequest, worker: FakeWorker) => void;

  constructor(onPost: (req: WorkerRequest, worker: FakeWorker) => void) {
    this.onPost = onPost;
  }

  postMessage(message: WorkerRequest): void {
    this.sent.push(message);
    this.onPost(message, this);
  }

  addEventListener(type: 'message', listener: (ev: MessageEvent<WorkerResponse>) => void): void;
  addEventListener(type: 'error', listener: (ev: ErrorEvent) => void): void;
  addEventListener(type: 'messageerror', listener: (ev: MessageEvent) => void): void;
  addEventListener(type: string, listener: (...args: never[]) => void): void {
    if (type === 'message') {
      this.messageListeners.push(listener as (ev: MessageEvent<WorkerResponse>) => void);
    } else if (type === 'error') {
      this.errorListeners.push(listener as (ev: ErrorEvent) => void);
    } else if (type === 'messageerror') {
      this.messageErrorListeners.push(listener as (ev: MessageEvent) => void);
    }
  }

  terminate(): void {
    this.terminated = true;
  }

  emitMessage(data: WorkerResponse): void {
    const ev = { data } as MessageEvent<WorkerResponse>;
    for (const listener of this.messageListeners) {
      listener(ev);
    }
  }
}

describe('bugReportZip', () => {
  it('monta .zip com autosave, replay e log tracing quando autosave existe', () => {
    const autosave = new Uint8Array([0x55, 0x41, 0x49, 0x46, 1, 2, 3]);
    const built = buildBugReportZip({
      autosaveBytes: autosave,
      replayJson: '[{"action":"Advance"}]',
      tracingLogs: ['INFO dia 1', 'ERROR falha simulada'],
    });

    expect(built.includedAutosave).toBe(true);
    expect(built.includedReplay).toBe(true);
    expect(built.includedLogs).toBe(true);

    const entries = parseStoreZipEntries(built.bytes);
    expect([...entries.keys()]).toEqual(['autosave.uaifoot', 'replay.json', 'tracing.log']);
    expect(entries.get('autosave.uaifoot')).toEqual(autosave);
    expect(DECODER.decode(entries.get('replay.json'))).toBe('[{"action":"Advance"}]');
    expect(DECODER.decode(entries.get('tracing.log'))).toBe('INFO dia 1\nERROR falha simulada');
  });

  it('monta .zip sem autosave previo contendo apenas replay e tracing.log', () => {
    const built = buildBugReportZip({
      autosaveBytes: null,
      replayJson: '',
      tracingLogs: ['WARN antes do primeiro autosave'],
    });

    expect(built.includedAutosave).toBe(false);
    expect(built.includedReplay).toBe(true);
    expect(built.includedLogs).toBe(true);

    const entries = parseStoreZipEntries(built.bytes);
    expect([...entries.keys()]).toEqual(['replay.json', 'tracing.log']);
    expect(DECODER.decode(entries.get('replay.json'))).toBe('[]');
    expect(DECODER.decode(entries.get('tracing.log'))).toBe('WARN antes do primeiro autosave');
  });

  it('formata nome de arquivo deterministico em UTC', () => {
    const fixed = new Date(Date.UTC(2026, 11, 2, 17, 45, 9));
    expect(formatBugReportFileName(fixed)).toBe('uaifoot-bug-20261202-174509.zip');
  });
});

describe('GameClient error handling e relatorio de bug (TauriClient e WorkerClient)', () => {
  it('converte EngineError estruturado no TauriClient em GameClientError e AppHandledError i18n', async () => {
    const invokeMock: TauriInvokeFn = (async (cmd: string) => {
      if (cmd === 'send_command_json') {
        throw new Error(
          JSON.stringify({ kind: 'engine', message: 'EngineError::ComandoInvalido at line 42' }),
        );
      }
      if (cmd === 'generate_bug_report') {
        return JSON.stringify({
          path: '/saves/uaifoot-bug-20261202-174500.zip',
          fileName: 'uaifoot-bug-20261202-174500.zip',
          includedAutosave: true,
          includedReplay: true,
          includedLogs: true,
        } satisfies BugReportResult);
      }
      return '{}';
    }) as TauriInvokeFn;
    const tauri = new TauriClient(invokeMock);

    let caught: unknown;
    try {
      await tauri.jogo.send({ type: 'DefinirOpcao', data: { chave: 'x', valor: 'y' } } as never);
    } catch (err) {
      caught = err;
    }

    expect(caught).toBeInstanceOf(GameClientError);
    const handled = toHandledError(caught);
    expect(handled.code).toBe('engine_error');
    expect(handled.i18nKey).toBe('common:errors.engineError');
    expect(handled.canExportReport).toBe(true);

    const report = await tauri.bugReport.generate(['INFO contexto']);
    expect(report.path).toBe('/saves/uaifoot-bug-20261202-174500.zip');
    expect(report.includedAutosave).toBe(true);
  });

  it('trata panico no Web Worker, preserva logs, reinicia com seguranca e baixa .zip', async () => {
    const workers: FakeWorker[] = [];
    const downloaded: Array<{ fileName: string; bytes: Uint8Array }> = [];
    const autosavePayload = new Uint8Array([10, 20, 30, 40]);

    const client = new WorkerClient({
      workerFactory: () => {
        const w = new FakeWorker((req, worker) => {
          if (req.method === 'advance_step_json') {
            worker.emitMessage({
              id: req.id,
              ok: false,
              code: 'panic',
              message: 'panico: index out of bounds',
              logs: ['INFO dia 5', 'ERROR panico: index out of bounds'],
            });
          } else if (req.method === 'bug_report_collect') {
            worker.emitMessage({
              id: req.id,
              ok: true,
              payload: JSON.stringify({
                replayJson: '[{"action":"Advance"}]',
                logs: ['INFO dia 5'],
              }),
              bytes: autosavePayload,
            });
          } else if (req.method === 'app_info_json') {
            worker.emitMessage({
              id: req.id,
              ok: true,
              payload: JSON.stringify({
                appVersion: '0.1.0',
                platform: 'web',
                hasSession: false,
                packId: null,
              }),
            });
          }
        });
        workers.push(w);
        return w;
      },
      downloadFile: (fileName, bytes) => {
        downloaded.push({ fileName, bytes });
      },
    });

    let caught: unknown;
    try {
      await client.jogo.advanceStep();
    } catch (err) {
      caught = err;
    }

    expect(caught).toBeInstanceOf(GameClientError);
    const handled = toHandledError(caught);
    expect(handled.code).toBe('worker_panic');
    expect(handled.i18nKey).toBe('common:errors.workerPanic');
    expect(handled.logs).toEqual(['INFO dia 5', 'ERROR panico: index out of bounds']);

    const report = await client.bugReport.generate();
    expect(report.includedAutosave).toBe(true);
    expect(report.includedReplay).toBe(true);
    expect(report.includedLogs).toBe(true);
    expect(downloaded).toHaveLength(1);

    const entries = parseStoreZipEntries(downloaded[0]!.bytes);
    expect([...entries.keys()]).toEqual(['autosave.uaifoot', 'replay.json', 'tracing.log']);
    expect(entries.get('autosave.uaifoot')).toEqual(autosavePayload);
    expect(DECODER.decode(entries.get('tracing.log'))).toContain('ERROR panico: index out of bounds');

    await client.recover();
    expect(workers[0]!.terminated).toBe(true);
    expect(workers).toHaveLength(2);

    const info = await client.jogo.appInfo();
    expect(info.appVersion).toBe('0.1.0');
  });

  it('handleRequest bug_report_collect funciona mesmo sem autosave e apos falha no WASM', async () => {
    const brokenWasm = {
      replay_log_json: () => {
        throw new Error('instancia inutilizada');
      },
      log_lines_json: () => JSON.stringify(['ERROR panico capturado']),
    } as unknown as WasmBindings;

    const res = await handleRequest(
      { id: 1, method: 'bug_report_collect' },
      { wasm: brokenWasm },
    );

    expect(res.bytes).toBeUndefined();
    const parsed = JSON.parse(res.payload ?? '{}') as { replayJson: string; logs: string[] };
    expect(parsed.replayJson).toBe('[]');
    expect(parsed.logs).toEqual(['ERROR panico capturado']);
  });

  it('handleRequest bug_report_collect escolhe autosave mais recente no IdbSaveStorage sem tomar ownership', async () => {
    const newestBytes = new Uint8Array([9, 8, 7, 6]);
    const getSlot = vi.fn(async (id: string) =>
      id === 'autosave-2' ? { bytes: newestBytes } : null,
    );
    const mockStorage = {
      listSlots: vi.fn(async () => [
        {
          id: 'autosave-1',
          name: 'Autosave 1',
          isAutosave: true,
          updatedAtIso: '2026-12-01T10:00:00Z',
        },
        {
          id: 'autosave-2',
          name: 'Autosave 2',
          isAutosave: true,
          updatedAtIso: '2026-12-02T10:00:00Z',
        },
        {
          id: 'manual-1',
          name: 'Manual',
          isAutosave: false,
          updatedAtIso: '2026-12-03T10:00:00Z',
        },
      ]),
      getSlot,
    } as unknown as IdbSaveStorage;

    const res = await handleRequest(
      { id: 2, method: 'bug_report_collect' },
      { storage: mockStorage, wasm: null },
    );

    expect(getSlot).toHaveBeenCalledWith('autosave-2', { holdOwnership: false });
    expect(res.bytes).toEqual(newestBytes);
  });

  it('toHandledError mapeia io_error generico para common:errors.ioError (e nao reportIoError)', () => {
    const err = new GameClientError('engine', 'disk error', [], {
      code: 'io_error',
      message: 'disk error',
    });
    const handled = toHandledError(err);
    expect(handled.code).toBe('io_error');
    expect(handled.i18nKey).toBe('common:errors.ioError');
  });
});

describe('ErrorReportScreen e AppErrorBoundary', () => {
  afterEach(() => {
    cleanup();
  });

  function makeMockClient(overrides: Partial<GameClient> = {}): GameClient {
    return {
      jogo: {} as GameClient['jogo'],
      saves: {} as GameClient['saves'],
      settings: {} as GameClient['settings'],
      bugReport: {
        generate: vi.fn(async () => ({
          fileName: 'uaifoot-bug-20261202-174500.zip',
          path: '/home/user/saves/uaifoot-bug-20261202-174500.zip',
          includedAutosave: true,
          includedReplay: true,
          includedLogs: true,
        })),
      },
      recover: vi.fn(async () => undefined),
      ...overrides,
    };
  }

  it('exibe mensagem traduzida por chave i18n sem stack trace cru e gera relatorio com caminho', async () => {
    const client = makeMockClient();
    const onRecover = vi.fn();

    render(
      createElement(
        GameClientContext.Provider,
        { value: client },
        createElement(ErrorReportScreen, {
          error: {
            code: 'worker_panic',
            i18nKey: 'common:errors.workerPanic',
            canExportReport: true,
            recoverable: true,
            logs: ['ERROR panico: raw stack trace at foo.rs:99'],
          },
          onRecover,
        }),
      ),
    );

    expect(screen.getByRole('alertdialog')).toBeInTheDocument();
    expect(screen.getByTestId('error-report-message')).toHaveTextContent(
      'O processo do jogo no navegador foi interrompido inesperadamente',
    );
    expect(screen.getByTestId('error-report-screen')).not.toHaveTextContent('foo.rs:99');

    fireEvent.click(screen.getByTestId('error-report-generate-btn'));
    await waitFor(() => {
      expect(screen.getByTestId('error-report-feedback')).toHaveTextContent(
        '/home/user/saves/uaifoot-bug-20261202-174500.zip',
      );
    });

    fireEvent.click(screen.getByTestId('error-report-recover-btn'));
    await waitFor(() => {
      expect(client.recover).toHaveBeenCalledTimes(1);
      expect(onRecover).toHaveBeenCalledTimes(1);
    });
  });

  it('exibe mensagem de erro de E/S traduzida quando a gravacao do relatorio falha', async () => {
    const client = makeMockClient({
      bugReport: {
        generate: vi.fn(async () => {
          throw new GameClientError('engine', 'disk full', [], {
            code: 'io_error',
            message: 'disk full',
          });
        }),
      },
    });

    render(
      createElement(
        GameClientContext.Provider,
        { value: client },
        createElement(ErrorReportScreen, {
          error: {
            code: 'engine_error',
            i18nKey: 'common:errors.engineError',
            canExportReport: true,
            recoverable: true,
          },
        }),
      ),
    );

    fireEvent.click(screen.getByTestId('error-report-generate-btn'));
    await waitFor(() => {
      const alert = screen.getByRole('alert');
      expect(alert).toHaveTextContent('Não foi possível gravar o relatório de bug no disco');
      expect(alert).not.toHaveTextContent('disk full');
    });
  });

  it('AppErrorBoundary captura erro de renderizacao e exibe ErrorReportScreen', () => {
    const spy = vi.spyOn(console, 'error').mockImplementation(() => undefined);
    const client = makeMockClient();

    function Boom(): never {
      throw new GameClientError('engine', 'segredo-interno-stack-trace');
    }

    render(
      createElement(
        GameClientContext.Provider,
        { value: client },
        createElement(AppErrorBoundary, null, createElement(Boom)),
      ),
    );

    expect(screen.getByTestId('error-report-screen')).toBeInTheDocument();
    expect(screen.getByTestId('error-report-message')).toHaveTextContent(
      'O motor do jogo encontrou um erro ao processar esta ação.',
    );
    expect(screen.getByTestId('error-report-screen')).not.toHaveTextContent(
      'segredo-interno-stack-trace',
    );

    spy.mockRestore();
  });

  it('AppErrorBoundary reage a panico assincrono do Worker (uaifoot:fatal-error) e foca o alertdialog modal', async () => {
    const client = makeMockClient();

    render(
      createElement(
        GameClientContext.Provider,
        { value: client },
        createElement(AppErrorBoundary, null, createElement('div', null, 'conteudo-normal')),
      ),
    );

    expect(screen.getByText('conteudo-normal')).toBeInTheDocument();

    act(() => {
      globalThis.dispatchEvent(
        new CustomEvent(FATAL_ERROR_EVENT, {
          detail: new GameClientError('panic', 'panico assincrono', ['ERROR linha-1']),
        }),
      );
    });

    const dialog = await screen.findByRole('alertdialog');
    expect(dialog).toHaveAttribute('aria-modal', 'true');
    expect(document.activeElement).toBe(dialog);
    expect(screen.getByTestId('error-report-message')).toHaveTextContent(
      'O processo do jogo no navegador foi interrompido inesperadamente',
    );
  });

  it('createAppRouter defaultErrorComponent exibe ErrorReportScreen e navega para /inicio ao recuperar', async () => {
    const client = makeMockClient();
    const router = createAppRouter({
      history: createMemoryHistory({ initialEntries: ['/sobre'] }),
    });
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    const DefaultError = router.options.defaultErrorComponent;
    expect(DefaultError).toBeDefined();

    const reset = vi.fn();
    const navigateSpy = vi.spyOn(router, 'navigate').mockResolvedValue(undefined as never);

    render(
      createElement(
        GameClientContext.Provider,
        { value: client },
        createElement(
          QueryClientProvider,
          { client: queryClient },
          createElement(RouterProvider, {
            router,
            InnerWrap: () =>
              createElement(DefaultError!, {
                error: new GameClientError('engine', 'falha-na-rota'),
                reset,
                info: { componentStack: '' },
              }),
          }),
        ),
      ),
    );

    expect(await screen.findByTestId('error-report-screen')).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('error-report-recover-btn'));

    await waitFor(() => {
      expect(navigateSpy).toHaveBeenCalledWith({ to: '/inicio' });
      expect(reset).toHaveBeenCalledTimes(1);
    });
  });
});
