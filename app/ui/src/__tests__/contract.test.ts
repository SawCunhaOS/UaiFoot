import { createElement } from 'react';
import { describe, expect, it } from 'vitest';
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
import { GameClientError } from '@/client/types';
import { SobreScreen } from '@/screens/sobre/SobreScreen';

function createMockWorker(responder: (req: WorkerRequest) => WorkerResponse): WorkerLike {
  const messageListeners: Array<(ev: MessageEvent<WorkerResponse>) => void> = [];
  return {
    postMessage(req: WorkerRequest) {
      queueMicrotask(() => {
        const res = responder(req);
        for (const fn of messageListeners) {
          fn({ data: res } as MessageEvent<WorkerResponse>);
        }
      });
    },
    addEventListener(type, listener) {
      if (type === 'message') {
        messageListeners.push(listener as (ev: MessageEvent<WorkerResponse>) => void);
      }
    },
  };
}

describe('Contrato GameClient (TauriClient vs WorkerClient)', () => {
  it('entrega a mesma string JSON e DTO equivalente nas duas plataformas', async () => {
    const canonicalJson = JSON.stringify({
      appVersion: '0.1.0',
      packId: 'sample-2027',
      platform: 'desktop',
    });

    const tauri = new TauriClient(async (cmd) => {
      expect(cmd).toBe('app_info_json');
      return canonicalJson as never;
    });

    const worker = new WorkerClient(() =>
      createMockWorker((req) => ({
        id: req.id,
        ok: true,
        payload: canonicalJson,
      })),
    );

    const [tauriRaw, workerRaw] = await Promise.all([
      tauri.jogo.appInfoRaw(),
      worker.jogo.appInfoRaw(),
    ]);
    expect(tauriRaw).toBe(workerRaw);

    const [tauriDto, workerDto] = await Promise.all([
      tauri.jogo.appInfo(),
      worker.jogo.appInfo(),
    ]);
    expect(tauriDto).toEqual(workerDto);
  });

  it('rejeita com GameClientError tipado quando o transporte falha', async () => {
    const failingTauri = new TauriClient(async () => {
      throw new Error('motor indisponivel');
    });
    await expect(failingTauri.jogo.appInfo()).rejects.toBeInstanceOf(GameClientError);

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
  });

  it('exibe versao e fallback sem-pack na SobreScreen', async () => {
    const client = new TauriClient(async () =>
      JSON.stringify({ appVersion: '0.1.0', packId: null, platform: 'web' }) as never,
    );
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    });

    render(
      createElement(
        GameClientContext.Provider,
        { value: client },
        createElement(QueryClientProvider, { client: queryClient }, createElement(SobreScreen)),
      ),
    );

    expect(await screen.findByTestId('app-version')).toHaveTextContent('0.1.0');
    expect(screen.getByTestId('pack-id')).toHaveTextContent('sem-pack');
  });
});
