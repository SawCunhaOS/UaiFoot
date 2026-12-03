import type { ReactNode } from 'react';
import { Outlet, useRouter } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import '@/i18n';

export interface MatchShellProps {
  matchId?: string;
  title?: string;
  children?: ReactNode;
  onExit?: () => void;
  /** Selo "AO VIVO"; sai com o dia encerrado. */
  live?: boolean;
}

export function MatchShell({ matchId, title, children, onExit, live = true }: MatchShellProps) {
  const { t } = useTranslation('nav');
  const router = useRouter();

  const heading =
    title ?? (matchId ? t('matchShell.matchLabel', { id: matchId }) : t('matchShell.title'));

  const handleExit = () => {
    if (onExit) {
      onExit();
      return;
    }
    if (router.history.canGoBack()) {
      router.history.back();
    } else {
      void router.navigate({ to: '/inicio' });
    }
  };

  return (
    <div className="uaifoot-match-shell uaifoot-screen-animate" data-testid="match-shell">
      <header className="uaifoot-topbar uaifoot-topbar-glass" data-testid="match-topbar">
        <div className="uaifoot-topbar-left">
          {live && (
            <span className="uaifoot-badge uaifoot-badge-success">
              <span className="uaifoot-live-dot" aria-hidden="true" />
              {t('matchShell.liveBadge')}
            </span>
          )}
          <h1 className="uaifoot-match-title">{heading}</h1>
        </div>

        <div className="uaifoot-topbar-right">
          <button
            type="button"
            onClick={handleExit}
            className="uaifoot-btn uaifoot-target-primary"
            data-testid="match-shell-exit-btn"
          >
            {t('matchShell.backToManagement')}
          </button>
        </div>
      </header>

      <main id="match-content" className="uaifoot-match-main" tabIndex={-1}>
        {children ?? <Outlet />}
      </main>
    </div>
  );
}
