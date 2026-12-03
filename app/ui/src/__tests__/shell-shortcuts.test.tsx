import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider, createMemoryHistory } from '@tanstack/react-router';
import { GameClientContext, type GameClient } from '@/client/GameClient';
import {
  CURRENT_MILESTONE,
  createAppRouter,
  getNavSectionsByGroup,
  getVisibleNavSections,
  isMilestoneEnabled,
} from '@/router';
import { useSessionStore } from '@/state/sessionStore';
import { isEditableTarget } from '@/shortcuts';
import '@/i18n';

function createMockClient(overrides?: Partial<GameClient['jogo']>): GameClient {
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
          : key === 'offers'
          ? {
              mode: null,
              currentDate: null,
              hasClub: false,
              offers: [],
              awaitingNextBatch: false,
              pendingResponse: false,
              freeClubs: [],
              divisions: [],
              states: [],
            }
          : {
              currentDate: null,
              club: null,
              nextMatch: null,
              confidence: null,
              mainStandings: null,
              feed: [],
            }) as never,
      viewRaw: async () => '{}',
      resolveClub: async (id: string) =>
        id === 'cruzeiro'
          ? { id: 'cruzeiro', name: 'Cruzeiro EC', subtitle: 'Série A · Belo Horizonte' }
          : null,
      resolveCompetition: async (id: string) =>
        id === 'serie-a'
          ? { id: 'serie-a', name: 'Brasileirão Série A', subtitle: '20 clubes · Pontos corridos' }
          : null,
      ...overrides,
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

function renderWithRouter(initialEntries: string[], client: GameClient = createMockClient()) {
  const history = createMemoryHistory({ initialEntries });
  const appRouter = createAppRouter({ history });
  const queryClient = new QueryClient({
    defaultOptions: {
      queries: { retry: false },
    },
  });

  const view = render(
    <GameClientContext.Provider value={client}>
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={appRouter} />
      </QueryClientProvider>
    </GameClientContext.Provider>,
  );

  return { ...view, router: appRouter, history };
}

describe('Story 6.3: AppShell, MatchShell, rotas e atalhos', () => {
  beforeEach(() => {
    useSessionStore.getState().resetSession();
  });

  afterEach(() => {
    cleanup();
    useSessionStore.getState().resetSession();
  });

  it('filtra o registro de secoes pelo marco 0.1 omitindo Treinos, Contratacoes e Meu clube', () => {
    const visible = getVisibleNavSections(CURRENT_MILESTONE);
    const ids = visible.map((s) => s.id);

    expect(ids).toEqual([
      'inicio',
      'caixa-entrada',
      'calendario',
      'elenco',
      'tatica',
      'partidas',
      'competicoes',
      'clubes',
      'carreira',
      'configuracoes',
    ]);
    expect(ids).not.toContain('treinos');
    expect(ids).not.toContain('contratacoes');
    expect(ids).not.toContain('meu-clube');

    const grouped = getNavSectionsByGroup(CURRENT_MILESTONE);
    expect(grouped.map((g) => g.group)).toEqual(['principal', 'time', 'mundo', 'gestao']);

    expect(getVisibleNavSections('0.1', new Set(['/inicio'])).map((s) => s.id)).toEqual(['inicio']);
    expect(isMilestoneEnabled('0.1', '0.1')).toBe(true);
    expect(isMilestoneEnabled('0.2', '0.1')).toBe(false);
    expect(isMilestoneEnabled('0.2', '0.3')).toBe(true);
    expect(isMilestoneEnabled('1.0.0', '0.4')).toBe(false);
  });

  it('renderiza AppShell com grupos, barra superior completa e sem Ctrl+K ou placeholders futuros', async () => {
    const onAdvance = vi.fn();
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: 'cruzeiro', name: 'Cruzeiro EC' },
      season: 2026,
      currentDate: '04/03/2026',
      nextCommitment: 'Atlético-MG (C) · 07/03',
      unreadInboxCount: 3,
      onAdvance,
    });

    renderWithRouter(['/inicio']);

    expect(await screen.findByTestId('app-shell')).toBeInTheDocument();

    const sidebar = screen.getByRole('navigation', { name: 'Navegação principal' });
    expect(within(sidebar).getByText('Principal')).toBeInTheDocument();
    expect(within(sidebar).getByText('Time')).toBeInTheDocument();
    expect(within(sidebar).getByText('Mundo')).toBeInTheDocument();
    expect(within(sidebar).getByText('Gestão')).toBeInTheDocument();

    expect(within(sidebar).getByTestId('nav-item-inicio')).toHaveAttribute('aria-current', 'page');
    expect(within(sidebar).getByText('Início')).toBeInTheDocument();
    expect(within(sidebar).getByText('Caixa de entrada')).toBeInTheDocument();
    expect(within(sidebar).getByTestId('nav-inbox-badge')).toHaveTextContent('3');
    expect(within(sidebar).queryByText('Treinos')).not.toBeInTheDocument();
    expect(within(sidebar).queryByText('Contratações')).not.toBeInTheDocument();
    expect(within(sidebar).queryByText('Meu clube')).not.toBeInTheDocument();

    const topbar = screen.getByTestId('app-topbar');
    expect(within(topbar).getByTestId('topbar-club-name')).toHaveTextContent('Cruzeiro EC');
    expect(within(topbar).getByTestId('topbar-season')).toHaveTextContent('Temporada 2026');
    expect(within(topbar).getByTestId('topbar-date')).toHaveTextContent('04/03/2026');
    expect(within(topbar).getByTestId('topbar-next-commitment')).toHaveTextContent(
      'Atlético-MG (C) · 07/03',
    );
    expect(within(topbar).getByTestId('topbar-shortcuts-btn')).toHaveTextContent('?');
    expect(within(topbar).getByTestId('topbar-advance-btn')).toHaveTextContent('Avançar');

    // Nunca exibir Ctrl+K ou busca global na Story 6.3
    expect(within(topbar).queryByText(/Ctrl\+K/i)).not.toBeInTheDocument();
    expect(within(topbar).queryByRole('searchbox')).not.toBeInTheDocument();

    fireEvent.click(within(topbar).getByTestId('topbar-advance-btn'));
    expect(onAdvance).toHaveBeenCalledTimes(1);
  });

  it('redireciona / e rotas protegidas (incluindo partida) conforme o estado da sessao', async () => {
    // Sem save: / mostra a tela inicial
    const first = renderWithRouter(['/']);
    expect(await screen.findByTestId('tela-inicial')).toBeInTheDocument();
    expect(first.router.state.location.pathname).toBe('/');
    expect(screen.queryByTestId('app-shell')).not.toBeInTheDocument();

    cleanup();

    // Sem save: /partida/1 -> /novo-jogo
    renderWithRouter(['/partida/1']);
    expect(await screen.findByTestId('novo-jogo-screen')).toBeInTheDocument();
    expect(screen.queryByTestId('match-shell')).not.toBeInTheDocument();

    cleanup();

    // Com save sem clube: /inicio -> /propostas
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: null,
    });
    renderWithRouter(['/inicio']);
    expect(await screen.findByTestId('propostas-screen')).toBeInTheDocument();
    expect(screen.queryByTestId('app-shell')).not.toBeInTheDocument();

    cleanup();

    // Com sessao ativa: / -> /inicio
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: 'cruzeiro', name: 'Cruzeiro EC' },
    });
    const active = renderWithRouter(['/']);
    expect(await screen.findByTestId('app-shell')).toBeInTheDocument();
    expect(active.router.state.location.pathname).toBe('/inicio');
  });

  it('dispara Espaco, 1-0, ? e Esc fora de campos editaveis e sincroniza ShortcutsHelpModal', async () => {
    const onAdvance = vi.fn();
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: 'cruzeiro', name: 'Cruzeiro EC' },
      onAdvance,
    });

    const { router } = renderWithRouter(['/inicio']);
    expect(await screen.findByTestId('app-shell')).toBeInTheDocument();

    // Espaco aciona Avancar
    fireEvent.keyDown(window, { key: ' ', code: 'Space' });
    expect(onAdvance).toHaveBeenCalledTimes(1);

    // Tecla 4 navega para Elenco
    fireEvent.keyDown(window, { key: '4' });
    await waitFor(() => {
      expect(router.state.location.pathname).toBe('/elenco');
    });

    // Tecla 0 navega para Configuracoes
    fireEvent.keyDown(window, { key: '0' });
    await waitFor(() => {
      expect(router.state.location.pathname).toBe('/configuracoes');
    });

    // ? abre ShortcutsHelpModal com atalhos sincronizados
    fireEvent.keyDown(window, { key: '?', shiftKey: true });
    const modal = await screen.findByTestId('shortcuts-help-modal');
    expect(modal).toHaveAttribute('role', 'dialog');
    expect(modal).toHaveAttribute('aria-modal', 'true');
    expect(within(modal).getByText('Espaço')).toBeInTheDocument();
    expect(within(modal).getByText('Ir para Elenco')).toBeInTheDocument();
    expect(within(modal).getByText('Ir para Configurações')).toBeInTheDocument();
    expect(within(modal).queryByText(/Treinos/)).not.toBeInTheDocument();

    // Espaco nao dispara enquanto modal esta aberto
    fireEvent.keyDown(window, { key: ' ', code: 'Space' });
    expect(onAdvance).toHaveBeenCalledTimes(1);

    // Esc fecha o modal primeiro
    fireEvent.keyDown(window, { key: 'Escape' });
    await waitFor(() => {
      expect(screen.queryByTestId('shortcuts-help-modal')).not.toBeInTheDocument();
    });

    // Esc sem modal aberto volta no historico (/configuracoes -> /elenco)
    fireEvent.keyDown(window, { key: 'Escape' });
    await waitFor(() => {
      expect(router.state.location.pathname).toBe('/elenco');
    });
  });

  it('ignora todos os atalhos globais quando o foco esta em input, textarea, select ou contenteditable', async () => {
    const onAdvance = vi.fn();
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: 'cruzeiro', name: 'Cruzeiro EC' },
      onAdvance,
    });

    const { router } = renderWithRouter(['/inicio']);
    expect(await screen.findByTestId('app-shell')).toBeInTheDocument();

    const editableContainer = document.createElement('div');
    const input = document.createElement('input');
    const textarea = document.createElement('textarea');
    const select = document.createElement('select');
    const editableDiv = document.createElement('div');
    editableDiv.setAttribute('contenteditable', 'true');
    editableDiv.tabIndex = 0;

    editableContainer.append(input, textarea, select, editableDiv);
    document.body.appendChild(editableContainer);

    try {
      for (const el of [input, textarea, select, editableDiv]) {
        expect(isEditableTarget(el)).toBe(true);
        el.focus();
        fireEvent.keyDown(el, { key: ' ', code: 'Space', bubbles: true });
        fireEvent.keyDown(el, { key: '4', bubbles: true });
        fireEvent.keyDown(el, { key: '?', shiftKey: true, bubbles: true });
        fireEvent.keyDown(el, { key: 'Escape', bubbles: true });
      }

      expect(onAdvance).not.toHaveBeenCalled();
      expect(router.state.location.pathname).toBe('/inicio');
      expect(screen.queryByTestId('shortcuts-help-modal')).not.toBeInTheDocument();
    } finally {
      editableContainer.remove();
    }
  });

  it('ignora modificadores, repeat, Shift+Space e Space em botao/link focado', async () => {
    const onAdvance = vi.fn();
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: 'cruzeiro', name: 'Cruzeiro EC' },
      onAdvance,
    });

    const { router } = renderWithRouter(['/inicio']);
    expect(await screen.findByTestId('app-shell')).toBeInTheDocument();

    // Modificadores e repeat
    fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
    fireEvent.keyDown(window, { key: '4', ctrlKey: true });
    fireEvent.keyDown(window, { key: '4', metaKey: true });
    fireEvent.keyDown(window, { key: '4', altKey: true });
    fireEvent.keyDown(window, { key: ' ', code: 'Space', repeat: true });
    fireEvent.keyDown(window, { key: ' ', code: 'Space', shiftKey: true });
    expect(onAdvance).not.toHaveBeenCalled();
    expect(router.state.location.pathname).toBe('/inicio');

    // Space em botao focado ou link focado nao aciona atalho global de avanco
    const helpBtn = screen.getByTestId('topbar-shortcuts-btn');
    helpBtn.focus();
    fireEvent.keyDown(helpBtn, { key: ' ', code: 'Space', bubbles: true });
    expect(onAdvance).not.toHaveBeenCalled();

    const navLink = screen.getByTestId('nav-item-elenco');
    navLink.focus();
    fireEvent.keyDown(navLink, { key: ' ', code: 'Space', bubbles: true });
    expect(onAdvance).not.toHaveBeenCalled();
  });

  it('abre e fecha ShortcutsHelpModal por clique e backdrop mantendo foco preso e restaurando foco', async () => {
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: 'cruzeiro', name: 'Cruzeiro EC' },
    });

    renderWithRouter(['/inicio']);
    expect(await screen.findByTestId('app-shell')).toBeInTheDocument();

    const helpBtn = screen.getByTestId('topbar-shortcuts-btn');
    helpBtn.focus();
    fireEvent.click(helpBtn);

    const modal = await screen.findByTestId('shortcuts-help-modal');
    const closeBtn = screen.getByTestId('shortcuts-modal-close');
    expect(document.activeElement).toBe(closeBtn);

    // Tab e Shift+Tab mantem o foco dentro do modal
    fireEvent.keyDown(modal, { key: 'Tab' });
    expect(document.activeElement).toBe(closeBtn);
    fireEvent.keyDown(modal, { key: 'Tab', shiftKey: true });
    expect(document.activeElement).toBe(closeBtn);

    // Clique no botao Fechar restaura foco no botao ?
    fireEvent.click(closeBtn);
    await waitFor(() => {
      expect(screen.queryByTestId('shortcuts-help-modal')).not.toBeInTheDocument();
    });
    expect(document.activeElement).toBe(helpBtn);

    // Reabre e fecha pelo clique no backdrop restaurando o foco
    fireEvent.click(helpBtn);
    const backdrop = await screen.findByTestId('shortcuts-modal-backdrop');
    fireEvent.click(backdrop);
    await waitFor(() => {
      expect(screen.queryByTestId('shortcuts-help-modal')).not.toBeInTheDocument();
    });
    expect(document.activeElement).toBe(helpBtn);
  });

  it('Esc nao navega nem faz preventDefault em /inicio nem quando o historico anterior esta fora do shell', async () => {
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: 'cruzeiro', name: 'Cruzeiro EC' },
    });

    const { router, unmount } = renderWithRouter(['/inicio']);
    expect(await screen.findByTestId('app-shell')).toBeInTheDocument();
    // ja em /inicio: nada acontece
    expect(fireEvent.keyDown(window, { key: 'Escape' })).toBe(true);
    expect(router.state.location.pathname).toBe('/inicio');
    unmount();

    // entrada anterior (/novo-jogo) fora do shell: nao volta e nao previne
    const outside = renderWithRouter(['/novo-jogo']);
    await outside.router.navigate({ to: '/elenco' });
    expect(await screen.findByTestId('app-shell')).toBeInTheDocument();
    expect(outside.router.history.canGoBack()).toBe(true);
    expect(fireEvent.keyDown(window, { key: 'Escape' })).toBe(true);
    expect(outside.router.state.location.pathname).toBe('/elenco');
  });

  it('ShortcutsHelpModal: Tab/Shift+Tab ciclam entre >=2 focaveis, ? fecha e clique interno nao fecha', async () => {
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: 'cruzeiro', name: 'Cruzeiro EC' },
    });

    renderWithRouter(['/inicio']);
    expect(await screen.findByTestId('app-shell')).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('topbar-shortcuts-btn'));
    const modal = await screen.findByTestId('shortcuts-help-modal');
    const closeBtn = screen.getByTestId('shortcuts-modal-close');

    // segundo focavel de teste (o componente so tem o botao Fechar)
    const extra = document.createElement('button');
    modal.querySelector('.uaifoot-modal-body')?.appendChild(extra);

    extra.focus();
    fireEvent.keyDown(modal, { key: 'Tab' });
    expect(document.activeElement).toBe(closeBtn);
    fireEvent.keyDown(modal, { key: 'Tab', shiftKey: true });
    expect(document.activeElement).toBe(extra);

    // clique dentro do dialog nao fecha
    fireEvent.click(modal);
    fireEvent.click(extra);
    expect(screen.getByTestId('shortcuts-help-modal')).toBeInTheDocument();

    // ? com modal aberto fecha
    fireEvent.keyDown(window, { key: '?', shiftKey: true });
    await waitFor(() => {
      expect(screen.queryByTestId('shortcuts-help-modal')).not.toBeInTheDocument();
    });
  });

  it('resolve deep links de entidades via GameClient, preserva historico e trata erro vs 404', async () => {
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: 'cruzeiro', name: 'Cruzeiro EC' },
    });

    const client = createMockClient({
      resolveClub: async (id: string) => {
        if (id === 'erro-motor') {
          throw new Error('falha de transporte');
        }
        return id === 'cruzeiro'
          ? { id: 'cruzeiro', name: 'Cruzeiro EC', subtitle: 'Série A · Belo Horizonte' }
          : null;
      },
    });

    // Deep link direto sem historico previo usa fallback para /clubes
    const direct = renderWithRouter(['/clubes/cruzeiro'], client);
    expect(await screen.findByTestId('entity-resolved-club')).toBeInTheDocument();
    expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent('Cruzeiro EC');
    expect(screen.getByTestId('nav-item-clubes')).toHaveAttribute('aria-current', 'page');

    fireEvent.click(screen.getByTestId('entity-back-btn'));
    await waitFor(() => {
      expect(direct.router.state.location.pathname).toBe('/clubes');
    });

    cleanup();

    const { router } = renderWithRouter(['/inicio', '/clubes/cruzeiro'], client);

    expect(await screen.findByTestId('entity-resolved-club')).toBeInTheDocument();

    fireEvent.click(screen.getByTestId('entity-back-btn'));
    await waitFor(() => {
      expect(router.state.location.pathname).toBe('/inicio');
    });

    // Deep link de competicao
    await router.navigate({ to: '/competicoes/$id', params: { id: 'serie-a' } });
    expect(await screen.findByTestId('entity-resolved-competition')).toBeInTheDocument();
    expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent('Brasileirão Série A');

    // Entidade inexistente exibe estado vazio amigavel (404)
    await router.navigate({ to: '/clubes/$id', params: { id: 'inexistente' } });
    expect(await screen.findByTestId('entity-empty-club')).toBeInTheDocument();
    expect(screen.getByText('Clube não encontrado')).toBeInTheDocument();

    // Erro de resolucao exibe alerta de erro distinto do 404
    await router.navigate({ to: '/clubes/$id', params: { id: 'erro-motor' } });
    expect(await screen.findByTestId('entity-error-club')).toBeInTheDocument();
    expect(screen.getByRole('alert')).toHaveTextContent('Erro ao carregar dados');

    // Rota de marco futuro (/treinos) exibe estado amigavel de pagina nao encontrada
    await router.navigate({ to: '/treinos' as never });
    expect(await screen.findByTestId('not-found-view')).toBeInTheDocument();
    expect(screen.getByText('Página não encontrada')).toBeInTheDocument();
  });

  it('renderiza MatchShell isolado sem AppShell durante a partida ao vivo', async () => {
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: 'cruzeiro', name: 'Cruzeiro EC' },
    });

    const { router } = renderWithRouter(['/inicio', '/partida/rodada-1']);

    expect(await screen.findByTestId('match-shell')).toBeInTheDocument();
    expect(screen.queryByTestId('app-shell')).not.toBeInTheDocument();
    // sem bola rolando nao ha selo
    expect(screen.queryByText('AO VIVO')).toBeNull();
    expect(screen.getByText('Partida rodada-1')).toBeInTheDocument();

    fireEvent.click(screen.getByTestId('match-shell-exit-btn'));
    await waitFor(() => {
      expect(router.state.location.pathname).toBe('/inicio');
    });
    expect(await screen.findByTestId('app-shell')).toBeInTheDocument();
  });

  it('a rota /tatica renderiza a tela de tatica', async () => {
    useSessionStore.getState().setSession({
      hasSave: true,
      activeClub: { id: 'cruzeiro', name: 'Cruzeiro EC' },
    });
    const base = createMockClient().jogo.view;
    const view: GameClient['jogo']['view'] = async (key) =>
      key === 'tactics' ? ({ clubId: 0, grid: [['ZAG']], players: [] } as never) : base(key);
    renderWithRouter(['/tatica'], createMockClient({ view }));

    expect(await screen.findByRole('grid', { name: 'Campo tático' })).toBeInTheDocument();
  });
});
