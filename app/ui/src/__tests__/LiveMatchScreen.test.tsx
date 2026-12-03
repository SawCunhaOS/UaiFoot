import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider, createMemoryHistory } from '@tanstack/react-router';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import type {
  LiveMatchSummaryDto,
  MatchEventDto,
  MatchLiveDto,
  MatchStepOutcomeDto,
  MatchStepUntilDto,
  MatchTeamStatsDto,
} from '@/client/types';
import { createAppRouter } from '@/router';
import { useSessionStore } from '@/state/sessionStore';
import { useUiStore } from '@/store/uiStore';

const club = (id: number, name: string) => ({
  id,
  name,
  escudo: {
    type: 'gerado' as const,
    data: { cores: { primaria: '#0000aa', secundaria: '#ffffff' }, padrao: 'faixa' as const },
  },
});

const jogo = (matchId: number, home: string, away: string, isUser: boolean): LiveMatchSummaryDto => ({
  matchId,
  minute: 30,
  stoppage: 0,
  phase: 'firstHalf',
  shootout: null,
  home: {
    club: club(matchId * 10, home),
    isUser,
    goals: 1,
    scorers: [{ playerId: 5, playerName: `Artilheiro ${matchId}`, minute: 12, stoppage: 0, ownGoal: false }],
    sentOff: [],
  },
  away: {
    club: club(matchId * 10 + 1, away),
    isUser: false,
    goals: 0,
    scorers: [],
    sentOff: [{ playerId: 6, playerName: `Expulso ${matchId}`, minute: 20, stoppage: 0, ownGoal: false }],
  },
});

const event = (seq: number, kind: string, extra: Partial<MatchEventDto> = {}): MatchEventDto => ({
  seq,
  kind,
  minute: seq + 1,
  stoppage: 0,
  clubName: 'Jatobá',
  playerId: 100 + seq,
  playerName: `Atleta ${seq}`,
  otherId: null,
  otherName: null,
  varReview: null,
  reaction: null,
  scored: null,
  sentOff: false,
  shootout: null,
  ...extra,
});

const stats = (possession: number, shots: number): MatchTeamStatsDto => ({
  possession,
  shots,
  onTarget: 2,
  corners: 3,
  fouls: 4,
  yellowCards: 1,
  redCards: 0,
});

const live: MatchLiveDto = {
  matchId: 9,
  date: '2026-03-04',
  competitionName: 'Liga Mineira',
  started: true,
  finished: false,
  userMatch: jogo(9, 'Jatobá', 'Vale Azul', true),
  events: [
    event(0, 'chuteDado'),
    event(1, 'golMarcado'),
    event(2, 'decisaoRevisada', {
      varReview: {
        play: 'penalti',
        mode: 'onFieldMonitor',
        seconds: 74,
        fieldCall: { code: 'semPenalti', playerName: null },
        decision: { code: 'penalti', playerName: null },
      },
    }),
  ],
  stats: { home: stats(60, 7), away: stats(40, 3) },
  parallelMatches: [jogo(10, 'Serra Nova', 'Rio Fundo', false)],
};

/** `undefined`: a leitura falha. */
let current: MatchLiveDto | null | undefined;
let steps: MatchStepUntilDto[];
let reply: (until: MatchStepUntilDto) => Promise<MatchStepOutcomeDto>;
let autosaves: number;
let saves: number;
let settings: () => Promise<unknown>;
let player: (id: number) => Promise<unknown>;

function renderAt(url: string) {
  const client = {
    jogo: {
      view: async (key: string) => {
        if (key === 'matchLive') {
          if (current === undefined) throw new Error('releitura recusada');
          return structuredClone(current);
        }
        throw new Error('fora do teste');
      },
      matchStep: async (until: MatchStepUntilDto) => {
        steps.push(until);
        return reply(until);
      },
      autosave: async () => {
        autosaves += 1;
      },
      player: (id: number) => player(id),
    },
    settings: { get: () => settings() },
    saves: {
      save: async () => {
        saves += 1;
      },
    },
  } as unknown as GameClient;
  const router = createAppRouter({ history: createMemoryHistory({ initialEntries: [url] }) });
  render(
    <GameClientContext.Provider value={client}>
      <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
        <RouterProvider router={router} />
      </QueryClientProvider>
    </GameClientContext.Provider>,
  );
  return router;
}

const deferred = <T,>() => {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((res) => (resolve = res));
  return { promise, resolve };
};

const closedDay = (stop: 'interrupt' | null, transition: 'dismissal' | 'seasonEnd' | null) => {
  current = { ...structuredClone(live), finished: true };
  current.userMatch.phase = 'finished';
  return {
    type: 'dayClosed' as const,
    data: { date: '2026-03-05', autosaveDue: false, stop, transition, matchId: null },
  };
};

/** Abre a tela e passa aos relogios falsos. */
const openLive = async () => {
  const router = renderAt('/partida/9');
  await screen.findByTestId('live-match-view');
  vi.useFakeTimers();
  return router;
};

const tick = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }));

describe('LiveMatchScreen', () => {
  beforeEach(() => {
    current = structuredClone(live);
    steps = [];
    reply = async () => ({ type: 'played' });
    autosaves = 0;
    saves = 0;
    settings = async () => ({});
    player = () => new Promise(() => undefined);
    useSessionStore.setState({ hasSave: true, activeClub: { id: '1', name: 'Jatobá' } });
    useUiStore.setState({ playerTrigger: null, playerFailed: false });
  });
  afterEach(() => {
    vi.useRealTimers();
    cleanup();
    useSessionStore.getState().resetSession();
  });

  it('mostra placar, minuto, barra, estatísticas e os outros jogos', async () => {
    renderAt('/partida/9');
    const view = await screen.findByTestId('live-match-view');
    expect(screen.getByRole('group', { name: 'Jatobá 1 a 0 Vale Azul' })).toBeInTheDocument();
    expect(view).toHaveTextContent("1º tempo30'");
    expect(screen.getByRole('progressbar', { name: 'Andamento da partida' })).toHaveAttribute('value', '30');
    expect(screen.getByTestId('stat-possession')).toHaveTextContent('60%');
    expect(screen.getByTestId('stat-shots')).toHaveTextContent('Finalizações');
    expect(screen.getByTestId('other-score')).toHaveTextContent('Serra Nova 1 × 0 Rio Fundo');
  });

  it('narra por evento, destaca o VAR e filtra os lances importantes', async () => {
    renderAt('/partida/9');
    const block = await screen.findByTestId('var-block');
    expect(block).toHaveTextContent('VAR em análise');
    expect(block).toHaveTextContent('74 s de checagem');
    expect(block).toHaveTextContent('Decisão de campo anulada: sem pênalti. Vale: pênalti');
    expect(screen.getByRole('button', { name: 'Atleta 1' })).toBeInTheDocument();
    const feed = screen.getByRole('log').textContent;
    expect(screen.getAllByTestId('live-event')).toHaveLength(3);
    click('Só lances importantes');
    expect(screen.getAllByTestId('live-event').map((e) => e.dataset.kind)).toEqual([
      'decisaoRevisada',
      'golMarcado',
    ]);
    click('Completa');
    // a mesma semente escolhe a mesma frase
    expect(screen.getByRole('log').textContent).toBe(feed);
    expect(feed).not.toContain('{{');
  });

  it('o relógio segue o ritmo escolhido sem acumular pedidos', async () => {
    renderAt('/partida/9');
    await screen.findByTestId('live-match-view');
    vi.useFakeTimers();
    click('Iniciar');
    await tick(999);
    expect(steps).toEqual([]);
    await tick(1);
    expect(steps).toEqual([{ type: 'minutes', data: 1 }]);
    click('2×');
    await tick(500);
    expect(steps).toHaveLength(2);
    let release: (o: MatchStepOutcomeDto) => void = () => undefined;
    reply = () => new Promise((resolve) => (release = resolve));
    click('4×');
    await tick(250);
    await tick(5000);
    expect(steps).toHaveLength(3);
    reply = async () => ({ type: 'played' });
    await act(async () => release({ type: 'played' }));
    await tick(250);
    expect(steps).toHaveLength(4);
    click('Pausar');
    await tick(5000);
    expect(steps).toHaveLength(4);
  });

  it('o intervalo pausa o relógio', async () => {
    reply = async () => ({ type: 'halfTime' });
    renderAt('/partida/9');
    await screen.findByTestId('live-match-view');
    vi.useFakeTimers();
    click('Iniciar');
    await tick(5000);
    expect(steps).toHaveLength(1);
    expect(screen.getByRole('button', { name: 'Iniciar' })).toBeInTheDocument();
    expect(screen.getByText(/Intervalo\. Toque em Iniciar/)).toBeInTheDocument();
  });

  it('Pular para o resultado chama o fim uma vez e abre o pós-jogo', async () => {
    reply = async () => {
      current = { ...structuredClone(live), finished: true };
      current.userMatch.phase = 'finished';
      return {
        type: 'dayClosed',
        data: { date: '2026-03-05', autosaveDue: true, stop: null, transition: null, matchId: null },
      };
    };
    const router = renderAt('/partida/9');
    fireEvent.click(await screen.findByRole('button', { name: 'Pular para o resultado' }));
    expect(await screen.findByTestId('post-match')).toBeInTheDocument();
    expect(steps).toEqual([{ type: 'end' }]);
    expect(autosaves).toBe(1);
    expect(screen.queryByText('AO VIVO')).toBeNull();
    click('Continuar');
    await waitFor(() => expect(router.state.location.pathname).toBe('/inicio'));
  });

  it('um passo jogado atualiza a tela', async () => {
    reply = async () => {
      current!.userMatch.home.goals = 2;
      current!.userMatch.minute = 31;
      return { type: 'played' };
    };
    await openLive();
    click('Iniciar');
    await tick(1000);
    await tick(10);
    expect(screen.getByRole('group', { name: 'Jatobá 2 a 0 Vale Azul' })).toBeInTheDocument();
    expect(screen.getByTestId('live-match-view')).toHaveTextContent("1º tempo31'");
  });

  it.each([
    ['dismissal', '/demissao'],
    ['seasonEnd', '/fim-temporada'],
  ] as const)('o dia fechado com %s abre %s', async (transition, path) => {
    reply = async () => closedDay('interrupt', transition);
    const router = renderAt('/partida/9');
    fireEvent.click(await screen.findByRole('button', { name: 'Pular para o resultado' }));
    await waitFor(() => expect(router.state.location.pathname).toBe(path));
  });

  it('com interrupção, Continuar leva à Caixa de entrada', async () => {
    reply = async () => closedDay('interrupt', null);
    const router = renderAt('/partida/9');
    fireEvent.click(await screen.findByRole('button', { name: 'Pular para o resultado' }));
    fireEvent.click(await screen.findByRole('button', { name: 'Continuar' }));
    await waitFor(() => expect(router.state.location.pathname).toBe('/caixa-entrada'));
  });

  it('a lesão para o relógio e diz quem foi', async () => {
    reply = async () => ({ type: 'injury', data: { playerId: 101, days: 3 } });
    player = async () => ({ name: 'Zeca' });
    await openLive();
    click('Iniciar');
    await tick(5000);
    expect(steps).toHaveLength(1);
    expect(screen.getByText(/^Zeca se lesionou/)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Iniciar' })).toBeInTheDocument();
  });

  it('o passo recusado para o relógio e avisa', async () => {
    const log = vi.spyOn(console, 'error').mockImplementation(() => undefined);
    reply = async () => {
      throw new Error('recusado');
    };
    await openLive();
    click('Iniciar');
    await tick(5000);
    expect(steps).toHaveLength(1);
    expect(screen.getByText('O relógio parou')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Iniciar' })).toBeInTheDocument();
    log.mockRestore();
  });

  it('a velocidade inicial vem das Configurações', async () => {
    settings = async () => ({ liveSpeed: 4 });
    await openLive();
    await tick(0);
    expect(screen.getByRole('button', { name: '4×' })).toHaveAttribute('aria-pressed', 'true');
    click('Iniciar');
    await tick(250);
    expect(steps).toHaveLength(1);
  });

  it('a velocidade escolhida vence a das Configurações que chega depois', async () => {
    const saved = deferred<unknown>();
    settings = () => saved.promise;
    await openLive();
    click('2×');
    await act(async () => saved.resolve({ liveSpeed: 4 }));
    expect(screen.getByRole('button', { name: '2×' })).toHaveAttribute('aria-pressed', 'true');
  });

  it('a partida rolando toma a rota de outro id', async () => {
    const router = renderAt('/partida/12');
    expect(await screen.findByTestId('live-match-view')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/partida/9');
  });

  it('a ficha aberta segura o relógio', async () => {
    const router = await openLive();
    click('Iniciar');
    fireEvent.click(screen.getByRole('button', { name: 'Atleta 1' }));
    await tick(5000);
    expect(steps).toEqual([]);
    await act(async () => {
      await router.navigate({ to: '.', search: {}, replace: true });
    });
    await tick(1000);
    expect(steps).toHaveLength(1);
  });

  it('confirmar Sair com um passo em voo descarta o salto na fila', async () => {
    const step = deferred<MatchStepOutcomeDto>();
    reply = () => step.promise;
    const router = await openLive();
    click('Iniciar');
    await tick(1000);
    click('Pular para o resultado');
    click('Sair');
    vi.useRealTimers();
    fireEvent.click(screen.getByTestId('confirm-dialog-confirm'));
    await waitFor(() => expect(router.state.location.pathname).toBe('/inicio'));
    await act(async () => step.resolve({ type: 'played' }));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(steps).toEqual([{ type: 'minutes', data: 1 }]);
  });

  it('o dia que fecha depois de sair ainda leva à demissão', async () => {
    const step = deferred<MatchStepOutcomeDto>();
    reply = () => step.promise;
    const router = renderAt('/partida/9');
    fireEvent.click(await screen.findByRole('button', { name: 'Pular para o resultado' }));
    fireEvent.click(screen.getByTestId('match-shell-exit-btn'));
    fireEvent.click(screen.getByTestId('confirm-dialog-confirm'));
    await waitFor(() => expect(router.state.location.pathname).toBe('/inicio'));
    await act(async () => step.resolve(closedDay('interrupt', 'dismissal')));
    await waitFor(() => expect(router.state.location.pathname).toBe('/demissao'));
  });

  it('o aviso de saída some quando o dia fecha', async () => {
    const step = deferred<MatchStepOutcomeDto>();
    reply = () => step.promise;
    renderAt('/partida/9');
    fireEvent.click(await screen.findByRole('button', { name: 'Pular para o resultado' }));
    fireEvent.click(screen.getByTestId('match-shell-exit-btn'));
    expect(screen.getByRole('dialog')).toBeInTheDocument();
    await act(async () => step.resolve(closedDay(null, null)));
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  });

  it('os cartões da comissão passam pelo filtro, o expulso com selo vermelho', async () => {
    current!.events = [event(0, 'cartaoComissao', { playerId: null, sentOff: true }), event(1, 'cartaoComissao', { playerId: null })];
    renderAt('/partida/9');
    fireEvent.click(await screen.findByRole('button', { name: 'Só lances importantes' }));
    const [yellow, red] = screen.getAllByTestId('live-event');
    expect(red).toHaveTextContent('Vermelho');
    expect(yellow).toHaveTextContent('Amarelo');
  });

  it('uma releitura que falha mantém a tela e o relógio', async () => {
    const log = vi.spyOn(console, 'error').mockImplementation(() => undefined);
    await openLive();
    click('4×');
    current = undefined;
    reply = async () => ({ type: 'played' });
    click('Iniciar');
    await tick(250);
    await tick(10);
    expect(screen.getByTestId('live-match-view')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: '4×' })).toHaveAttribute('aria-pressed', 'true');
    log.mockRestore();
  });

  it('o pós-jogo anterior não toma a rota da próxima partida', async () => {
    current = { ...structuredClone(live), finished: true };
    const router = renderAt('/partida/12');
    expect(await screen.findByText('Partida 12')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/partida/12');
    expect(screen.queryByTestId('post-match')).toBeNull();
  });

  it('Todas as partidas mostra a grade e só a própria leva aos controles', async () => {
    renderAt('/partida/9');
    fireEvent.click(await screen.findByRole('tab', { name: 'Todas as partidas' }));
    const [mine, other] = screen.getAllByTestId('round-card');
    expect(mine).toHaveAttribute('data-user', 'true');
    expect(mine).toHaveTextContent('Seu jogo');
    expect(other).toHaveTextContent('Somente leitura');
    expect(other).toHaveTextContent('Artilheiro 10');
    expect(other).toHaveTextContent('Expulso 10');
    expect(within(other!).queryByRole('button', { name: 'Ver minha partida' })).toBeNull();
    fireEvent.click(within(mine!).getByRole('button', { name: 'Ver minha partida' }));
    expect(screen.getByRole('log')).toBeInTheDocument();
  });

  it('Sair com o jogo aberto pede confirmação, segura o relógio e não salva', async () => {
    const router = renderAt('/partida/9');
    await screen.findByTestId('live-match-view');
    vi.useFakeTimers();
    click('Iniciar');
    fireEvent.click(screen.getByTestId('match-shell-exit-btn'));
    expect(screen.getByRole('dialog')).toHaveTextContent('Não dá para salvar o jogo');
    await tick(5000);
    expect(steps).toEqual([]);
    fireEvent.click(screen.getByTestId('confirm-dialog-cancel'));
    await tick(1000);
    expect(steps).toHaveLength(1);
    fireEvent.click(screen.getByTestId('match-shell-exit-btn'));
    vi.useRealTimers();
    fireEvent.click(screen.getByTestId('confirm-dialog-confirm'));
    await waitFor(() => expect(router.state.location.pathname).toBe('/inicio'));
    expect(saves).toBe(0);
  });
});
