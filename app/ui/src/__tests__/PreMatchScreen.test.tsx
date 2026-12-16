import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider, createMemoryHistory } from '@tanstack/react-router';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import type {
  MatchLiveDto,
  PlayerDrawerView,
  PreMatchClubDto,
  PreMatchDto,
  TacticsBoardView,
  UserCommand,
} from '@/client/types';
import { createAppRouter } from '@/router';
import { useSessionStore } from '@/state/sessionStore';
import { useUiStore } from '@/store/uiStore';

const side = (id: number, name: string, isUser: boolean, athlete: string): PreMatchClubDto => ({
  club: {
    id,
    name,
    escudo: {
      type: 'gerado',
      data: { cores: { primaria: '#0000aa', secundaria: '#ffffff' }, padrao: 'faixa' },
    },
  },
  isUser,
  formationId: isUser ? '4-3-3' : '4-4-2',
  averageStrength: isUser ? 61 : 58,
  form: {
    results: isUser
      ? [
          {
            matchId: 1,
            date: '2026-03-01',
            opponent: 'Serra Nova',
            home: true,
            goalsFor: 2,
            goalsAgainst: 0,
            outcome: 'win',
          },
        ]
      : [],
  },
  lineup: [
    {
      overall: 64,
      player: {
        id: id * 10,
        name: athlete,
        shirtNumber: 5,
        pos: 'ZAG',
        condition: 90,
        block: null,
        slot: { cell: { col: 0, row: 0 }, pos: 'ZAG', familiarity: 'natural', lossPercent: 0 },
      },
    },
  ],
});

const preMatch: PreMatchDto = {
  matchId: 9,
  date: '2026-03-04',
  competitionName: 'Liga Mineira',
  grid: [['ZAG', 'ZAG']],
  home: side(1, 'Jatobá', true, 'Alfa'),
  away: side(2, 'Vale Azul', false, 'Bravo'),
  started: false,
  canAdjust: true,
  canStart: true,
  lineupBlockReason: null,
};

const liveFrom = (pre: PreMatchDto): MatchLiveDto => {
  const lado = (c: PreMatchClubDto) => ({ club: c.club, isUser: c.isUser, goals: 0, scorers: [], sentOff: [] });
  const zero = { possession: 50, shots: 0, onTarget: 0, corners: 0, fouls: 0, yellowCards: 0, redCards: 0 };
  return {
    matchId: pre.matchId,
    date: pre.date,
    competitionName: pre.competitionName,
    started: pre.started,
    finished: false,
    userMatch: { matchId: pre.matchId, minute: 1, stoppage: 0, phase: 'firstHalf', shootout: null, home: lado(pre.home), away: lado(pre.away) },
    events: [],
    stats: { home: zero, away: zero },
    parallelMatches: [],
    userTeam: null,
  };
};

const board: TacticsBoardView = {
  clubId: null,
  grid: [],
  players: [],
  panel: null,
  suggestions: [],
  problems: [],
};

const sheet = (id: number): PlayerDrawerView => ({
  id,
  name: 'Ficha aberta',
  club: null,
  shirtNumber: null,
  nationCode: 'brasil',
  nationName: 'Brasil',
  pos: 'ZAG',
  age: 22,
  traits: [],
  overall: 60,
  avgRatingTenths: null,
  matchesPlayed: 0,
  attributeGroups: [],
  condition: 90,
  tired: false,
  morale: 50,
  form: 50,
  statusTag: { type: 'apto' },
  potentialBand: null,
});

let current: PreMatchDto | null;
let sent: UserCommand[];
let rejectSend: boolean;

function renderAt(url: string) {
  const client = {
    jogo: {
      view: async (key: string) => {
        if (key === 'preMatch') return structuredClone(current);
        // como o motor: ha rodada desde o pre-jogo, com `started` falso
        if (key === 'matchLive') return current && liveFrom(current);
        if (key === 'tactics') return board;
        throw new Error('fora do teste');
      },
      send: async (cmd: UserCommand) => {
        if (rejectSend) throw new Error('recusado');
        sent.push(cmd);
        if (cmd.type === 'iniciarPartida' && current) current = { ...current, started: true };
      },
      player: async (id: number) => sheet(id),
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

describe('PreMatchScreen', () => {
  beforeEach(() => {
    current = structuredClone(preMatch);
    sent = [];
    rejectSend = false;
    useSessionStore.setState({ hasSave: true, activeClub: { id: '1', name: 'Jatobá' } });
    useUiStore.setState({ playerTrigger: null, playerFailed: false });
  });
  afterEach(() => {
    cleanup();
    useSessionStore.getState().resetSession();
  });

  it('compara os dois times com formação, força, sequência e XI', async () => {
    renderAt('/partida/9');
    const home = await screen.findByTestId('prematch-home');
    const away = screen.getByTestId('prematch-away');
    expect(screen.getByTestId('match-shell')).toBeInTheDocument();
    expect(screen.getByTestId('formation-home')).toHaveTextContent('4-3-3');
    expect(screen.getByTestId('strength-away')).toHaveTextContent('58');
    expect(home).toHaveTextContent('Vitória 2–0 Serra Nova (em casa, 01/03)');
    expect(home).toHaveTextContent('Força 64');
    expect(away).toHaveTextContent('Sem jogos nesta temporada.');
    expect(within(away).getByRole('heading', { name: 'Provável escalação adversária' })).toBeInTheDocument();
  });

  it.each(['Alfa', 'Bravo'])('o nome de %s abre a ficha e recebe o foco de volta', async (name) => {
    renderAt('/partida/9');
    const trigger = await screen.findByRole('button', { name });
    trigger.focus();
    fireEvent.click(trigger);
    const dialog = await screen.findByRole('dialog');
    fireEvent.keyDown(dialog, { key: 'Escape' });
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(screen.getByRole('button', { name })).toHaveFocus();
  });

  it('vai à Tática e volta ao pré-jogo, que segue aberto', async () => {
    const router = renderAt('/partida/9');
    fireEvent.click(await screen.findByRole('link', { name: 'Ajustar tática' }));
    await waitFor(() => expect(router.state.location.pathname).toBe('/tatica'));
    fireEvent.click(await screen.findByRole('link', { name: 'Voltar à partida' }));
    expect(await screen.findByTestId('pre-match-view')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/partida/9');
    expect(sent).toEqual([]);
  });

  it('antes do apito não há selo AO VIVO e Sair não avisa', async () => {
    const router = renderAt('/partida/9');
    expect(await screen.findByTestId('pre-match-view')).toBeInTheDocument();
    expect(screen.queryByTestId('live-match-view')).toBeNull();
    expect(screen.queryByText('AO VIVO')).toBeNull();
    fireEvent.click(screen.getByTestId('match-shell-exit-btn'));
    expect(screen.queryByRole('dialog')).toBeNull();
    await waitFor(() => expect(router.state.location.pathname).toBe('/inicio'));
  });

  it('escalação inválida bloqueia Iniciar e aponta a Tática', async () => {
    current!.canStart = false;
    current!.lineupBlockReason = 'ineligibleStarter';
    current!.home.lineup[0]!.player.block = { type: 'suspenso', data: { jogos: 1 } };
    renderAt('/partida/9');
    expect(await screen.findByRole('button', { name: 'Iniciar' })).toBeDisabled();
    const banner = screen.getByRole('alert');
    expect(banner).toHaveTextContent('há titulares que não podem jogar:');
    fireEvent.click(within(banner).getByRole('button', { name: 'Alfa' }));
    expect(await screen.findByRole('dialog')).toBeInTheDocument();
    expect(within(banner).getByRole('link', { name: 'Corrigir na Tática' })).toHaveAttribute(
      'href',
      '/tatica',
    );
  });

  it('Iniciar envia o apito e passa à partida em andamento', async () => {
    renderAt('/partida/9');
    fireEvent.click(await screen.findByRole('button', { name: 'Iniciar' }));
    expect(await screen.findByTestId('live-match-view')).toBeInTheDocument();
    expect(sent).toEqual([{ type: 'iniciarPartida' }]);
  });

  it('sem partida aberta mostra o estado vazio', async () => {
    current = null;
    renderAt('/partida/9');
    expect(await screen.findByText('Nenhuma partida em andamento.')).toBeInTheDocument();
  });

  it('apito recusado avisa que a partida não começou', async () => {
    rejectSend = true;
    renderAt('/partida/9');
    fireEvent.click(await screen.findByRole('button', { name: 'Iniciar' }));
    expect(await screen.findByText('A partida não começou')).toBeInTheDocument();
  });

  it.each([
    [{ started: true }, 'Partida em andamento: nada pode mudar na gestão até o fim.'],
    [{ canAdjust: false }, 'Dia de jogo: até o fim da partida, nada pode mudar na gestão.'],
  ])('o aviso na gestão com %o', async (change, text) => {
    Object.assign(current!, change);
    renderAt('/tatica');
    expect(await screen.findByTestId('match-day-banner')).toHaveTextContent(text);
  });

  it('outro id de partida redireciona para a aberta', async () => {
    const router = renderAt('/partida/123');
    expect(await screen.findByTestId('pre-match-view')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/partida/9');
    expect(router.history.length).toBe(1);
  });
});
