import { useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { Link, Outlet, useRouter, useRouterState } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import {
  CURRENT_MILESTONE,
  getNavSectionsByGroup,
  getVisibleNavSections,
  type Milestone,
} from '@/nav/sections';
import { useGlobalShortcuts } from '@/shortcuts';
import { ShortcutsHelpModal } from '@/components/ShortcutsHelpModal';
import { ProgressModal } from '@/components/ProgressModal';
import type { AdvanceController } from '@/api/useAdvance';
import { usePlayerDrawerState } from '@/api/usePlayerDrawer';
import { GameClientContext } from '@/client/GameClient';
import { ClubCrest } from '@/components/ClubCrest';
import { weekday } from '@/format/date';
import { useOptionalTheme } from '@/theme/ThemeProvider';
import { NewsBar } from './NewsBar';
import { useSessionStore } from '@/state/sessionStore';

// Trilha pathname por indice do historico (sobrevive a remontagens do shell).
// O historico do router nao expoe a entrada anterior, entao o Esc so volta
// quando a entrada anterior e conhecida e pertence ao shell.
const historyTrail = new WeakMap<object, Map<number, string>>();

export interface AppShellProps {
  children?: ReactNode;
  milestone?: Milestone;
  availableRoutes?: ReadonlySet<string>;
  onAdvance?: () => void;
  /** Avanco do tempo (menu, bloqueio, progresso e toast); sem ele, so `onAdvance` vale. */
  advance?: AdvanceController;
}

export function AppShell({
  children,
  milestone: milestoneProp,
  availableRoutes,
  onAdvance: onAdvanceProp,
  advance,
}: AppShellProps) {
  const { t } = useTranslation('nav');
  const router = useRouter();
  const pathname = useRouterState({ select: (state) => state.location.pathname });
  const historyIndex = useRouterState({
    select: (state) => state.location.state.__TSR_index,
  });
  const [isHelpOpen, setIsHelpOpen] = useState(false);
  const [isAdvanceMenuOpen, setIsAdvanceMenuOpen] = useState(false);

  const playerDrawer = usePlayerDrawerState();
  const activeClub = useSessionStore((s) => s.activeClub);
  const season = useSessionStore((s) => s.season);
  const currentDate = useSessionStore((s) => s.currentDate);
  const nextCommitment = useSessionStore((s) => s.nextCommitment);
  const unreadInboxCount = useSessionStore((s) => s.unreadInboxCount);
  const sessionMilestone = useSessionStore((s) => s.milestone);
  const sessionOnAdvance = useSessionStore((s) => s.onAdvance);

  const client = useContext(GameClientContext);
  const theme = useOptionalTheme();
  const toggleTheme = () => {
    if (!theme) {
      return;
    }
    theme.toggleTheme();
    void client?.settings.update?.({ theme: theme.theme === 'dark' ? 'light' : 'dark' });
  };
  const crest = (size: number) =>
    activeClub?.escudo && (
      <ClubCrest
        escudo={activeClub.escudo}
        clubName={activeClub.name}
        hostPackId={activeClub.escudo.type === 'pack' ? activeClub.escudo.data.packId : null}
        size={size}
        decorative
      />
    );

  const effectiveMilestone = milestoneProp ?? sessionMilestone ?? CURRENT_MILESTONE;

  const navGroups = useMemo(
    () => getNavSectionsByGroup(effectiveMilestone, availableRoutes),
    [effectiveMilestone, availableRoutes],
  );

  const visibleSections = useMemo(
    () => getVisibleNavSections(effectiveMilestone, availableRoutes),
    [effectiveMilestone, availableRoutes],
  );

  const handleAdvance = useCallback(() => {
    if (onAdvanceProp) {
      onAdvanceProp();
      return;
    }
    if (sessionOnAdvance) {
      sessionOnAdvance();
      return;
    }
    advance?.start('nextMatch');
  }, [onAdvanceProp, sessionOnAdvance, advance]);

  const advanceLocked = Boolean(advance?.running || advance?.blockedReason);
  // bloqueou ou comecou a avancar: o menu fecha (e nao reabre sozinho depois)
  if (advanceLocked && isAdvanceMenuOpen) {
    setIsAdvanceMenuOpen(false);
  }
  const advanceMenuRef = useRef<HTMLDivElement | null>(null);
  useEffect(() => {
    if (!isAdvanceMenuOpen) {
      return;
    }
    const onPointerDown = (event: Event) => {
      if (!advanceMenuRef.current?.contains(event.target as Node)) {
        setIsAdvanceMenuOpen(false);
      }
    };
    // captura: o Esc fecha o menu antes do atalho global de "voltar"
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        setIsAdvanceMenuOpen(false);
        advanceMenuRef.current?.querySelector('button')?.focus();
      }
    };
    document.addEventListener('pointerdown', onPointerDown);
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown);
      window.removeEventListener('keydown', onKeyDown, true);
    };
  }, [isAdvanceMenuOpen]);
  const startMode = (mode: 'day' | 'nextMatch') => {
    setIsAdvanceMenuOpen(false);
    advance?.start(mode);
  };

  useEffect(() => {
    let trail = historyTrail.get(router.history);
    if (!trail) {
      trail = new Map();
      historyTrail.set(router.history, trail);
    }
    trail.set(historyIndex, pathname);
  }, [router, historyIndex, pathname]);

  const handleBack = useCallback((): boolean => {
    if (pathname === '/inicio') {
      return false;
    }
    if (!router.history.canGoBack()) {
      void router.navigate({ to: '/inicio' });
      return true;
    }
    const previous = historyTrail.get(router.history)?.get(historyIndex - 1);
    const insideShell =
      previous !== undefined &&
      visibleSections.some((s) => previous === s.to || previous.startsWith(`${s.to}/`));
    if (!insideShell) {
      return false;
    }
    router.history.back();
    return true;
  }, [router, pathname, historyIndex, visibleSections]);

  const handleNavigate = useCallback(
    (to: string) => {
      void router.navigate({ to });
    },
    [router],
  );

  const handleToggleHelp = useCallback(() => {
    setIsHelpOpen((prev) => !prev);
  }, []);

  const handleCloseHelp = useCallback(() => {
    setIsHelpOpen(false);
  }, []);

  useGlobalShortcuts({
    visibleSections,
    isHelpOpen,
    suspended: (advance?.showProgress ?? false) || playerDrawer.playerId !== null,
    onAdvance: handleAdvance,
    onBack: handleBack,
    onNavigate: handleNavigate,
    onToggleHelp: handleToggleHelp,
    onCloseHelp: handleCloseHelp,
  });

  return (
    <div className="uaifoot-app-shell uaifoot-screen-animate" data-testid="app-shell">
      <aside className="uaifoot-sidebar">
        <div className="uaifoot-sidebar-brand">
          {crest(36)}
          <div>
            <div className="uaifoot-display uaifoot-sidebar-title">{t('appName')}</div>
            <div className="uaifoot-muted uaifoot-sidebar-season" data-testid="sidebar-season">
              {t('sidebar.seasonLabel', { season })}
            </div>
          </div>
        </div>

        <nav className="uaifoot-sidebar-nav" aria-label={t('sidebar.ariaLabel')}>
          {navGroups.map(({ group, sections }) => (
            <div key={group} className="uaifoot-nav-group" data-testid={`nav-group-${group}`}>
              <div className="uaifoot-nav-group-label">{t(`groups.${group}`)}</div>
              {sections.map((section) => {
                const isActive =
                  pathname === section.to || pathname.startsWith(`${section.to}/`);
                return (
                  <Link
                    key={section.id}
                    to={section.to}
                    className={
                      isActive
                        ? 'uaifoot-nav-item uaifoot-nav-item-active'
                        : 'uaifoot-nav-item'
                    }
                    aria-current={isActive ? 'page' : undefined}
                    data-testid={`nav-item-${section.id}`}
                  >
                    <span aria-hidden="true">{section.icon}</span>
                    <span className="uaifoot-nav-item-label">
                      {t(`sections.${section.i18nKey}`)}
                    </span>
                    {section.id === 'caixa-entrada' && unreadInboxCount > 0 && (
                      <span className="uaifoot-nav-badge" data-testid="nav-inbox-badge">
                        {unreadInboxCount}
                      </span>
                    )}
                  </Link>
                );
              })}
            </div>
          ))}
        </nav>
      </aside>

      <header className="uaifoot-topbar uaifoot-topbar-glass" data-testid="app-topbar">
        <div className="uaifoot-topbar-left">
          {crest(30)}
          <div className="uaifoot-topbar-club">
            <span className="uaifoot-topbar-club-name" data-testid="topbar-club-name">
              {activeClub ? activeClub.name : t('topbar.noClub')}
            </span>
            <span className="uaifoot-muted uaifoot-topbar-season" data-testid="topbar-season">
              {t('topbar.seasonLabel', { season })}
            </span>
          </div>

          <span className="uaifoot-mono uaifoot-topbar-date">
            {weekday(currentDate)} <span data-testid="topbar-date">{currentDate}</span>
          </span>

          <div className="uaifoot-topbar-next" data-testid="topbar-next-commitment">
            <span className="uaifoot-muted">{t('topbar.nextCommitmentLabel')}</span>
            <strong>{nextCommitment ?? t('topbar.noNextCommitment')}</strong>
          </div>
        </div>

        <div className="uaifoot-topbar-right">
          <Link to="/saves" className="uaifoot-btn" data-testid="topbar-saves-link">
            {t('topbar.savesButton')}
          </Link>

          {theme && (
            <button
              type="button"
              className="uaifoot-topbar-help-btn"
              aria-label={t('topbar.themeButtonAria')}
              onClick={toggleTheme}
              data-testid="topbar-theme-btn"
            >
              <span aria-hidden="true">🌓</span>
            </button>
          )}

          <button
            type="button"
            className="uaifoot-topbar-help-btn"
            aria-label={t('topbar.shortcutsButtonAria')}
            aria-haspopup="dialog"
            aria-expanded={isHelpOpen}
            onClick={handleToggleHelp}
            data-testid="topbar-shortcuts-btn"
          >
            {t('topbar.shortcutsButton')}
          </button>

          {advance?.blockedReason && (
            <Link
              to="/caixa-entrada"
              className="uaifoot-btn uaifoot-btn-warning"
              role="status"
              title={advance.blockedReason}
              data-testid="topbar-advance-blocked"
            >
              <span aria-hidden="true">⏸</span> {t('topbar.pending')}
              <span className="uaifoot-sr-only">: {advance.blockedReason}</span>
            </Link>
          )}

          <button
            type="button"
            className="uaifoot-btn-primary"
            aria-label={t('topbar.advanceButtonAria')}
            disabled={advanceLocked}
            title={advance?.blockedReason ?? undefined}
            onClick={handleAdvance}
            data-testid="topbar-advance-btn"
          >
            {t('topbar.advanceButton')}
          </button>

          {advance && (
            <div className="uaifoot-advance-menu" ref={advanceMenuRef}>
              <button
                type="button"
                className="uaifoot-topbar-help-btn"
                aria-label={t('advance.menuAria')}
                aria-haspopup="menu"
                aria-expanded={isAdvanceMenuOpen}
                disabled={advanceLocked}
                onClick={() => setIsAdvanceMenuOpen((open) => !open)}
                data-testid="topbar-advance-menu-btn"
              >
                ▾
              </button>
              {isAdvanceMenuOpen && (
                <div role="menu" className="uaifoot-card" data-testid="topbar-advance-menu">
                  <button
                    type="button"
                    role="menuitem"
                    className="uaifoot-btn"
                    onClick={() => startMode('nextMatch')}
                    data-testid="advance-next-match"
                  >
                    {t('advance.toNextMatch')}
                  </button>
                  <button
                    type="button"
                    role="menuitem"
                    className="uaifoot-btn"
                    onClick={() => startMode('day')}
                    data-testid="advance-one-day"
                  >
                    {t('advance.oneDay')}
                  </button>
                </div>
              )}
            </div>
          )}
        </div>
      </header>

      <main id="main-content" className="uaifoot-main" tabIndex={-1}>
        <div key={pathname} className="uaifoot-view-animate">
          {children ?? <Outlet />}
        </div>
      </main>

      <NewsBar />

      {advance && (
        <ProgressModal
          open={advance.showProgress}
          title={t('advance.progressTitle')}
          statusText={
            advance.days > 0 && advance.date
              ? t('advance.progressStatus', { days: advance.days, date: advance.date })
              : t('advance.progressStarting')
          }
          cancellable
          cancelling={advance.cancelling}
          onCancel={advance.cancel}
        />
      )}

      <ShortcutsHelpModal
        open={isHelpOpen}
        visibleSections={visibleSections}
        onClose={handleCloseHelp}
      />
    </div>
  );
}
