import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { NextMatchSummary } from '@/bindings';
import { ClubCrest } from '@/components/ClubCrest';

export function NextMatchCard({ match }: { match: NextMatchSummary | null }) {
  const { t } = useTranslation('inicio');
  const escudo = match?.opponent.escudo;
  return (
    <section
      className="uaifoot-card uaifoot-hero-match"
      aria-labelledby="inicio-next-match"
      data-testid="next-match-card"
    >
      <h2 id="inicio-next-match">{t('nextMatch.title')}</h2>
      {!match || !escudo ? (
        <div data-testid="next-match-empty">
          <p>{t('nextMatch.empty')}</p>
          <p className="uaifoot-muted">{t('nextMatch.emptyHint')}</p>
        </div>
      ) : (
        <div style={{ display: 'grid', gap: 'var(--space-md)' }}>
          <div className="uaifoot-row-wrap">
            <ClubCrest
              escudo={escudo}
              clubName={match.opponent.name}
              hostPackId={escudo.type === 'pack' ? escudo.data.packId : null}
              size={56}
              decorative
            />
            <div style={{ minWidth: 0 }}>
              <strong data-testid="next-match-opponent">
                {t('nextMatch.versus', { club: match.opponent.name })}
              </strong>
              <div>
                <span className="uaifoot-badge">
                  {match.home ? t('nextMatch.home') : t('nextMatch.away')}
                </span>
              </div>
            </div>
          </div>
          <dl className="uaifoot-dl">
            <dt>{t('nextMatch.date')}</dt>
            <dd className="uaifoot-mono" data-testid="next-match-date">
              {match.date}
            </dd>
            <dt>{t('nextMatch.stadium')}</dt>
            <dd data-testid="next-match-stadium">{match.stadium ?? t('nextMatch.stadiumUnknown')}</dd>
            {match.competition && (
              <>
                <dt>{t('nextMatch.competition')}</dt>
                <dd data-testid="next-match-competition">
                  {match.competition}
                  {match.round !== null && ` · ${t('nextMatch.round', { round: match.round })}`}
                </dd>
              </>
            )}
          </dl>
        </div>
      )}
    </section>
  );
}
