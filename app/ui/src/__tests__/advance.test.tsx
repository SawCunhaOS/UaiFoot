import { afterEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider, createMemoryHistory } from '@tanstack/react-router';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import type { AdvanceStepDto, ViewKey } from '@/client/types';
import { handleRequest, type WasmBindings } from '@/client/worker';
import type { IdbSaveStorage } from '@/client/idbStorage';
import { createAppRouter } from '@/router';
import { useSessionStore } from '@/state/sessionStore';
import '@/i18n';

const HOME = {
  currentDate: '2026-03-01',
  club: null,
  nextMatch: {
    matchId: 1,
    date: '2026-03-04',
    home: true,
    opponent: {
      id: 2,
      name: 'Vale Azul',
      escudo: { type: 'gerado', data: { cores: { primaria: '#aa0000', secundaria: '#ffffff' }, padrao: 'lisa' } },
    },
    stadium: null,
    competition: null,
    round: null,
  },
  confidence: null,
  mainStandings: null,
  feed: [],
};

const inboxView = (blockingCount: number, pendingCount = blockingCount) => ({
  hasSession: true,
  items: [],
  pendingCount,
  urgentCount: blockingCount,
  blockingCount,
});

const day = (d: number, extra: Partial<AdvanceStepDto> = {}): AdvanceStepDto => ({
  date: `2026-03-0${d}`,
  autosaveDue: false,
  stop: null,
  transition: null,
  ...extra,
});

/** Um dia por chamada, a partir de 01/03. */
const calendar = () => {
  let d = 1;
  return vi.fn(async () => day((d += 1)));
};

function renderShell(
  opts: {
    advanceStep?: () => Promise<AdvanceStepDto>;
    autosave?: () => Promise<void>;
    blockingCount?: number;
    pendingCount?: number;
    noMatch?: boolean;
  } = {},
) {
  useSessionStore.setState({ hasSave: true, activeClub: { id: '1', name: 'Jatobá Rubro' }, currentDate: '--' });
  const home = opts.noMatch ? { ...HOME, nextMatch: null } : HOME;
  const view = vi.fn(async (key: ViewKey) => {
    if (key === 'preMatch' || key === 'matchLive') return null;
    return key === 'inbox' ? inboxView(opts.blockingCount ?? 0, opts.pendingCount) : home;
  });
  const grade = vi.fn(async () => ({ today: null }));
  const client = {
    jogo: { view, calendar: grade, advanceStep: opts.advanceStep ?? calendar(), autosave: opts.autosave },
  } as unknown as GameClient;
  const router = createAppRouter({ history: createMemoryHistory({ initialEntries: ['/calendario'] }) });
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const invalidate = vi.spyOn(queryClient, 'invalidateQueries');
  const utils = render(
    <GameClientContext.Provider value={client}>
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={router} />
      </QueryClientProvider>
    </GameClientContext.Provider>,
  );
  return { ...utils, router, view, grade, invalidate };
}

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

const button = () => screen.findByTestId('topbar-advance-btn');
const idle = async () =>
  waitFor(async () => {
    expect(await button()).toBeEnabled();
    expect(screen.queryByTestId('progress-modal')).toBeNull();
  });
const oneDay = async () => {
  fireEvent.click(await screen.findByTestId('topbar-advance-menu-btn'));
  fireEvent.click(screen.getByTestId('advance-one-day'));
};

afterEach(() => {
  cleanup();
  useSessionStore.getState().resetSession();
});

describe('Avançar o tempo (Story 6.10)', () => {
  it('dia a dia roda um único dia sem modal de progresso', async () => {
    const step = deferred<AdvanceStepDto>();
    const advanceStep = vi.fn(() => step.promise);
    const { grade } = renderShell({ advanceStep });
    await waitFor(() => expect(grade).toHaveBeenCalledTimes(1));
    await oneDay();
    await waitFor(() => expect(advanceStep).toHaveBeenCalledTimes(1));
    // com o dia ainda rodando
    expect(await button()).toBeDisabled();
    expect(screen.queryByTestId('progress-modal')).toBeNull();
    step.resolve(day(2));
    await idle();
    expect(advanceStep).toHaveBeenCalledTimes(1);
    // a grade aberta e refeita com o dia novo
    await waitFor(() => expect(grade.mock.calls.length).toBeGreaterThan(1));
  });

  it('sem jogo marcado, até o próximo jogo roda um único dia', async () => {
    const advanceStep = calendar();
    renderShell({ advanceStep, noMatch: true });
    fireEvent.click(await button());
    await waitFor(() => expect(advanceStep).toHaveBeenCalled());
    await idle();
    expect(advanceStep).toHaveBeenCalledTimes(1);
  });

  it('um jogo marcado durante o avanço, antes do alvo, passa a ser o alvo', async () => {
    const advanceStep = calendar();
    // depois do 1º dia surge um jogo em 02/03
    let moved = false;
    const { view } = renderShell({ advanceStep });
    advanceStep.mockImplementationOnce(async () => {
      moved = true;
      return day(2);
    });
    view.mockImplementation(async (key: ViewKey) =>
      key === 'inbox'
        ? inboxView(0)
        : { ...HOME, nextMatch: { ...HOME.nextMatch, date: moved ? '2026-03-02' : '2026-03-04' } },
    );
    fireEvent.click(await button());
    await waitFor(() => expect(advanceStep).toHaveBeenCalled());
    await idle();
    expect(advanceStep).toHaveBeenCalledTimes(1);
  });

  it('passo bloqueado leva à Caixa de entrada com aviso, sem repetir', async () => {
    const advanceStep = vi.fn(async () => day(1, { stop: 'blocked' }));
    const { router } = renderShell({ advanceStep, blockingCount: 0 });
    fireEvent.click(await button());
    await waitFor(() => expect(router.state.location.pathname).toBe('/caixa-entrada'));
    await idle();
    expect(advanceStep).toHaveBeenCalledTimes(1);
    expect(screen.getByText('O avanço parou: há pendências urgentes na Caixa de entrada.')).toBeInTheDocument();
  });

  it('dia de jogo para o avanço e abre o pré-jogo, sem contar o dia', async () => {
    const advanceStep = vi.fn(async () => day(1, { stop: 'preMatch', matchId: 1 }));
    const { router } = renderShell({ advanceStep });
    await button();
    // segura a navegacao para o modal ficar aberto com a contagem (zero dias: "preparando")
    const gate = deferred<void>();
    const navigate = router.navigate.bind(router);
    const spy = vi.spyOn(router, 'navigate').mockImplementation(async (to) => {
      await gate.promise;
      return navigate(to);
    });
    fireEvent.click(await button());
    await waitFor(() => expect(spy).toHaveBeenCalled());
    expect(screen.getByTestId('progress-modal-status')).toHaveTextContent('Preparando o avanço');
    gate.resolve();
    await waitFor(() => expect(router.state.location.pathname).toBe('/partida/1'));
    expect(await screen.findByTestId('live-match-view')).toBeInTheDocument();
    expect(advanceStep).toHaveBeenCalledTimes(1);
  });

  it('erro no passo mostra mensagem traduzida e libera nova tentativa', async () => {
    const log = vi.spyOn(console, 'error').mockImplementation(() => undefined);
    const advanceStep = vi.fn(async (): Promise<AdvanceStepDto> => {
      throw new Error('panic cru do motor');
    });
    renderShell({ advanceStep });
    fireEvent.click(await button());
    expect(await screen.findByRole('alert')).toHaveTextContent('Não foi possível avançar o tempo.');
    expect(screen.queryByText(/panic cru/)).toBeNull();
    await idle();
    fireEvent.click(await button());
    await waitFor(() => expect(advanceStep).toHaveBeenCalledTimes(2));
    expect(log).toHaveBeenCalled();
    log.mockRestore();
  });

  it('atalhos globais ficam suspensos com o modal de avanço aberto', async () => {
    const step = deferred<AdvanceStepDto>();
    const advanceStep = vi.fn(() => step.promise);
    const { router } = renderShell({ advanceStep });
    fireEvent.click(await button());
    await screen.findByTestId('progress-modal');
    fireEvent.keyDown(window, { key: '1' });
    fireEvent.keyDown(window, { key: '?' });
    fireEvent.keyDown(window, { key: 'Escape' });
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(router.state.location.pathname).toBe('/calendario');
    expect(screen.queryByRole('dialog', { name: 'Atalhos de teclado' })).toBeNull();
    fireEvent.click(screen.getByTestId('progress-modal-cancel'));
    step.resolve(day(2));
    await idle();
    fireEvent.keyDown(window, { key: '1' });
    await waitFor(() => expect(router.state.location.pathname).toBe('/inicio'));
  });

  it.each(['seasonEnd', 'dismissal'] as const)('o toast do autosave sobrevive à transição %s', async (transition) => {
    const saving = deferred<void>();
    const { router } = renderShell({
      advanceStep: async () => day(2, { stop: 'interrupt', transition, autosaveDue: true }),
      autosave: () => saving.promise,
    });
    await oneDay();
    const path = transition === 'seasonEnd' ? '/fim-temporada' : '/demissao';
    await waitFor(() => expect(router.state.location.pathname).toBe(path));
    await waitFor(() => expect(screen.queryByTestId('app-shell')).toBeNull());
    saving.resolve();
    expect(await screen.findByText('Jogo salvo automaticamente.')).toBeInTheDocument();
  });

  it('autosave devido com outro em voo roda depois, e o sucesso não encobre a falha', async () => {
    const log = vi.spyOn(console, 'error').mockImplementation(() => undefined);
    const first = deferred<void>();
    const autosave = vi.fn(async (): Promise<void> => undefined).mockImplementationOnce(() => first.promise);
    let d = 1;
    const advanceStep = vi.fn(async () => day((d += 1), { autosaveDue: true }));
    renderShell({ advanceStep, autosave });
    fireEvent.click(await button());
    await waitFor(() => expect(advanceStep).toHaveBeenCalledTimes(3));
    await idle();
    expect(autosave).toHaveBeenCalledTimes(1);
    first.reject(new Error('quota'));
    await waitFor(() => expect(autosave).toHaveBeenCalledTimes(2));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(autosave).toHaveBeenCalledTimes(2);
    expect(screen.getByRole('alert')).toHaveTextContent('Não foi possível gravar o autosave.');
    expect(screen.queryByText('Jogo salvo automaticamente.')).toBeNull();
    log.mockRestore();
  });

  it('um novo toast de autosave reinicia o timer', async () => {
    renderShell({ advanceStep: async () => day(2, { autosaveDue: true }), autosave: async () => undefined });
    await oneDay();
    const first = await screen.findByText('Jogo salvo automaticamente.');
    act(() => {
      const toast = useSessionStore.getState().advanceToast;
      if (toast) useSessionStore.setState({ advanceToast: { ...toast, id: toast.id + 1 } });
    });
    // remontado pela `key`: elemento novo, timer novo
    expect(screen.getByText('Jogo salvo automaticamente.')).not.toBe(first);
  });

  it('até o próximo jogo para no dia do jogo, invalidando a cada dia e relendo as views', async () => {
    const advanceStep = calendar();
    const { invalidate, view } = renderShell({ advanceStep, pendingCount: 3 });
    await waitFor(() => expect(useSessionStore.getState().unreadInboxCount).toBe(3));
    view.mockClear();
    fireEvent.click(await button());
    await waitFor(() => expect(advanceStep).toHaveBeenCalledTimes(3));
    await idle();
    expect(advanceStep).toHaveBeenCalledTimes(3);
    // um por dia, mais o refresh final
    expect(invalidate.mock.calls.filter(([f]) => f?.queryKey?.[0] === 'jogo')).toHaveLength(4);
    expect(view).toHaveBeenCalledWith('inbox');
    expect(useSessionStore.getState().currentDate).toBe('01/03/2026');
  });

  it.each(['botão', 'Esc'])('cancela entre dias pelo %s, depois de fechar o dia corrente', async (how) => {
    let finish: (step: AdvanceStepDto) => void = () => undefined;
    const advanceStep = vi.fn(() => new Promise<AdvanceStepDto>((resolve) => (finish = resolve)));
    renderShell({ advanceStep });
    fireEvent.click(await button());
    await waitFor(() => expect(advanceStep).toHaveBeenCalledTimes(1));
    expect(screen.getByTestId('progress-modal')).toBeInTheDocument();
    // segundo avanço concorrente é impossível
    expect(await button()).toBeDisabled();
    if (how === 'Esc') {
      fireEvent.keyDown(screen.getByTestId('progress-modal'), { key: 'Escape' });
    } else {
      fireEvent.click(screen.getByTestId('progress-modal-cancel'));
    }
    expect(screen.getByTestId('progress-modal-cancel')).toBeDisabled();
    expect(screen.getByTestId('progress-modal-cancel')).toHaveTextContent(/Cancelando/);
    finish(day(2));
    await idle();
    expect(advanceStep).toHaveBeenCalledTimes(1);
  });

  it('mostra a data em pt-BR no progresso e para ao desmontar', async () => {
    const pending: ((step: AdvanceStepDto) => void)[] = [];
    const advanceStep = vi.fn(() => new Promise<AdvanceStepDto>((resolve) => pending.push(resolve)));
    const { unmount } = renderShell({ advanceStep });
    fireEvent.click(await button());
    await waitFor(() => expect(pending).toHaveLength(1));
    pending[0]?.(day(2));
    await waitFor(() =>
      expect(screen.getByTestId('progress-modal-status')).toHaveTextContent('02/03/2026'),
    );
    await waitFor(() => expect(pending).toHaveLength(2));
    unmount();
    pending[1]?.(day(3));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(advanceStep).toHaveBeenCalledTimes(2);
  });

  it('urgente pendente desabilita o botão, o menu e o Espaço, com o motivo', async () => {
    const advanceStep = calendar();
    renderShell({ advanceStep, blockingCount: 2 });
    expect(await screen.findByTestId('topbar-advance-blocked')).toHaveTextContent('2 pendências urgentes');
    expect(await button()).toBeDisabled();
    expect(await button()).toHaveAttribute('title', expect.stringContaining('urgente'));
    expect(screen.getByTestId('topbar-advance-menu-btn')).toBeDisabled();
    fireEvent.keyDown(window, { key: ' ' });
    expect(advanceStep).not.toHaveBeenCalled();
  });

  it('o menu fecha com Esc (sem voltar de rota) e com clique fora', async () => {
    const { router } = renderShell();
    const toggle = await screen.findByTestId('topbar-advance-menu-btn');
    fireEvent.click(toggle);
    fireEvent.keyDown(screen.getByTestId('advance-one-day'), { key: 'Escape' });
    expect(screen.queryByTestId('topbar-advance-menu')).toBeNull();
    expect(router.state.location.pathname).toBe('/calendario');
    fireEvent.click(toggle);
    fireEvent.pointerDown(document.body);
    expect(screen.queryByTestId('topbar-advance-menu')).toBeNull();
  });

  it('interruptor leva à Caixa de entrada e o autosave grava sem segurar o avanço', async () => {
    const autosave = vi.fn(() => new Promise<void>(() => undefined));
    const advanceStep = vi.fn(async () => day(2, { stop: 'interrupt', autosaveDue: true }));
    const { router } = renderShell({ advanceStep, autosave });
    fireEvent.click(await button());
    await waitFor(() => expect(router.state.location.pathname).toBe('/caixa-entrada'));
    await idle();
    expect(autosave).toHaveBeenCalledTimes(1);
    expect(advanceStep).toHaveBeenCalledTimes(1);
  });

  it.each([
    ['sucesso', async () => undefined, 'status', 'Jogo salvo automaticamente.'],
    ['falha', async () => Promise.reject(new Error('quota')), 'alert', 'Não foi possível gravar o autosave.'],
  ])('autosave com %s mostra toast', async (_nome, autosave, role, texto) => {
    renderShell({ advanceStep: async () => day(2, { autosaveDue: true }), autosave });
    await oneDay();
    await waitFor(() =>
      expect(screen.getAllByRole(role).some((el) => el.textContent?.includes(texto))).toBe(true),
    );
  });
});

describe('Worker: advance_step_json e saves_autosave', () => {
  it('repassa o passo do motor e grava o autosave com o resumo lido depois dos bytes', async () => {
    let zeroed = false;
    const wasm = {
      advance_step_json: () => JSON.stringify(day(2)),
      autosave_bytes: () => {
        zeroed = true;
        return new Uint8Array([1, 2, 3]);
      },
      session_summary_json: () =>
        JSON.stringify({ clubName: 'Jatobá', gameDate: '2026-03-02', contentHash: zeroed ? 'depois' : 'antes' }),
    } as unknown as WasmBindings;
    const putSlot = vi.fn(async () => ({}));
    const storage = { putSlot } as unknown as IdbSaveStorage;

    const step = await handleRequest({ id: 1, method: 'advance_step_json' }, { wasm, storage });
    expect(JSON.parse(step.payload ?? '')).toEqual(day(2));

    await handleRequest({ id: 2, method: 'saves_autosave' }, { wasm, storage });
    expect(putSlot).toHaveBeenCalledWith(
      expect.objectContaining({ id: 'autosave-1', isAutosave: true, contentHash: 'depois' }),
    );
  });

  it('sem WASM, avanço e autosave falham com erro', async () => {
    await expect(handleRequest({ id: 1, method: 'advance_step_json' }, { wasm: null })).rejects.toThrow();
    await expect(handleRequest({ id: 2, method: 'saves_autosave' }, { wasm: null })).rejects.toThrow();
  });
});
