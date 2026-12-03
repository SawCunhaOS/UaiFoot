import {
  Link,
  Outlet,
  createRootRoute,
  createRoute,
  createRouter,
  redirect,
  useRouter,
  type RouterHistory,
} from '@tanstack/react-router';
import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { toHandledError, useGameClient } from '@/client/GameClient';
import { useAdvance } from '@/api/useAdvance';
import { AppShell } from '@/layouts/AppShell';
import { MatchShell } from '@/layouts/MatchShell';
import { ErrorReportScreen } from '@/components/ErrorReportScreen';
import { SwStatusBanners } from '@/components/SwStatusBanners';
import { AdvanceToastBanner } from '@/components/AdvanceToastBanner';
import { PlayerDrawer } from '@/components/PlayerDrawer';
import { MatchDayBanner } from '@/components/MatchDayBanner';
import { detectVersionBasepath } from '@/pwa/serviceWorker';
import { FichaTecnicoStep } from '@/screens/ficha-tecnico/FichaTecnicoStep';
import { NovoJogoWizard } from '@/screens/novo-jogo/NovoJogoWizard';
import { PropostasScreen } from '@/screens/propostas/PropostasScreen';
import { InboxScreen } from '@/screens/inbox/InboxScreen';
import { CalendarioScreen } from '@/screens/calendario/CalendarioScreen';
import { InicioScreen } from '@/screens/inicio/InicioScreen';
import { SobreScreen } from '@/screens/sobre/SobreScreen';
import { SavesScreen } from '@/screens/saves/SavesScreen';
import { ConfiguracoesScreen } from '@/screens/configuracoes/ConfiguracoesScreen';
import { FimTemporadaScreen } from '@/screens/fim-temporada/FimTemporadaScreen';
import { DemissaoScreen } from '@/screens/demissao/DemissaoScreen';
import { PreMatchScreen } from '@/screens/partida/PreMatchScreen';
import { TaticaScreen } from '@/screens/tatica/TaticaScreen';
import { ElencoScreen } from '@/screens/elenco/ElencoScreen';
import { TelaInicialScreen } from '@/screens/tela-inicial/TelaInicialScreen';
import { useSessionStore } from '@/state/sessionStore';
import {
  CURRENT_MILESTONE,
  NAV_GROUPS,
  NAV_SECTIONS,
  getNavSectionsByGroup,
  getVisibleNavSections,
  isMilestoneEnabled,
  type Milestone,
  type NavGroupEntry,
  type NavGroupId,
  type NavSectionDef,
  type ShortcutDigit,
} from '@/nav/sections';

export {
  CURRENT_MILESTONE,
  NAV_GROUPS,
  NAV_SECTIONS,
  getNavSectionsByGroup,
  getVisibleNavSections,
  isMilestoneEnabled,
  type Milestone,
  type NavGroupEntry,
  type NavGroupId,
  type NavSectionDef,
  type ShortcutDigit,
};

function requireActiveCareerSession() {
  const { hasSave, activeClub } = useSessionStore.getState();
  if (!hasSave) {
    throw redirect({ to: '/novo-jogo' });
  }
  if (!activeClub) {
    throw redirect({ to: '/propostas' });
  }
}

function NotFoundView() {
  const { t } = useTranslation('nav');
  const router = useRouter();

  const handleBack = () => {
    if (router.history.canGoBack()) {
      router.history.back();
    } else {
      void router.navigate({ to: '/inicio' });
    }
  };

  return (
    <main className="uaifoot-shell-container" data-testid="not-found-view">
      <section className="uaifoot-card" style={{ display: 'grid', gap: 'var(--space-md)' }}>
        <h1>{t('routes.notFoundTitle')}</h1>
        <p className="uaifoot-muted">{t('routes.notFoundBody')}</p>
        <div className="uaifoot-row-wrap">
          <button
            type="button"
            onClick={handleBack}
            data-testid="not-found-back-btn"
          >
            {t('routes.back')}
          </button>
          <Link to="/inicio" className="uaifoot-btn uaifoot-btn-primary">
            {t('routes.goHome')}
          </Link>
        </div>
      </section>
    </main>
  );
}

function SectionScreen({ sectionKey }: { sectionKey: NavSectionDef['i18nKey'] }) {
  const { t } = useTranslation('nav');
  const title = t(`sections.${sectionKey}`);

  return (
    <section
      className="uaifoot-card"
      data-testid={`section-screen-${sectionKey}`}
      style={{ display: 'grid', gap: 'var(--space-sm)' }}
    >
      <h1>{title}</h1>
      <p className="uaifoot-muted">{t('routes.sectionReady', { section: title })}</p>
    </section>
  );
}

function EntityDetailScreen({ kind, id }: { kind: 'club' | 'competition'; id: string }) {
  const { t } = useTranslation('nav');
  const router = useRouter();
  const client = useGameClient();

  const { data, isPending, isError } = useQuery({
    queryKey: ['entity', kind, id],
    queryFn: async () => {
      if (kind === 'club') {
        return client.jogo.resolveClub ? client.jogo.resolveClub(id) : null;
      }
      return client.jogo.resolveCompetition ? client.jogo.resolveCompetition(id) : null;
    },
  });

  const titleKey = kind === 'club' ? 'clubTitle' : 'competitionTitle';
  const notFoundTitleKey = kind === 'club' ? 'clubNotFoundTitle' : 'competitionNotFoundTitle';
  const notFoundBodyKey = kind === 'club' ? 'clubNotFoundBody' : 'competitionNotFoundBody';
  const fallbackRoute = kind === 'club' ? '/clubes' : '/competicoes';

  const handleBack = () => {
    if (router.history.canGoBack()) {
      router.history.back();
    } else {
      void router.navigate({ to: fallbackRoute });
    }
  };

  return (
    <section
      className="uaifoot-card"
      data-testid={`entity-detail-${kind}`}
      style={{ display: 'grid', gap: 'var(--space-md)' }}
    >
      <div className="uaifoot-row-wrap" style={{ justifyContent: 'space-between' }}>
        <span className="uaifoot-badge">{t(`routes.${titleKey}`)}</span>
        <button
          type="button"
          onClick={handleBack}
          data-testid="entity-back-btn"
        >
          {t('routes.back')}
        </button>
      </div>

      {isPending ? (
        <p className="uaifoot-muted">{t('routes.loading')}</p>
      ) : isError ? (
        <div
          role="alert"
          data-testid={`entity-error-${kind}`}
          style={{ display: 'grid', gap: 'var(--space-xs)' }}
        >
          <h1>{t('routes.entityErrorTitle')}</h1>
          <p className="uaifoot-muted">{t('routes.entityErrorBody', { id })}</p>
        </div>
      ) : !data ? (
        <div data-testid={`entity-empty-${kind}`} style={{ display: 'grid', gap: 'var(--space-xs)' }}>
          <h1>{t(`routes.${notFoundTitleKey}`)}</h1>
          <p className="uaifoot-muted">{t(`routes.${notFoundBodyKey}`, { id })}</p>
        </div>
      ) : (
        <div data-testid={`entity-resolved-${kind}`} style={{ display: 'grid', gap: 'var(--space-xs)' }}>
          <h1>{data.name}</h1>
          {data.subtitle && <p className="uaifoot-muted">{data.subtitle}</p>}
        </div>
      )}
    </section>
  );
}

const REGISTERED_MANAGEMENT_PATHS = new Set<string>([
  '/inicio',
  '/caixa-entrada',
  '/calendario',
  '/elenco',
  '/tatica',
  '/partidas',
  '/competicoes',
  '/clubes',
  '/carreira',
  '/configuracoes',
]);

function AppShellLayout() {
  const advance = useAdvance();
  return (
    <AppShell availableRoutes={REGISTERED_MANAGEMENT_PATHS} advance={advance}>
      <MatchDayBanner />
      <Outlet />
    </AppShell>
  );
}

const rootRoute = createRootRoute({
  // `?player=<id>` abre a ficha sobre qualquer rota; quem valida e a gaveta
  validateSearch: (search: Record<string, unknown>): { player?: unknown } => search,
  component: () => (
    <>
      <SwStatusBanners />
      <Outlet />
      <AdvanceToastBanner />
      <PlayerDrawer />
    </>
  ),
  notFoundComponent: NotFoundView,
});

const indexRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/',
  beforeLoad: () => {
    if (useSessionStore.getState().hasSave) {
      throw redirect({ to: '/inicio' });
    }
  },
  component: TelaInicialScreen,
});

const sobreRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/sobre',
  component: SobreScreen,
});

const savesRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/saves',
  component: function SavesRouteComponent() {
    const navigate = savesRoute.useNavigate();
    return <SavesScreen onContinue={(to) => void navigate({ to })} />;
  },
});

const novoJogoRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/novo-jogo',
  component: function NovoJogoRouteComponent() {
    const navigate = novoJogoRoute.useNavigate();
    return (
      <NovoJogoWizard
        FichaStep={FichaTecnicoStep}
        onCreated={() => void navigate({ to: '/propostas' })}
        onBack={() => void navigate({ to: '/' })}
      />
    );
  },
});

const propostasRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/propostas',
  component: PropostasScreen,
});

const fimTemporadaRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/fim-temporada',
  component: FimTemporadaScreen,
});

const demissaoRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/demissao',
  component: DemissaoScreen,
});

const partidaRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/partida/$matchId',
  beforeLoad: requireActiveCareerSession,
  component: function MatchRouteComponent() {
    const { matchId } = partidaRoute.useParams();
    return (
      <MatchShell matchId={matchId}>
        <PreMatchScreen matchId={matchId} />
      </MatchShell>
    );
  },
});

const appShellRoute = createRoute({
  getParentRoute: () => rootRoute,
  id: 'app-shell',
  beforeLoad: requireActiveCareerSession,
  component: AppShellLayout,
});

const inicioRoute = createRoute({
  getParentRoute: () => appShellRoute,
  path: '/inicio',
  component: InicioScreen,
});

const caixaEntradaRoute = createRoute({
  getParentRoute: () => appShellRoute,
  path: '/caixa-entrada',
  component: InboxScreen,
});

const calendarioRoute = createRoute({
  getParentRoute: () => appShellRoute,
  path: '/calendario',
  component: CalendarioScreen,
});

const elencoRoute = createRoute({
  getParentRoute: () => appShellRoute,
  path: '/elenco',
  component: ElencoScreen,
});

const taticaRoute = createRoute({
  getParentRoute: () => appShellRoute,
  path: '/tatica',
  component: TaticaScreen,
});

const partidasRoute = createRoute({
  getParentRoute: () => appShellRoute,
  path: '/partidas',
  component: () => <SectionScreen sectionKey="partidas" />,
});

const competicoesRoute = createRoute({
  getParentRoute: () => appShellRoute,
  path: '/competicoes',
  component: () => <SectionScreen sectionKey="competicoes" />,
});

const competicaoDetailRoute = createRoute({
  getParentRoute: () => appShellRoute,
  path: '/competicoes/$id',
  component: function CompetitionDetailRouteComponent() {
    const { id } = competicaoDetailRoute.useParams();
    return <EntityDetailScreen kind="competition" id={id} />;
  },
});

const clubesRoute = createRoute({
  getParentRoute: () => appShellRoute,
  path: '/clubes',
  component: () => <SectionScreen sectionKey="clubes" />,
});

const clubeDetailRoute = createRoute({
  getParentRoute: () => appShellRoute,
  path: '/clubes/$id',
  component: function ClubDetailRouteComponent() {
    const { id } = clubeDetailRoute.useParams();
    return <EntityDetailScreen kind="club" id={id} />;
  },
});

const carreiraRoute = createRoute({
  getParentRoute: () => appShellRoute,
  path: '/carreira',
  component: () => <SectionScreen sectionKey="carreira" />,
});

const configuracoesRoute = createRoute({
  getParentRoute: () => appShellRoute,
  path: '/configuracoes',
  component: ConfiguracoesScreen,
});

const routeTree = rootRoute.addChildren([
  indexRoute,
  sobreRoute,
  savesRoute,
  novoJogoRoute,
  propostasRoute,
  fimTemporadaRoute,
  demissaoRoute,
  partidaRoute,
  appShellRoute.addChildren([
    inicioRoute,
    caixaEntradaRoute,
    calendarioRoute,
    elencoRoute,
    taticaRoute,
    partidasRoute,
    competicoesRoute,
    competicaoDetailRoute,
    clubesRoute,
    clubeDetailRoute,
    carreiraRoute,
    configuracoesRoute,
  ]),
]);

export const detectRouterBasepath = detectVersionBasepath;

function RouterErrorFallback({ error, reset }: { error: unknown; reset: () => void }) {
  const router = useRouter();
  const handled = toHandledError(error);
  return (
    <ErrorReportScreen
      error={handled}
      onRecover={async () => {
        await router.navigate({ to: '/inicio' });
        reset();
      }}
    />
  );
}

export function createAppRouter(options?: { history?: RouterHistory; basepath?: string }) {
  const basepath =
    options?.basepath ??
    (options?.history
      ? '/'
      : typeof window !== 'undefined'
        ? detectRouterBasepath(window.location.pathname)
        : '/');

  return createRouter({
    routeTree,
    basepath,
    defaultErrorComponent: RouterErrorFallback,
    ...(options?.history ? { history: options.history } : {}),
  });
}

export const router = createAppRouter();

declare module '@tanstack/react-router' {
  interface Register {
    router: typeof router;
  }
}
