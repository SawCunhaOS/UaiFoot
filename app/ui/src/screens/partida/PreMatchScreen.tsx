import { Link, Navigate } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useAdvance } from '@/api/useAdvance';
import { useKickOff, usePreMatchView } from '@/api/usePreMatch';
import type { PreMatchClubDto } from '@/client/types';
import { ClubCrest } from '@/components/ClubCrest';
import { PlayerNameButton } from '@/components/PlayerDrawer';
import { TacticalGrid } from '@/components/TacticalGrid';
import { ToastBanner } from '@/components/ToastBanner';
import { isoToBr } from '@/format/date';

function Side({ side, grid, venue }: { side: PreMatchClubDto; grid: string[][]; venue: 'home' | 'away' }) {
  const { t } = useTranslation('match');
  const { club, form, lineup } = side;
  const heading = t(side.isUser ? 'pre.myLineup' : 'pre.probableLineup');
  return (
    <section className="uaifoot-card uaifoot-prematch-side" data-testid={`prematch-${venue}`}>
      <header className="uaifoot-row-wrap">
        <ClubCrest escudo={club.escudo} clubName={club.name} decorative />
        <h2>{club.name}</h2>
        <span className="uaifoot-badge">{t(`pre.${venue}`)}</span>
      </header>
      <dl className="uaifoot-row-wrap">
        <div>
          <dt className="uaifoot-muted">{t('pre.formation')}</dt>
          <dd data-testid={`formation-${venue}`}>{side.formationId || t('pre.noLineup')}</dd>
        </div>
        <div>
          <dt className="uaifoot-muted">{t('pre.averageStrength')}</dt>
          <dd data-testid={`strength-${venue}`}>{side.averageStrength}</dd>
        </div>
      </dl>
      <h3>{t('pre.lastGames')}</h3>
      {form.results.length === 0 ? (
        <p className="uaifoot-muted">{t('pre.noHistory')}</p>
      ) : (
        <ul className="uaifoot-prematch-form">
          {form.results.map((r) => (
            <li key={r.matchId}>
              <strong>{t(`pre.outcome.${r.outcome}`)}</strong>{' '}
              {t(r.home ? 'pre.resultHome' : 'pre.resultAway', {
                date: isoToBr(r.date).slice(0, 5),
                score: `${r.goalsFor}–${r.goalsAgainst}`,
                opponent: r.opponent,
              })}
            </li>
          ))}
        </ul>
      )}
      <h3>{heading}</h3>
      <TacticalGrid
        readOnly
        label={t('pre.pitchOf', { lineup: heading, club: club.name })}
        grid={grid}
        players={lineup.map((l) => l.player)}
        detail={(id) =>
          t('pre.playerStrength', { value: lineup.find((l) => l.player.id === id)?.overall })
        }
      />
    </section>
  );
}

/** O dia de jogo do usuario: o confronto antes do apito. */
export function PreMatchScreen({ matchId }: { matchId: string }) {
  const { t } = useTranslation('match');
  const { data, isPending, isFetching, error, refetch } = usePreMatchView();
  const kickOff = useKickOff();
  const advance = useAdvance();

  if (isPending) {
    return <p className="uaifoot-muted">{t('pre.loading')}</p>;
  }
  if (error) {
    return (
      <ToastBanner
        tone="danger"
        title={t('pre.error.title')}
        message={t('pre.error.body')}
        action={{ label: t('pre.error.retry'), onClick: () => void refetch() }}
      />
    );
  }
  if (!data) {
    return (
      <section className="uaifoot-card" data-testid="live-match-view">
        <p className="uaifoot-muted">{t('pre.noMatch')}</p>
        <Link to="/inicio" className="uaifoot-btn">
          {t('pre.goHome')}
        </Link>
      </section>
    );
  }
  if (String(data.matchId) !== matchId) {
    // o cache pode ser de antes do avanco: so redireciona com a leitura nova
    if (isFetching) return <p className="uaifoot-muted">{t('pre.loading')}</p>;
    return <Navigate to="/partida/$matchId" params={{ matchId: String(data.matchId) }} replace />;
  }
  if (data.started) {
    return (
      <section className="uaifoot-card" data-testid="live-match-view">
        <h2>
          {data.home.club.name} × {data.away.club.name}
        </h2>
        <p role="status">{t('pre.started')}</p>
        <button
          type="button"
          className="uaifoot-btn uaifoot-btn-primary"
          disabled={advance.running || advance.blockedReason !== null}
          onClick={() => advance.start('day')}
        >
          {t('pre.playToEnd')}
        </button>
      </section>
    );
  }
  const mine = data.home.isUser ? data.home : data.away;
  const blocked = mine.lineup.filter((l) => l.player.block);
  const adjust = (label: string) => (
    <Link to="/tatica" className="uaifoot-btn">
      {label}
    </Link>
  );
  return (
    <div className="uaifoot-prematch" data-testid="pre-match-view">
      <header className="uaifoot-row-wrap" style={{ justifyContent: 'space-between' }}>
        <div>
          <h2>
            {data.home.club.name} × {data.away.club.name}
          </h2>
          <p className="uaifoot-muted">
            {data.competitionName || t('pre.friendly')} · {isoToBr(data.date)}
          </p>
        </div>
        <div className="uaifoot-row-wrap">
          {data.canAdjust && adjust(t('pre.adjustTactics'))}
          <button
            type="button"
            className="uaifoot-btn uaifoot-btn-primary"
            disabled={!data.canStart || kickOff.isPending}
            aria-describedby={data.lineupBlockReason ? 'prematch-block' : undefined}
            onClick={() => kickOff.mutate()}
          >
            {t('pre.start')}
          </button>
        </div>
      </header>
      {data.lineupBlockReason && (
        <div id="prematch-block" role="alert" className="uaifoot-alert">
          <div className="uaifoot-row-wrap">
            <p>{t('pre.blocked')}</p>
            {blocked.map(({ player }) => (
              <PlayerNameButton key={player.id} playerId={player.id} name={player.name} />
            ))}
          </div>
          {adjust(t('pre.fixLineup'))}
        </div>
      )}
      {kickOff.isError && (
        <ToastBanner tone="danger" title={t('pre.rejected.title')} message={t('pre.rejected.body')} />
      )}
      <div className="uaifoot-prematch-sides">
        <Side side={data.home} grid={data.grid} venue="home" />
        <Side side={data.away} grid={data.grid} venue="away" />
      </div>
    </div>
  );
}
