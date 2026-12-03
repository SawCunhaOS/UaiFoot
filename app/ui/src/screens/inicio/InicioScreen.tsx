import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useHomeView } from '@/api/useHomeView';
import { FeedTicker } from '@/components/FeedTicker';
import { PageHeader } from '@/components/PageHeader';
import { ToastBanner } from '@/components/ToastBanner';
import { isoToBr, weekday } from '@/format/date';
import { useSessionStore } from '@/state/sessionStore';
import { ConfidenceCard } from './ConfidenceCard';
import { MiniStandingsCard } from './MiniStandingsCard';
import { NextMatchCard } from './NextMatchCard';

export function InicioScreen() {
  const { t } = useTranslation('inicio');
  const { data, isPending, error, refetch } = useHomeView();
  const blockingCount = useSessionStore((s) => s.blockingCount);

  if (isPending) {
    return <p className="uaifoot-muted">{t('loading')}</p>;
  }
  if (error) {
    const detail = error instanceof Error ? (error.stack ?? error.message) : String(error);
    return (
      <div data-testid="inicio-error" style={{ display: 'grid', gap: 'var(--space-sm)' }}>
        <ToastBanner
          tone="danger"
          title={t('error.title')}
          message={t('error.body')}
          action={{ label: t('error.retry'), onClick: () => void refetch() }}
        />
        <button
          type="button"
          className="uaifoot-btn"
          onClick={() => void navigator.clipboard?.writeText(detail).catch(() => undefined)}
        >
          {t('error.report')}
        </button>
      </div>
    );
  }

  if (!data.currentDate && !data.confidence) {
    return (
      <section className="uaifoot-card" data-testid="no-game-card">
        <h1>{t('noGame.title')}</h1>
        <p className="uaifoot-muted">{t('noGame.body')}</p>
        <div className="uaifoot-row-wrap">
          <Link to="/novo-jogo" className="uaifoot-btn" data-testid="no-game-new">
            {t('noGame.new')}
          </Link>
          <Link to="/saves" className="uaifoot-btn" data-testid="no-game-load">
            {t('noGame.load')}
          </Link>
        </div>
      </section>
    );
  }

  return (
    <div data-testid="inicio-screen" style={{ display: 'grid', gap: 'var(--space-md)' }}>
      <PageHeader
        title={data.club ? t('titleClub', { club: data.club.name }) : t('title')}
        subtitle={data.currentDate ? `${weekday(isoToBr(data.currentDate))} ${isoToBr(data.currentDate)}` : undefined}
        actions={
          <Link to="/caixa-entrada" className="uaifoot-btn">
            {t('openInbox')}
          </Link>
        }
      />
      {blockingCount > 0 && (
        <div className="uaifoot-alert" role="status">
          <span>{t('paused', { count: blockingCount })}</span>
          <Link to="/caixa-entrada" className="uaifoot-btn uaifoot-btn-warning">
            {t('goInbox')}
          </Link>
        </div>
      )}
      <div className="uaifoot-main-side">
        <div style={{ display: 'grid', gap: 'var(--space-md)', alignContent: 'start', minWidth: 0 }}>
          <NextMatchCard match={data.nextMatch} club={data.club} currentDate={data.currentDate} />
          {data.confidence ? (
            <ConfidenceCard confidence={data.confidence} />
          ) : data.currentDate ? (
            <section className="uaifoot-card" data-testid="unemployed-card">
              <h2>{t('unemployed.title')}</h2>
              <p className="uaifoot-muted">{t('unemployed.body')}</p>
            </section>
          ) : null}
          <section className="uaifoot-card" aria-labelledby="inicio-feed" data-testid="feed-card">
            <h2 id="inicio-feed">{t('feed.title')}</h2>
            <FeedTicker items={data.feed ?? []} />
          </section>
        </div>
        <MiniStandingsCard standings={data.mainStandings} />
      </div>
    </div>
  );
}
