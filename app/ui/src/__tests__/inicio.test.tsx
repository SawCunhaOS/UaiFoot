import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  RouterProvider,
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
} from '@tanstack/react-router';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import type { HomeView } from '@/client/types';
import { InicioScreen } from '@/screens/inicio/InicioScreen';

const HOME: HomeView = {
  currentDate: '2026-11-29',
  club: {
    id: 1,
    name: 'Jatoba Rubro',
    escudo: { type: 'gerado', data: { cores: { primaria: '#aa0000', secundaria: '#ffffff' }, padrao: 'lisa' } },
  },
  nextMatch: {
    matchId: 9,
    date: '2026-12-02',
    home: true,
    opponent: {
      id: 2,
      name: 'Vale Azul',
      escudo: { type: 'gerado', data: { cores: { primaria: '#0000aa', secundaria: '#ffffff' }, padrao: 'faixa' } },
    },
    stadium: 'Arena do Jatoba',
    competition: 'Liga Valdoria',
    round: 3,
  },
  confidence: { board: 72, fans: 30, goal: { kind: 'alert', minPoints: 4, gamesRemaining: 3 } },
  mainStandings: {
    competitionId: 0,
    competitionName: 'Liga Valdoria',
    myClubId: 1,
    myPosition: 2,
    total: 8,
    rows: [
      { position: 1, clubId: 5, name: 'Lider FC', points: 9, played: 3, zone: 'G2', zoneTone: 'promotion' },
      { position: 2, clubId: 1, name: 'Jatoba Rubro', points: 7, played: 3, zone: null, zoneTone: null },
    ],
  },
  feed: [
    { id: '2026-11-29-1', date: '2026-11-29', kind: 'golMarcado', seed: 3, subjects: ['Lider FC'], matchId: 4 },
  ],
};

function renderInicio(view: () => Promise<HomeView>, jogo: Partial<GameClient['jogo']> = {}) {
  const client = { jogo: { view, ...jogo } } as unknown as GameClient;
  const root = createRootRoute();
  const routes = [
    createRoute({ getParentRoute: () => root, path: '/', component: InicioScreen }),
    createRoute({ getParentRoute: () => root, path: '/competicoes/$id', component: () => null }),
    createRoute({ getParentRoute: () => root, path: '/novo-jogo', component: () => null }),
    createRoute({ getParentRoute: () => root, path: '/saves', component: () => null }),
    createRoute({
      getParentRoute: () => root,
      path: '/partida/$matchId',
      component: () => <div data-testid="partida" />,
    }),
  ];
  const router = createRouter({
    routeTree: root.addChildren(routes),
    history: createMemoryHistory({ initialEntries: ['/'] }),
  });
  render(
    <GameClientContext.Provider value={client}>
      <QueryClientProvider client={new QueryClient()}>
        <RouterProvider router={router} />
      </QueryClientProvider>
    </GameClientContext.Provider>,
  );
}

afterEach(cleanup);

describe('Inicio', () => {
  it('mostra todos os blocos e nada de financas ou mercado', async () => {
    renderInicio(async () => HOME);
    expect(await screen.findByTestId('next-match-card')).toBeInTheDocument();
    expect(screen.getByTestId('next-match-opponent')).toHaveTextContent('Vale Azul');
    expect(screen.getByTestId('next-match-stadium')).toHaveTextContent('Arena do Jatoba');
    expect(screen.getByTestId('next-match-competition')).toHaveTextContent('Rodada 3');
    expect(screen.getByRole('meter', { name: 'Confiança da diretoria' })).toHaveAttribute('aria-valuenow', '72');
    expect(screen.getByRole('meter', { name: 'Confiança da torcida' })).toHaveAttribute('aria-valuetext', '30 · Pressionada');
    expect(screen.getByTestId('confidence-goal')).toHaveTextContent('somar 4 pontos em 3 jogos');
    expect(screen.getByTestId('my-position')).toHaveTextContent('2º de 8');
    expect(screen.getAllByTestId('standings-row')).toHaveLength(2);
    expect(screen.getByTestId('zone-badge')).toHaveTextContent('G2');
    expect(screen.getByTestId('standings-see-all')).toHaveAttribute('href', '/competicoes/0');
    expect(screen.getByTestId('feed-item')).toHaveTextContent(/Lider FC/);
    expect(screen.getByTestId('feed-item')).toHaveTextContent('Jogo');
    const text = document.body.textContent ?? '';
    expect(text).not.toMatch(/caixa:|folha|salário|satisfação|proposta de mercado/i);
    expect(screen.queryByRole('button', { name: /ajustar tática|rodada ao vivo/i })).toBeNull();
  });

  it('no dia do jogo o card oferece a Rodada ao vivo, que avança até o pré-jogo', async () => {
    let passos = 0;
    const view = async (key: string) => {
      if (key === 'home') return { ...HOME, currentDate: '2026-12-02' };
      throw new Error('fora do teste');
    };
    renderInicio(view as never, {
      advanceStep: async () => {
        passos += 1;
        return { date: '2026-12-02', autosaveDue: false, stop: 'preMatch', transition: null, matchId: 9 };
      },
    });
    fireEvent.click(await screen.findByRole('button', { name: 'Rodada ao vivo' }));
    expect(await screen.findByTestId('partida')).toBeInTheDocument();
    expect(passos).toBe(1);
  });

  it('fora do dia do jogo nao ha Rodada ao vivo', async () => {
    renderInicio(async () => HOME);
    await screen.findByTestId('next-match-card');
    expect(screen.queryByRole('button', { name: 'Rodada ao vivo' })).toBeNull();
  });

  it('mostra estado vazio sem jogo marcado', async () => {
    renderInicio(async () => ({ ...HOME, nextMatch: null }));
    expect(await screen.findByTestId('next-match-empty')).toBeInTheDocument();
    expect(screen.getByTestId('confidence-card')).toBeInTheDocument();
  });

  it('tecnico desempregado nao ve confianca do clube', async () => {
    renderInicio(async () => ({ ...HOME, club: null, confidence: null, nextMatch: null, mainStandings: null }));
    expect(await screen.findByTestId('unemployed-card')).toBeInTheDocument();
    expect(screen.queryByTestId('confidence-card')).toBeNull();
  });

  it('sem jogo carregado oferece novo jogo e carregar save', async () => {
    renderInicio(async () => ({ ...HOME, currentDate: null, club: null, confidence: null, nextMatch: null, mainStandings: null, feed: [] }));
    expect(await screen.findByText('Nenhum jogo carregado')).toBeInTheDocument();
    expect(screen.getByTestId('no-game-new')).toHaveAttribute('href', '/novo-jogo');
    expect(screen.getByTestId('no-game-load')).toHaveAttribute('href', '/saves');
  });

  it('meta com plural correto (1 e 4)', async () => {
    renderInicio(async () => ({ ...HOME, confidence: { board: 50, fans: 50, goal: { kind: 'ultimatum', minPoints: 1, gamesRemaining: 1 } } }));
    expect(await screen.findByTestId('confidence-goal')).toHaveTextContent('somar 1 ponto em 1 jogo.');
    cleanup();
    renderInicio(async () => ({ ...HOME, confidence: { board: 50, fans: 50, goal: { kind: 'alert', minPoints: 4, gamesRemaining: 4 } } }));
    expect(await screen.findByTestId('confidence-goal')).toHaveTextContent('somar 4 pontos em 4 jogos.');
  });

  it('feed sem subjects usa texto generico', async () => {
    renderInicio(async () => ({
      ...HOME,
      feed: [
        { id: 'a', date: '2026-11-29', kind: 'golMarcado', seed: 3, subjects: [], matchId: null },
        { id: 'b', date: '2026-11-29', kind: 'partidaNaoRealizada', seed: 1, subjects: ['Lider FC'], matchId: null },
      ],
    }));
    const items = await screen.findAllByTestId('feed-item');
    for (const li of items) {
      expect(li).toHaveTextContent('Aconteceu algo no mundo da bola.');
      expect(li.textContent).not.toMatch(/Gol do !|\s{2,}| x /);
    }
  });

  it('erro do motor vira banner recuperavel', async () => {
    renderInicio(async () => {
      throw new Error('boom');
    });
    await waitFor(() => expect(screen.getByTestId('inicio-error')).toBeInTheDocument());
    expect(screen.getByRole('button', { name: 'Tentar de novo' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Copiar relatório' })).toBeInTheDocument();
  });
});
