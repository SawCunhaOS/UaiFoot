import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider, createMemoryHistory } from '@tanstack/react-router';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import type {
  AdvanceStepDto,
  DismissalView,
  HomeView,
  InboxViewDto,
  OffersView,
  SeasonEndView,
  ViewKey,
  ViewMap,
} from '@/client/types';
import { createAppRouter } from '@/router';
import { useSessionStore } from '@/state/sessionStore';

const CLUB_A = {
  id: 1,
  name: 'Jatobá Rubro',
  escudo: {
    type: 'gerado' as const,
    data: { cores: { primaria: '#aa0000', secundaria: '#ffffff' }, padrao: 'lisa' as const },
  },
};

const CLUB_B = {
  id: 2,
  name: 'Vale Azul',
  escudo: {
    type: 'gerado' as const,
    data: { cores: { primaria: '#0000aa', secundaria: '#ffffff' }, padrao: 'faixa' as const },
  },
};

const CLUB_C = {
  id: 3,
  name: 'Serra Verde',
  escudo: {
    type: 'gerado' as const,
    data: { cores: { primaria: '#006622', secundaria: '#ffffff' }, padrao: 'listras' as const },
  },
};

const SEASON_END_WITH_CLUB: SeasonEndView = {
  hasSeasonEnd: true,
  seasonYear: 2026,
  nextSeasonYear: 2027,
  boardEvaluation: {
    club: CLUB_A,
    gradeTenths: 85,
    gradeWhole: 8,
    gradeDecimal: 5,
    goalAchieved: true,
    commentKeys: ['campeao', 'metaCumprida', 'superouExpectativa', 'temporadaExcelente'],
    nextSeasonGoalPosition: 1,
    renewalWillingness: true,
    seed: 42,
  },
  competitions: [
    {
      competitionId: 0,
      name: 'Brasileirão Série A',
      champion: CLUB_A,
      promoted: [CLUB_B],
      relegated: [CLUB_C],
    },
  ],
  bestPlayer: {
    playerId: 10,
    name: 'Carlos Craque',
    club: CLUB_A,
    sector: 'ataque',
    ratingHundredths: 845,
    goals: 22,
  },
  teamOfTheSeason: [
    { playerId: 1, name: 'Goleiro Paredão', club: CLUB_A, sector: 'goleiro', ratingHundredths: 780, goals: 0 },
    { playerId: 2, name: 'Zagueiro Firme', club: CLUB_B, sector: 'defesa', ratingHundredths: 765, goals: 3 },
    { playerId: 10, name: 'Carlos Craque', club: CLUB_A, sector: 'ataque', ratingHundredths: 845, goals: 22 },
  ],
};

const SEASON_END_UNEMPLOYED: SeasonEndView = {
  ...SEASON_END_WITH_CLUB,
  boardEvaluation: null,
};

const SEASON_END_EMPTY: SeasonEndView = {
  hasSeasonEnd: false,
  seasonYear: null,
  nextSeasonYear: null,
  boardEvaluation: null,
  competitions: [],
  bestPlayer: null,
  teamOfTheSeason: [],
};

const DISMISSAL_ACTIVE: DismissalView = {
  active: true,
  clubId: 1,
  club: CLUB_A,
  date: '2026-10-18',
  severanceCents: 350_000_00,
  reputationBefore: 52,
  reputationAfter: 47,
  reputationDelta: -5,
  reasonKey: 'baixaConfianca',
  seed: 7,
};

const DISMISSAL_EMPTY: DismissalView = {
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
};

const HOME_STUB: HomeView = {
  currentDate: '2026-12-20',
  club: CLUB_A,
  nextMatch: null,
  confidence: { board: 70, fans: 65, goal: null },
  mainStandings: null,
  feed: [],
};

const INBOX_STUB: InboxViewDto = {
  hasSession: true,
  items: [],
  pendingCount: 0,
  urgentCount: 0,
  blockingCount: 0,
};

const OFFERS_STUB: OffersView = {
  mode: 'carreira',
  currentDate: '2026-10-18',
  hasClub: false,
  offers: [],
  awaitingNextBatch: true,
  pendingResponse: false,
  freeClubs: [],
  divisions: [],
  states: [],
};

function renderRoute(
  initialPath: string,
  overrides: {
    seasonEnd?: SeasonEndView;
    dismissal?: DismissalView;
    advanceStep?: () => Promise<AdvanceStepDto>;
  } = {},
) {
  useSessionStore.setState({
    hasSave: true,
    activeClub: { id: '1', name: 'Jatobá Rubro' },
    season: 2026,
    currentDate: '20/12/2026',
    unreadInboxCount: 0,
  });

  const views: Partial<ViewMap> = {
    home: HOME_STUB,
    inbox: INBOX_STUB,
    offers: OFFERS_STUB,
    seasonEnd: overrides.seasonEnd ?? SEASON_END_EMPTY,
    dismissal: overrides.dismissal ?? DISMISSAL_EMPTY,
  };

  const client = {
    jogo: {
      view: async <K extends ViewKey>(key: K) => views[key] as ViewMap[K],
      advanceStep: overrides.advanceStep,
      // a ficha fica carregando: so o parametro da rota interessa aqui
      player: () => new Promise<never>(() => {}),
    },
  } as unknown as GameClient;

  const history = createMemoryHistory({ initialEntries: [initialPath] });
  const router = createAppRouter({ history });
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });

  const utils = render(
    <GameClientContext.Provider value={client}>
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={router} />
      </QueryClientProvider>
    </GameClientContext.Provider>,
  );

  return { ...utils, router };
}

function assertBasicA11y(container: HTMLElement) {
  // Landmark principal único e heading de nível 1 presente
  const mains = container.querySelectorAll('main');
  expect(mains).toHaveLength(1);
  const h1s = container.querySelectorAll('h1');
  expect(h1s).toHaveLength(1);

  // Todos os botões e links têm nome acessível não vazio
  for (const el of container.querySelectorAll('a, button')) {
    const label = el.getAttribute('aria-label') || el.textContent?.trim() || '';
    expect(label.length).toBeGreaterThan(0);
  }

  // Todos os meters têm aria-label, aria-valuenow e aria-valuetext
  for (const meter of container.querySelectorAll('[role="meter"]')) {
    expect(meter.getAttribute('aria-label')).toBeTruthy();
    expect(meter.getAttribute('aria-valuenow')).toBeTruthy();
    expect(meter.getAttribute('aria-valuetext')).toBeTruthy();
  }
}

afterEach(() => {
  cleanup();
  useSessionStore.getState().resetSession();
});

describe('Transições de carreira: Fim de temporada e Demissão', () => {
  it('Virada com clube ativo mostra nota 0-10, comentários, meta seguinte, campeões, acessos/rebaixamentos, craque e seleção sem finanças', async () => {
    const { container, router } = renderRoute('/fim-temporada', { seasonEnd: SEASON_END_WITH_CLUB });

    expect(await screen.findByTestId('fim-temporada-screen')).toBeInTheDocument();
    expect(screen.getByTestId('season-board-evaluation')).toBeInTheDocument();
    expect(screen.getByTestId('season-grade-value')).toHaveTextContent('8,5 / 10');
    const gradeMeter = screen.getByRole('meter', { name: /Nota da temporada 8,5 de 10/i });
    expect(gradeMeter).toHaveAttribute('aria-valuenow', '85');
    expect(gradeMeter).toHaveAttribute('aria-valuetext', '8,5 / 10 · Meta cumprida');
    expect(screen.getByTestId('season-board-comments').querySelectorAll('li')).toHaveLength(4);
    expect(screen.getByTestId('season-next-goal')).toHaveTextContent('1º lugar');

    expect(screen.getByTestId('comp-champion')).toHaveTextContent('Jatobá Rubro');
    expect(screen.getByTestId('comp-promoted')).toHaveTextContent('Vale Azul');
    expect(screen.getByTestId('comp-relegated')).toHaveTextContent('Serra Verde');

    expect(screen.getByTestId('best-player-row')).toHaveTextContent('Carlos Craque');
    expect(screen.getByTestId('best-player-row')).toHaveTextContent('8,45');
    expect(screen.getByTestId('season-team-of-year')).toHaveTextContent('Goleiro Paredão');
    expect(screen.getByTestId('season-team-of-year')).toHaveTextContent('Zagueiro Firme');

    // Escopo 0.1: zero indicadores de finanças/caixa na tela de fim de temporada
    const text = document.body.textContent ?? '';
    expect(text).not.toMatch(/caixa|folha salarial|saldo financeiro|receita/i);

    assertBasicA11y(container);

    for (const [name, player] of [
      ['Zagueiro Firme', 2],
      ['Goleiro Paredão', 1],
    ] as const) {
      fireEvent.click(screen.getByRole('button', { name }));
      await waitFor(() => expect(router.state.location.search).toEqual({ player }));
    }
    fireEvent.click(
      within(screen.getByTestId('best-player-row')).getByRole('button', { name: 'Carlos Craque' }),
    );
    await waitFor(() => expect(router.state.location.search).toEqual({ player: 10 }));
  });

  it('Virada desempregado mostra resumo da temporada e prêmios sem bloco de diretoria/meta', async () => {
    const { container } = renderRoute('/fim-temporada', { seasonEnd: SEASON_END_UNEMPLOYED });

    expect(await screen.findByTestId('fim-temporada-screen')).toBeInTheDocument();
    expect(screen.queryByTestId('season-board-evaluation')).toBeNull();
    expect(screen.getByTestId('season-unemployed-notice')).toBeInTheDocument();
    expect(screen.getByTestId('comp-champion')).toHaveTextContent('Jatobá Rubro');
    expect(screen.getByTestId('best-player-row')).toHaveTextContent('Carlos Craque');
    expect(screen.getByTestId('fim-temporada-see-offers')).toHaveAttribute('href', '/propostas');

    assertBasicA11y(container);
  });

  it('Demissão mostra multa rescisória, impacto na reputação e leva direto para /propostas', async () => {
    const { container, router } = renderRoute('/demissao', { dismissal: DISMISSAL_ACTIVE });

    expect(await screen.findByTestId('demissao-screen')).toBeInTheDocument();
    expect(screen.getByTestId('demissao-club-name')).toHaveTextContent('Jatobá Rubro');
    expect(screen.getByTestId('demissao-severance')).toHaveTextContent(/350\.000,00/);
    expect(screen.getByTestId('demissao-reputation-change')).toHaveTextContent('De 52 para 47');
    expect(screen.getByTestId('demissao-reputation-delta')).toHaveTextContent('-5 pontos');
    expect(screen.getByRole('meter', { name: /Reputação atual 47 de 100/i })).toHaveAttribute(
      'aria-valuenow',
      '47',
    );

    assertBasicA11y(container);

    const cta = screen.getByTestId('demissao-go-offers');
    expect(cta).toHaveAttribute('href', '/propostas');
    fireEvent.click(cta);

    await waitFor(() => {
      expect(router.state.location.pathname).toBe('/propostas');
    });
    expect(await screen.findByTestId('propostas-screen')).toBeInTheDocument();
  });

  it('Navegação sem evento ativo exibe estado vazio seguro com retorno ao Início', async () => {
    const { container } = renderRoute('/fim-temporada', { seasonEnd: SEASON_END_EMPTY });
    expect(await screen.findByTestId('fim-temporada-empty')).toBeInTheDocument();
    expect(screen.getByTestId('fim-temporada-back-home')).toHaveAttribute('href', '/inicio');
    assertBasicA11y(container);

    cleanup();

    const { container: dismissalContainer } = renderRoute('/demissao', {
      dismissal: DISMISSAL_EMPTY,
    });
    expect(await screen.findByTestId('demissao-empty')).toBeInTheDocument();
    expect(screen.getByTestId('demissao-back-home')).toHaveAttribute('href', '/inicio');
    assertBasicA11y(dismissalContainer);
  });

  it('useAdvance navega para /fim-temporada na Virada e para /demissao na demissão', async () => {
    const advanceSeasonEnd = vi.fn<() => Promise<AdvanceStepDto>>().mockResolvedValue({
      date: '2027-01-01',
      autosaveDue: false,
      stop: 'interrupt',
      transition: 'seasonEnd',
    });

    const { router } = renderRoute('/inicio', {
      seasonEnd: SEASON_END_WITH_CLUB,
      advanceStep: advanceSeasonEnd,
    });

    const advanceBtn = await screen.findByTestId('topbar-advance-btn');
    fireEvent.click(advanceBtn);

    await waitFor(() => {
      expect(router.state.location.pathname).toBe('/fim-temporada');
    });
    expect(await screen.findByTestId('fim-temporada-screen')).toBeInTheDocument();
    expect(useSessionStore.getState().season).toBe(2027);

    cleanup();

    const advanceDismissal = vi.fn<() => Promise<AdvanceStepDto>>().mockResolvedValue({
      date: '2026-10-18',
      autosaveDue: false,
      stop: 'interrupt',
      transition: 'dismissal',
    });

    const { router: dismissalRouter } = renderRoute('/inicio', {
      dismissal: DISMISSAL_ACTIVE,
      advanceStep: advanceDismissal,
    });

    const advanceBtn2 = await screen.findByTestId('topbar-advance-btn');
    fireEvent.click(advanceBtn2);

    await waitFor(() => {
      expect(dismissalRouter.state.location.pathname).toBe('/demissao');
    });
    expect(await screen.findByTestId('demissao-screen')).toBeInTheDocument();
    expect(useSessionStore.getState().activeClub).toBeNull();
  });
});
